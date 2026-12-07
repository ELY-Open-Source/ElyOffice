//! What ElyShow keeps per deck.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use ely_lok::{
    Sheets,
    history::Step,
    show::{Design, Objects},
};
use gpui::RenderImage;

/// Parts, edits, caret and selected frame.
pub type Seen = (u64, u64, bool, Option<ely_lok::Rect>);

/// What ElyShow keeps per deck.
#[derive(Default)]
pub struct Extra {
    pub slides: Sheets,
    /// The normal slides' kernel ids, in order, as read.
    pub slide_ids: Vec<u64>,
    /// The revision a hidden tab's ids were asked at.
    pub ids_rev: Option<u64>,
    /// The newest read's live slides, and its document.
    pub live: Option<(ely_lok::Doc, std::collections::HashSet<u64>)>,
    /// The document as the last read saw it.
    pub read_at: Option<ely_lok::Doc>,
    /// What the view showed at the last read.
    pub read: Option<Seen>,
    pub reading: bool,
    pub design: Option<Design>,
    pub objects: Option<Objects>,
    pub notes: Option<ely_lok::show::Notes>,
    pub remarks: Vec<ely_lok::show::Remark>,
    /// The shown slide's transition and effects; none on a master.
    pub motion: Option<(ely_lok::show::Transition, Vec<ely_lok::show::Effect>)>,
    pub media: Vec<ely_lok::show::Media>,
    /// Counts completed reads.
    pub reads: u64,
    /// The slide size in twips.
    pub size: (i64, i64),
    /// Undo and redo lists at the last read.
    pub history: Option<(Vec<Step>, Vec<Step>)>,
    /// A size sent (1/100 mm) and its input, until read.
    pub size_asked: Option<((i64, i64), u64)>,
    /// A transition sent for a slide, until read back.
    pub transition_asked: Option<(String, ely_lok::show::Transition, u64)>,
    /// Pictures by slide name; stale ones show until repainted.
    pub thumbs: HashMap<String, Arc<RenderImage>>,
    pub retired: ely_gpui_component::primitives::Retired,
    pub stale: HashSet<String>,
    /// Pictures that failed; retried after the next read.
    pub failed: HashSet<String>,
    pub painting: bool,
    /// By slide id: the countdown shows draw.
    pub timers: HashMap<u64, crate::slideshow::timer::Timer>,
    pub kept: crate::keep::Kept,
    pub clocks: Option<gpui::Entity<crate::slideshow::timer::Clocks>>,
    /// By slide id: the ElyTable sheet shows draw.
    pub scoreboards: HashMap<u64, crate::slideshow::scoreboard::Source>,
    /// The parts are masters.
    pub masters: bool,
    /// The pictures were painted with Ely's scheme.
    pub lit: bool,
}

impl Extra {
    /// The size shown, 1/100 mm: asked, else the read page.
    pub fn shown_size(&self) -> (i64, i64) {
        match (self.size_asked, &self.design) {
            (Some((size, _)), _) => size,
            (None, Some(design)) => design.size,
            (None, None) => crate::design::mm100(self.size),
        }
    }

    /// The size input that landed before this read began.
    pub fn size_landed(&self, view: &ely_lok::LokView) -> Option<u64> {
        let (_, seq) = self.size_asked?;
        view.reached(seq).then_some(seq)
    }

    /// Forgets the asked size once read after landing.
    pub fn settle_size(&mut self, landed: Option<u64>) {
        if self.size_asked.is_some_and(|(_, seq)| landed == Some(seq)) {
            self.size_asked = None;
        }
    }
}

/// Undid or redid; a capped list only drops its oldest.
pub fn undid((undo, redo): &(Vec<Step>, Vec<Step>), now: &(Vec<Step>, Vec<Step>)) -> bool {
    undo.first().is_some_and(|newest| !now.0.contains(newest))
        || now.0.iter().any(|step| redo.contains(step))
}
