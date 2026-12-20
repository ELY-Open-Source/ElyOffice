//! A carried object's see-through copy, cut from its tiles (#260).

use std::sync::Arc;

use gpui::{
    AnyElement, Bounds, ContentMask, Corners, Entity, IntoElement, ParentElement, Pixels, Point,
    RenderImage, Styled, Window, canvas, div,
};

use super::LokView;

/// How much of the object the copy shows.
const SEEN: f32 = 0.6;

/// The tiles under the pressed frame, and where they go.
#[derive(Clone)]
pub(super) struct Shade {
    tiles: Vec<(Bounds<Pixels>, Arc<RenderImage>)>,
    shift: Point<Pixels>,
    clip: Bounds<Pixels>,
}

impl Shade {
    /// Cuts tiles under `from`, shown at `to`, page shift `dx`.
    pub(super) fn cut(
        tiles: &[(Bounds<Pixels>, Arc<RenderImage>, Bounds<Pixels>)],
        dx: Pixels,
        (from, to): (Bounds<Pixels>, Bounds<Pixels>),
    ) -> Self {
        let tiles = tiles
            .iter()
            .map(|(rect, image, _)| {
                let mut rect = *rect;
                rect.origin.x += dx;
                (rect, Arc::clone(image))
            })
            .filter(|(rect, _)| rect.intersects(&from))
            .collect();
        Shade {
            tiles,
            shift: to.origin - from.origin,
            clip: to,
        }
    }

    fn paint(&self, window: &mut Window) {
        window.with_content_mask(Some(ContentMask { bounds: self.clip }), |window| {
            for (rect, image) in &self.tiles {
                let rect = Bounds {
                    origin: rect.origin + self.shift,
                    size: rect.size,
                };
                let painted =
                    window.paint_image(rect, rect, Corners::default(), Arc::clone(image), 0, false);
                if let Err(error) = painted {
                    log::error!("lok: the carried copy did not paint: {error}");
                }
            }
        });
    }
}

impl LokView {
    /// The copy's tile count and place, as last painted (tests).
    #[cfg(any(test, feature = "test-support"))]
    pub fn shade_now(&self) -> Option<(usize, Bounds<Pixels>)> {
        self.shade
            .as_ref()
            .map(|shade| (shade.tiles.len(), shade.clip))
    }

    /// The copy's layer while an object is carried.
    pub(super) fn shade_layer(&self, this: Entity<Self>) -> Option<AnyElement> {
        self.shadow()?;
        let paint = move |_, _: (), window: &mut Window, app: &mut gpui::App| {
            if let Some(shade) = this.read(app).shade.clone() {
                shade.paint(window);
            }
        };
        let layer = canvas(|_, _, _| (), paint).size_full();
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .opacity(SEEN)
                .child(layer)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, point, px, size};

    use super::Shade;

    #[test]
    fn the_copy_takes_only_the_tiles_under_the_pressed_frame() {
        let square =
            |x: f32, y: f32, side: f32| Bounds::new(point(px(x), px(y)), size(px(side), px(side)));
        let image = std::sync::Arc::new(gpui::RenderImage::new(Vec::new()));
        let tiles = [
            (
                square(0.0, 0.0, 100.0),
                image.clone(),
                square(0.0, 0.0, 400.0),
            ),
            (square(300.0, 300.0, 100.0), image, square(0.0, 0.0, 400.0)),
        ];
        let (from, to) = (square(10.0, 10.0, 50.0), square(110.0, 60.0, 50.0));
        let shade = Shade::cut(&tiles, px(0.0), (from, to));
        assert_eq!(shade.tiles.len(), 1, "the far tile stays out");
        assert_eq!(shade.shift, point(px(100.0), px(50.0)));
        assert_eq!(
            shade.clip, to,
            "the copy shows only inside the carried frame"
        );
        // Partly out of view: the copy keeps its tiles.
        let near = (square(0.0, 0.0, 100.0), tiles[0].1.clone(), tiles[0].2);
        let edge = Shade::cut(&[near], px(0.0), (square(80.0, 10.0, 50.0), to));
        assert_eq!((edge.tiles.len(), edge.clip), (1, to));
        // No tiles yet: the copy paints nothing.
        assert!(Shade::cut(&[], px(0.0), (from, to)).tiles.is_empty());
        // A page shifted right moves its tiles with it.
        assert!(
            Shade::cut(&tiles[..1], px(200.0), (from, to))
                .tiles
                .is_empty()
        );
    }
}
