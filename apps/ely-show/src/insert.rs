//! The Insert and View menus (SHOW-03 to 06).

use ely_gpui_component::secondary;
use ely_office::prelude::*;
use ely_ui::commands;
use gpui::{App, Context, Div, InteractiveElement as _, KeyBinding, Menu, MenuItem, actions};

use crate::deck::Deck;

actions!(
    show,
    [
        InsertTextBox,
        InsertRectangle,
        InsertEllipse,
        InsertTriangle,
        InsertLine,
        InsertArrow,
        InsertConnector,
        InsertPicture,
        InsertMedia,
        InsertTable,
        InsertChart,
        InsertLink,
        InsertRemark,
        ShowRemarks,
        SlideMaster,
        SnapToGrid,
        SnapToGuides,
        AddHorizontalGuide,
        AddVerticalGuide
    ]
);

/// Insert and View; View checks what is on.
pub fn menus((grid, guides, remarks): (bool, bool, bool), cx: &App) -> [Menu; 2] {
    let label = |key: &str| Deck::text(cx, key, &[]);
    let media = ely_platform::media::BUILT
        .then(|| MenuItem::action(label("show.insert.media"), InsertMedia));
    let insert = [
        MenuItem::action(label("show.insert.text"), InsertTextBox),
        MenuItem::separator(),
        MenuItem::submenu(Menu::new(label("show.insert.shape")).items([
            MenuItem::action(label("show.insert.rectangle"), InsertRectangle),
            MenuItem::action(label("show.insert.ellipse"), InsertEllipse),
            MenuItem::action(label("show.insert.triangle"), InsertTriangle),
            MenuItem::action(label("show.insert.line"), InsertLine),
            MenuItem::action(label("show.insert.arrow"), InsertArrow),
            MenuItem::action(label("show.insert.connector"), InsertConnector),
        ])),
        MenuItem::separator(),
        MenuItem::action(label("show.insert.picture"), InsertPicture),
    ]
    .into_iter()
    .chain(media)
    .chain([
        MenuItem::action(label("show.insert.table"), InsertTable),
        MenuItem::action(label("show.insert.chart"), InsertChart),
        MenuItem::separator(),
        MenuItem::action(label("doc.insert.link"), InsertLink),
        MenuItem::action(label("show.insert.remark"), InsertRemark),
    ]);
    let insert = Menu::new(label("menu.insert")).items(insert);
    let view = Menu::new(label("menu.view")).items([
        MenuItem::action(label("show.masters.edit"), SlideMaster),
        MenuItem::separator(),
        MenuItem::action(label("show.view.remarks"), ShowRemarks).checked(remarks),
        MenuItem::separator(),
        MenuItem::action(label("show.view.snap_grid"), SnapToGrid).checked(grid),
        MenuItem::action(label("show.view.snap_guides"), SnapToGuides).checked(guides),
        MenuItem::separator(),
        MenuItem::action(label("show.view.guide_across"), AddHorizontalGuide),
        MenuItem::action(label("show.view.guide_down"), AddVerticalGuide),
        MenuItem::separator(),
        ely_ui::commands::left_panel_item(cx),
        ely_ui::commands::right_panel_item(cx),
        MenuItem::separator(),
    ]);
    let view = view.items(ely_office::zoom_items(true, cx));
    [insert, view]
}

/// Binds an action to an object command.
macro_rules! run {
    ($root:expr, $cx:expr, $action:ty, $id:literal, $values:expr) => {
        $root.on_action(
            $cx.listener(|deck, _: &$action, _, cx| deck.object_command($id, $values, cx)),
        )
    };
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        secondary!("k"),
        InsertLink,
        Some(commands::CONTEXT),
    )]);
}

pub fn bind(root: Div, cx: &mut Context<Deck>) -> Div {
    let root = run!(root, cx, InsertTextBox, "draw.text", &["true"]);
    let root = run!(
        root,
        cx,
        InsertRectangle,
        "draw.shape",
        &["rectangle", "true"]
    );
    let root = run!(root, cx, InsertEllipse, "draw.shape", &["ellipse", "true"]);
    let root = run!(
        root,
        cx,
        InsertTriangle,
        "draw.shape",
        &["isosceles-triangle", "true"]
    );
    let root = run!(root, cx, InsertLine, "draw.line", &[]);
    let root = run!(root, cx, InsertArrow, "draw.arrow", &[]);
    let root = run!(root, cx, InsertConnector, "draw.connector", &[]);
    let root = run!(root, cx, SnapToGrid, "view.snap_grid", &[]);
    let root = run!(root, cx, SnapToGuides, "view.snap_guides", &[]);
    root.on_action(cx.listener(|deck, _: &InsertPicture, _, cx| deck.pick_picture(false, cx)))
        .on_action(cx.listener(|deck, _: &InsertMedia, _, cx| deck.pick_media(cx)))
        .on_action(cx.listener(|deck, _: &InsertTable, _, cx| deck.ask_table(cx)))
        .on_action(cx.listener(|deck, _: &InsertChart, _, cx| deck.ask_chart(cx)))
        .on_action(cx.listener(|deck, _: &InsertLink, _, cx| deck.ask_link(cx)))
        .on_action(cx.listener(|deck, _: &InsertRemark, _, cx| deck.ask_remark(None, cx)))
        .on_action(cx.listener(|deck, _: &SlideMaster, _, cx| deck.toggle_masters(cx)))
        .on_action(cx.listener(|deck, _: &ShowRemarks, _, cx| deck.toggle_remarks(cx)))
        .on_action(cx.listener(|deck, _: &AddHorizontalGuide, _, cx| deck.add_guide(false, cx)))
        .on_action(cx.listener(|deck, _: &AddVerticalGuide, _, cx| deck.add_guide(true, cx)))
}

impl Deck {
    /// Runs an object command; the next read shows the result.
    pub fn object_command(&mut self, id: &str, values: &[&str], cx: &mut Context<Self>) {
        let Some(tab) = self.core.active() else {
            return;
        };
        self.run_in(Some(tab), id, values, cx);
        self.force_reread(tab, cx);
    }

    /// Inserts a picture, or replaces the selected one.
    pub fn pick_picture(&mut self, replace: bool, cx: &mut Context<Self>) {
        self.pick(false, cx, move |deck, path, cx| {
            let url = ely_lok::file_url(&path);
            let id = if replace {
                "image.replace"
            } else {
                "image.insert"
            };
            deck.object_command(id, &[&url], cx)
        });
    }

    /// Shows comments, or properties, in the right column.
    pub(crate) fn toggle_remarks(&mut self, cx: &mut Context<Self>) {
        self.remarks_open = !self.remarks_open;
        if self.remarks_open {
            ely_ui::settings::panels::show(false, true, cx);
        }
        self.snap_menus = None;
        self.sync_menus(cx);
        cx.notify();
    }

    /// Runs `command`, its values from the slide size then.
    pub(crate) fn sized(
        &mut self,
        id: u64,
        command: &'static str,
        values: impl FnOnce((i64, i64)) -> Vec<String> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let write = move |worker: &mut ely_lok::Worker, doc: &ely_lok::Doc| {
            // A resize may be queued ahead.
            let values = values(crate::design::mm100(doc.size(worker)?));
            let values: Vec<&str> = values.iter().map(String::as_str).collect();
            worker.run(doc, command, &values)
        };
        let then = move |deck: &mut Self,
                         done: std::io::Result<()>,
                         _: &mut gpui::Window,
                         cx: &mut Context<Self>| {
            if let Err(error) = done {
                deck.engine_failed(&error.to_string(), cx);
            }
            deck.force_reread(id, cx);
        };
        self.write_in(id, write, std::io::Result::is_ok, then, cx);
    }

    /// A guide through the middle of the slide.
    pub(crate) fn add_guide(&mut self, vertical: bool, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return;
        };
        let middle = move |(w, h): (i64, i64)| match vertical {
            true => vec!["1".into(), (w / 2).to_string(), "0".into()],
            false => vec!["0".into(), "0".into(), (h / 2).to_string()],
        };
        self.sized(id, "guide.add", middle, cx);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn insert_media_shows_only_where_it_plays() {
        let cx = gpui::TestAppContext::single();
        cx.update(ely_gpui_component::init_for_tests);
        let (offered, total) = cx.update(|cx| {
            ely_ui::settings::install_defaults(cx);
            ely_ui::i18n::install_as("en-US", cx);
            let media = crate::deck::Deck::text(cx, "show.insert.media", &[]);
            let link = crate::deck::Deck::text(cx, "doc.insert.link", &[]);
            let shape = crate::deck::Deck::text(cx, "show.insert.shape", &[]);
            let [insert, _] = super::menus((false, false, false), cx);
            let names = |items: &[gpui::MenuItem]| -> Vec<_> {
                let names = items.iter().filter_map(|item| match item {
                    gpui::MenuItem::Action { name, .. } => Some(name.clone()),
                    _ => None,
                });
                names.collect()
            };
            let shapes = insert.items.iter().find_map(|item| match item {
                gpui::MenuItem::Submenu(menu) if menu.name == shape => Some(names(&menu.items)),
                _ => None,
            });
            assert_eq!(shapes.map(|shapes| shapes.len()), Some(6), "six shapes");
            let names = names(&insert.items);
            assert!(names.contains(&link), "Insert offers a hyperlink");
            (names.contains(&media), names.len())
        });
        assert_eq!(offered, ely_platform::media::BUILT);
        assert!(total >= 6, "the rest stay: {total}");
    }
}
