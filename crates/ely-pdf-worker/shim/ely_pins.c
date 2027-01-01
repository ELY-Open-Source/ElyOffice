/* Records a page list, metering what it keeps alive. */

#include <stddef.h>

#include "ely_shim.h"

/* A MuPDF upgrade adding callbacks stops the build. */
#define CALLBACKS 28
typedef char every_callback_hooked[
	offsetof(fz_device, d1_rect) - offsetof(fz_device, fill_path) == CALLBACKS * sizeof(void (*)(void)) ? 1 : -1];

/* Fonts, and older objects, that a list keeps. */
#define PINS 256

/* Forwards to the list device until past the budget. */
typedef struct
{
	fz_device super;
	fz_device *list;
	fz_cookie *cookie;
	/* Budgets: without fonts, which pages share, and with. */
	size_t max_own, max_bytes;
	size_t bytes;
	/* Fonts' share of used, and whether older faces are in. */
	size_t fonts;
	int faces;
	int count;
	const void *seen[PINS];
} pins;

/* Whether obj is unseen; remembers it. */
static int unseen(pins *p, const void *obj)
{
	if (!obj)
		return 0;
	for (int i = 0; i < p->count; i++)
		if (p->seen[i] == obj)
			return 0;
	if (p->count == PINS)
	{
		p->bytes = SIZE_MAX;
		return 0;
	}
	p->seen[p->count++] = obj;
	return 1;
}

/* Whether obj is older and unseen; remembers it. */
static int fresh(pins *p, const void *obj)
{
	return obj && ely_older(obj) && unseen(p, obj);
}

static void charge(pins *p, size_t size)
{
	p->bytes = size > SIZE_MAX - p->bytes ? SIZE_MAX : p->bytes + size;
}

static void pin(pins *p, const void *obj, size_t size)
{
	if (fresh(p, obj))
		charge(p, size);
}

/* A block's size if it predates this recording. */
static size_t aged(const void *ptr)
{
	return ptr && ely_older(ptr) ? ely_held(ptr) : 0;
}

/* A new block's size, but FreeType's, which are told apart. */
static size_t added(const void *ptr)
{
	return ptr && !ely_older(ptr) && !ely_freetype(ptr) ? ely_held(ptr) : 0;
}

/* Pinned and recorded bytes. */
static size_t used(pins *p)
{
	size_t live = ely_recorded();
	return live > SIZE_MAX - p->bytes ? SIZE_MAX : p->bytes + live;
}

static void meter(pins *p)
{
	size_t all = used(p), fonts = p->fonts + ely_freetype_recorded();
	if (all > p->max_bytes || (all > fonts ? all - fonts : 0) > p->max_own)
		p->cookie->abort = 1;
}

/* Device spaces live with the context; profiles are unmeasured. */
static void pin_cs(fz_context *ctx, pins *p, fz_colorspace *cs)
{
	for (; cs; cs = cs->type == FZ_COLORSPACE_INDEXED ? cs->u.indexed.base : NULL)
	{
		if (cs == fz_device_gray(ctx) || cs == fz_device_rgb(ctx) || cs == fz_device_bgr(ctx) ||
			cs == fz_device_cmyk(ctx) || cs == fz_device_lab(ctx))
			return;
		/* A new tint space may keep older base and function. */
		if (cs->type == FZ_COLORSPACE_SEPARATION)
		{
			p->bytes = SIZE_MAX;
			return;
		}
		size_t size = sizeof(fz_colorspace);
		if (cs->type == FZ_COLORSPACE_INDEXED)
			size += (size_t)(cs->u.indexed.high + 1) * (size_t)cs->u.indexed.base->n;
		else if (cs->flags & FZ_COLORSPACE_IS_ICC)
			size = SIZE_MAX;
		pin(p, cs, size);
	}
}

static void pin_image(fz_context *ctx, pins *p, fz_image *image)
{
	for (; image; image = image->mask)
	{
		pin(p, image, fz_image_size(ctx, image));
		pin_cs(ctx, p, image->colorspace);
	}
}

/* Blocks fz_drop_font frees, but FreeType's. */
static size_t font_size(fz_font *font, size_t (*size_of)(const void *))
{
	fz_buffer *buf = font->buffer;
	size_t size = size_of(font) + size_of(buf) + (buf && !buf->shared ? size_of(buf->data) : 0);
	for (int i = 0; i < 256; i++)
		size += size_of(font->encoding_cache[i]);
	size += size_of(font->width_table) + size_of(font->bbox_table) + size_of(font->advance_cache);
	for (int i = 0; i < (font->glyph_count + 255) / 256; i++)
		size += (font->bbox_table ? size_of(font->bbox_table[i]) : 0) +
			(font->advance_cache ? size_of(font->advance_cache[i]) : 0);
	return size;
}

/* Type 3 glyph lists belong to the font cache. */
static void pin_text(pins *p, const fz_text *text)
{
	pin(p, text, SIZE_MAX);
	for (fz_text_span *span = text->head; span; span = span->next)
	{
		if (!unseen(p, span->font))
			continue;
		size_t older = font_size(span->font, aged);
		p->fonts += older + font_size(span->font, added);
		charge(p, older);
		/* Faces are not told apart: all older FreeType bytes, once. */
		if (span->font->ft_face && !p->faces)
		{
			p->faces = 1;
			p->fonts += ely_freetype_older();
			charge(p, ely_freetype_older());
		}
	}
}

static void pin_fill_path(fz_context *ctx, fz_device *dev, const fz_path *path, int even_odd, fz_matrix ctm,
	fz_colorspace *cs, const float *color, float alpha, fz_color_params cp)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_fill_path(ctx, p->list, path, even_odd, ctm, cs, color, alpha, cp);
	pin_cs(ctx, p, cs);
	meter(p);
}

static void pin_stroke_path(fz_context *ctx, fz_device *dev, const fz_path *path, const fz_stroke_state *stroke,
	fz_matrix ctm, fz_colorspace *cs, const float *color, float alpha, fz_color_params cp)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_stroke_path(ctx, p->list, path, stroke, ctm, cs, color, alpha, cp);
	pin_cs(ctx, p, cs);
	meter(p);
}

/* The list packs paths and clones stroke states. */
static void pin_clip_path(fz_context *ctx, fz_device *dev, const fz_path *path, int even_odd, fz_matrix ctm,
	fz_rect scissor)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_clip_path(ctx, p->list, path, even_odd, ctm, scissor);
	meter(p);
}

static void pin_clip_stroke_path(fz_context *ctx, fz_device *dev, const fz_path *path,
	const fz_stroke_state *stroke, fz_matrix ctm, fz_rect scissor)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_clip_stroke_path(ctx, p->list, path, stroke, ctm, scissor);
	meter(p);
}

static void pin_fill_text(fz_context *ctx, fz_device *dev, const fz_text *text, fz_matrix ctm, fz_colorspace *cs,
	const float *color, float alpha, fz_color_params cp)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_fill_text(ctx, p->list, text, ctm, cs, color, alpha, cp);
	pin_text(p, text);
	pin_cs(ctx, p, cs);
	meter(p);
}

static void pin_stroke_text(fz_context *ctx, fz_device *dev, const fz_text *text, const fz_stroke_state *stroke,
	fz_matrix ctm, fz_colorspace *cs, const float *color, float alpha, fz_color_params cp)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_stroke_text(ctx, p->list, text, stroke, ctm, cs, color, alpha, cp);
	pin_text(p, text);
	pin_cs(ctx, p, cs);
	meter(p);
}

static void pin_clip_text(fz_context *ctx, fz_device *dev, const fz_text *text, fz_matrix ctm, fz_rect scissor)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_clip_text(ctx, p->list, text, ctm, scissor);
	pin_text(p, text);
	meter(p);
}

static void pin_clip_stroke_text(fz_context *ctx, fz_device *dev, const fz_text *text,
	const fz_stroke_state *stroke, fz_matrix ctm, fz_rect scissor)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_clip_stroke_text(ctx, p->list, text, stroke, ctm, scissor);
	pin_text(p, text);
	meter(p);
}

static void pin_ignore_text(fz_context *ctx, fz_device *dev, const fz_text *text, fz_matrix ctm)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_ignore_text(ctx, p->list, text, ctm);
	pin_text(p, text);
	meter(p);
}

static void pin_shade(fz_context *ctx, fz_device *dev, fz_shade *shade, fz_matrix ctm, float alpha,
	fz_color_params cp)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_fill_shade(ctx, p->list, shade, ctm, alpha, cp);
	fz_buffer *buf = shade->buffer ? shade->buffer->buffer : NULL;
	size_t size = sizeof(fz_shade) + ely_held(shade->function) + (buf ? buf->cap : 0);
	if (shade->type == FZ_FUNCTION_BASED)
		size += ely_held(shade->u.f.fn_vals);
	pin(p, shade, size);
	pin_cs(ctx, p, shade->colorspace);
	meter(p);
}

static void pin_fill_image(fz_context *ctx, fz_device *dev, fz_image *image, fz_matrix ctm, float alpha,
	fz_color_params cp)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_fill_image(ctx, p->list, image, ctm, alpha, cp);
	pin_image(ctx, p, image);
	meter(p);
}

static void pin_fill_image_mask(fz_context *ctx, fz_device *dev, fz_image *image, fz_matrix ctm,
	fz_colorspace *cs, const float *color, float alpha, fz_color_params cp)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_fill_image_mask(ctx, p->list, image, ctm, cs, color, alpha, cp);
	pin_image(ctx, p, image);
	pin_cs(ctx, p, cs);
	meter(p);
}

static void pin_clip_image_mask(fz_context *ctx, fz_device *dev, fz_image *image, fz_matrix ctm,
	fz_rect scissor)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_clip_image_mask(ctx, p->list, image, ctm, scissor);
	pin_image(ctx, p, image);
	meter(p);
}

static void pin_pop_clip(fz_context *ctx, fz_device *dev)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_pop_clip(ctx, p->list);
	meter(p);
}

static void pin_begin_mask(fz_context *ctx, fz_device *dev, fz_rect area, int luminosity, fz_colorspace *cs,
	const float *bc, fz_color_params cp)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_begin_mask(ctx, p->list, area, luminosity, cs, bc, cp);
	pin_cs(ctx, p, cs);
	meter(p);
}

/* Transfer functions are unmeasured. */
static void pin_end_mask(fz_context *ctx, fz_device *dev, fz_function *tr)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_end_mask_tr(ctx, p->list, tr);
	if (tr)
		p->bytes = SIZE_MAX;
	meter(p);
}

static void pin_begin_group(fz_context *ctx, fz_device *dev, fz_rect area, fz_colorspace *cs, int isolated,
	int knockout, int blendmode, float alpha)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_begin_group(ctx, p->list, area, cs, isolated, knockout, blendmode, alpha);
	pin_cs(ctx, p, cs);
	meter(p);
}

static void pin_end_group(fz_context *ctx, fz_device *dev)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_end_group(ctx, p->list);
	meter(p);
}

static int pin_begin_tile(fz_context *ctx, fz_device *dev, fz_rect area, fz_rect view, float xstep, float ystep,
	fz_matrix ctm, int id, int doc_id)
{
	pins *p = (pins *)dev;
	/* As if cached: the interpreter skips the tile's content. */
	if (p->cookie->abort)
		return 1;
	int cached = fz_begin_tile_tid(ctx, p->list, area, view, xstep, ystep, ctm, id, doc_id);
	meter(p);
	return cached;
}

static void pin_end_tile(fz_context *ctx, fz_device *dev)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_end_tile(ctx, p->list);
	meter(p);
}

static void pin_render_flags(fz_context *ctx, fz_device *dev, int set, int clear)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_render_flags(ctx, p->list, set, clear);
	meter(p);
}

static void pin_defaults(fz_context *ctx, fz_device *dev, fz_default_colorspaces *cs)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_set_default_colorspaces(ctx, p->list, cs);
	pin(p, cs, SIZE_MAX);
	pin_cs(ctx, p, fz_default_gray(ctx, cs));
	pin_cs(ctx, p, fz_default_rgb(ctx, cs));
	pin_cs(ctx, p, fz_default_cmyk(ctx, cs));
	pin_cs(ctx, p, fz_default_output_intent(ctx, cs));
	meter(p);
}

/* The list copies these strings. */
static void pin_begin_layer(fz_context *ctx, fz_device *dev, const char *name)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_begin_layer(ctx, p->list, name);
	meter(p);
}

static void pin_end_layer(fz_context *ctx, fz_device *dev)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_end_layer(ctx, p->list);
	meter(p);
}

static void pin_begin_structure(fz_context *ctx, fz_device *dev, fz_structure standard, const char *raw, int idx)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_begin_structure(ctx, p->list, standard, raw, idx);
	meter(p);
}

static void pin_end_structure(fz_context *ctx, fz_device *dev)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_end_structure(ctx, p->list);
	meter(p);
}

static void pin_begin_metatext(fz_context *ctx, fz_device *dev, fz_metatext meta, const char *text)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_begin_metatext(ctx, p->list, meta, text);
	meter(p);
}

static void pin_end_metatext(fz_context *ctx, fz_device *dev)
{
	pins *p = (pins *)dev;
	if (p->cookie->abort)
		return;
	fz_end_metatext(ctx, p->list);
	meter(p);
}

static void pin_close(fz_context *ctx, fz_device *dev)
{
	fz_close_device(ctx, ((pins *)dev)->list);
}

static void pin_drop(fz_context *ctx, fz_device *dev)
{
	fz_drop_device(ctx, ((pins *)dev)->list);
}

/* Records page into list; 0 if aborted past a budget. */
int ely_record(fz_context *ctx, fz_page *page, fz_display_list *list, size_t max_own, size_t max_bytes,
	size_t *pinned)
{
	fz_cookie cookie = { 0 };
	pins *dev = fz_new_derived_device(ctx, pins);
	dev->cookie = &cookie;
	dev->max_own = max_own;
	dev->max_bytes = max_bytes;
	dev->super.close_device = pin_close;
	dev->super.drop_device = pin_drop;
	dev->super.fill_path = pin_fill_path;
	dev->super.stroke_path = pin_stroke_path;
	dev->super.clip_path = pin_clip_path;
	dev->super.clip_stroke_path = pin_clip_stroke_path;
	dev->super.fill_text = pin_fill_text;
	dev->super.stroke_text = pin_stroke_text;
	dev->super.clip_text = pin_clip_text;
	dev->super.clip_stroke_text = pin_clip_stroke_text;
	dev->super.ignore_text = pin_ignore_text;
	dev->super.fill_shade = pin_shade;
	dev->super.fill_image = pin_fill_image;
	dev->super.fill_image_mask = pin_fill_image_mask;
	dev->super.clip_image_mask = pin_clip_image_mask;
	dev->super.pop_clip = pin_pop_clip;
	dev->super.begin_mask = pin_begin_mask;
	dev->super.end_mask = pin_end_mask;
	dev->super.begin_group = pin_begin_group;
	dev->super.end_group = pin_end_group;
	dev->super.begin_tile = pin_begin_tile;
	dev->super.end_tile = pin_end_tile;
	dev->super.render_flags = pin_render_flags;
	dev->super.set_default_colorspaces = pin_defaults;
	dev->super.begin_layer = pin_begin_layer;
	dev->super.end_layer = pin_end_layer;
	dev->super.begin_structure = pin_begin_structure;
	dev->super.end_structure = pin_end_structure;
	dev->super.begin_metatext = pin_begin_metatext;
	dev->super.end_metatext = pin_end_metatext;
	fz_try(ctx)
	{
		dev->list = fz_new_list_device(ctx, list);
		fz_run_page(ctx, page, &dev->super, fz_identity, &cookie);
		fz_close_device(ctx, &dev->super);
		/* What the page read after its last drawing counts too. */
		meter(dev);
		*pinned = dev->bytes;
	}
	fz_always(ctx)
		fz_drop_device(ctx, &dev->super);
	fz_catch(ctx)
		fz_rethrow(ctx);
	return !cookie.abort;
}
