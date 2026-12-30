//! ElyDoc's window: document tabs over one LOK worker (§8.1).

use ely_gpui_component::secondary;
use std::sync::Arc;

use ely_lok::{LokError, LokView, review::Counts};
use ely_office::{Core, Kind, prelude::*};
use ely_platform::AppId;
use ely_ui::{Root, Shell, commands};
use gpui::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Window, div,
};

use crate::actions::Dialog;
use crate::files::Template;
use crate::props::Props;
use crate::review::Review;

/// A word count state, and the edits under a selection.
type Counted = (Option<String>, Option<(u64, u64)>);

/// What ElyDoc keeps per tab.
#[derive(Default)]
pub struct Extra {
    /// The kernel's counts, read when its word count moves.
    pub counts: Option<Counts>,
    /// The word count state last asked about.
    pub counted: Option<Counted>,
    /// A count is on its way.
    pub counting: bool,
    /// Missing fonts picked for since it loaded (#264).
    pub repicked: std::collections::BTreeSet<String>,
}

pub struct Docs {
    pub core: Core<Docs>,
    pub dialog: Option<Dialog>,
    /// The opening its own close just closed, for its confirm.
    pub dismissed: Option<u64>,
    pub props: Entity<Props>,
    pub bar: Entity<crate::props::Bar>,
    pub minibar: Entity<crate::minibar::MiniBar>,
    pub review: Entity<Review>,
    /// The original shown, and its reports.
    original: Option<(gpui::EntityId, gpui::Subscription)>,
    /// What the right column shows.
    pub side: Side,
    pub offer: Option<ely_ui::menu::Offer<ely_lok::menu::Offered>>,
    pub merge: Entity<crate::merge::Merge>,
    pub column: Entity<crate::chrome::Column>,
    pub navigator: Entity<crate::navigate::Navigator>,
    /// Where jumps left from, latest last.
    pub back: Vec<(u64, crate::navigate::Place)>,
    /// Last jump: tab, input, scroll after, target.
    pub going: Option<(u64, u64, (i32, i32), ely_lok::Rect)>,
    /// Dialog reads asked; a dialog or tab change voids older.
    pub dialog_asked: u64,
    dialog_seen: Seen,
    /// Undo, Redo and page items, as the menus show.
    menu_state: MenuState,
    /// Symbols inserted since the start, the last first.
    pub(crate) recent_symbols: Vec<char>,
}

/// Undo/Redo, pages, back, marks, auto spellcheck, Edit items, tables.
pub(crate) type MenuState = (
    (bool, bool),
    bool,
    bool,
    bool,
    bool,
    bool,
    crate::insert::Tables,
);

/// Open dialog kinds, Ely's and the shell's, and the tab.
type Seen = (
    Option<std::mem::Discriminant<Dialog>>,
    Option<std::mem::Discriminant<ely_office::Dialog>>,
    Option<u64>,
);

/// The right column's panels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Props,
    Review,
    Merge,
}

impl Host for Docs {
    type Extra = Extra;
    type Engine = ely_office::Lok;
    const KIND: Kind = Kind {
        app: AppId::Doc,
        kept: &["docx", "odt", "doc", "rtf", "fodt", "txt"],
        save_as: &["docx", "odt"],
        macros: Some(&["docm", "dotm"]),
    };

    fn core(&self) -> &Core<Self> {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core<Self> {
        &mut self.core
    }

    fn asking(&self, cx: &App) -> bool {
        self.dialog.is_some() || self.core.dialog.is_some() || self.props.read(cx).naming()
    }

    fn locked(&self, cx: &App) -> Option<&'static str> {
        self.behind_original(cx)
            .then_some("doc.review.view.read_only")
    }

    /// Tab stops come with the events: the view's state.
    fn read_at(&self, tab: u64, cx: &gpui::App) -> Option<ely_lok::Doc> {
        self.tab(tab).map(|tab| tab.view.read(cx).read_at())
    }

    fn observed(&mut self, id: u64, view: &Entity<LokView>, cx: &mut Context<Self>) {
        self.count(id, view, cx);
        self.found(id, view, cx);
        self.offer_menu(id, view, cx);
    }

    fn formula_opened(&mut self, view: &Entity<LokView>, cx: &mut Context<Self>) {
        // Its own page, still in front.
        if self.displayed_view(cx).as_ref() == Some(view) {
            self.edit_formula(false, cx);
        }
    }

    /// A dialog about a closed tab goes with it.
    fn tab_closed(
        &mut self,
        tab: &ely_office::Tab<Extra, ely_office::Lok>,
        cx: &mut Context<Self>,
    ) {
        self.forget_colours(tab.id, cx);
        if matches!(self.dialog, Some(Dialog::Output { tab: of, .. }) if of == tab.id) {
            self.dialog = None;
            cx.notify();
        }
    }

    /// Its dialogs serve the active tab.
    fn asks_about(&self, id: u64) -> bool {
        match &self.dialog {
            Some(Dialog::Output { tab, .. }) => *tab == id,
            Some(Dialog::Templates | Dialog::Tint { .. }) | None => false,
            Some(_) => self.core.active() == Some(id),
        }
    }

    fn search_from(&self, cx: &App) -> Option<ely_office::Spot> {
        // Back returns to no place in the original.
        self.displayed_view(cx).and_then(|_| self.place(cx))
    }

    fn search_left(&mut self, from: ely_office::Spot, cx: &mut Context<Self>) {
        self.back.push(from);
        cx.notify();
    }

    fn front_view(&self, id: u64, cx: &App) -> Option<Entity<LokView>> {
        let original = self.review.read(cx).original_view();
        original.filter(|_| self.core.active() == Some(id))
    }

    fn tab_opened(&mut self, id: u64, cx: &mut Context<Self>) {
        self.follow_deletions(id, cx);
        self.follow_colours(id, cx);
        self.tint_tab(id, cx);
    }

    fn tab_shown(&mut self, id: u64, cx: &mut Context<Self>) {
        self.follow_deletions(id, cx);
        // The last tab's original goes before Find looks.
        self.show_review(cx);
        self.follow_front(cx);
    }
}

/// ElyDoc's menus after File; `state` sets enablement and checks.
pub(crate) fn menus(
    (undo, pages, back, marks, spell, shown, tables): MenuState,
    cx: &App,
) -> Vec<gpui::Menu> {
    let text = |key: &str| ely_ui::i18n::text(cx, key, &[]);
    vec![
        crate::menu::edit_menu(undo, shown, cx),
        gpui::Menu::new(text("menu.view")).items(
            ely_office::zoom_items(false, cx).into_iter().chain([
                gpui::MenuItem::action(text("doc.zoom.fit_width"), crate::status::FitWidth)
                    .disabled(!pages),
                gpui::MenuItem::action(text("doc.zoom.fit_page"), crate::status::FitPage)
                    .disabled(!pages),
                gpui::MenuItem::separator(),
                gpui::MenuItem::action(text("doc.goto.open"), crate::status::GoToPage)
                    .disabled(!pages),
                gpui::MenuItem::action(
                    text("doc.view.formatting_marks"),
                    crate::insert::ToggleFormattingMarks,
                )
                .checked(marks)
                .disabled(!pages),
                gpui::MenuItem::separator(),
                crate::tint::menu(cx),
                gpui::MenuItem::separator(),
                ely_ui::commands::left_panel_item(cx),
                ely_ui::commands::right_panel_item(cx),
            ]),
        ),
        crate::insert::menu(tables, pages, cx),
        crate::format::menu(pages, cx),
        crate::review::menu(pages, spell, cx),
        crate::merge::menu(back, cx),
    ]
}

/// Binds ElyDoc's own chords; the page's stay on the page.
pub(crate) fn bind_keys(cx: &mut App) {
    use crate::insert::{
        InsertColumnBreak, InsertNonBreakingSpace, InsertPageBreak, StyleHeading1, StyleHeading2,
        StyleHeading3, StyleNormal, ToggleFormattingMarks, UpdateFields,
    };
    let at = Some(commands::CONTEXT);
    // A field, box or dialog keeps these chords to itself.
    let page = Some(ely_lok::CONTEXT);
    cx.bind_keys([
        gpui::KeyBinding::new(secondary!("["), crate::navigate::GoBack, at),
        gpui::KeyBinding::new(secondary!("g"), crate::status::GoToPage, at),
        gpui::KeyBinding::new(secondary!("shift-g"), crate::status::WordCount, at),
        // Shift+8, as every platform reports it.
        gpui::KeyBinding::new(secondary!("*"), ToggleFormattingMarks, at),
        // ElyTable pastes values with this chord.
        gpui::KeyBinding::new(secondary!("shift-v"), ely_lok::PasteText, page),
        gpui::KeyBinding::new(secondary!("alt-0"), StyleNormal, page),
        gpui::KeyBinding::new(secondary!("alt-1"), StyleHeading1, page),
        gpui::KeyBinding::new(secondary!("alt-2"), StyleHeading2, page),
        gpui::KeyBinding::new(secondary!("alt-3"), StyleHeading3, page),
    ]);
    let chords = vec![
        gpui::KeyBinding::new(secondary!("shift-space"), InsertNonBreakingSpace, page),
        gpui::KeyBinding::new(secondary!("enter"), InsertPageBreak, page),
        gpui::KeyBinding::new(secondary!("shift-enter"), InsertColumnBreak, page),
        gpui::KeyBinding::new("f9", UpdateFields, page),
        gpui::KeyBinding::new("alt-shift-up", crate::navigate::jump::MoveParagraphUp, page),
        gpui::KeyBinding::new(
            "alt-shift-down",
            crate::navigate::jump::MoveParagraphDown,
            page,
        ),
        gpui::KeyBinding::new(secondary!("k"), crate::refs::InsertLink, page),
        gpui::KeyBinding::new(secondary!("shift-e"), crate::review::TrackChanges, page),
        gpui::KeyBinding::new(secondary!("alt-m"), crate::refs::InsertComment, page),
        // The Dock takes Cmd+Option+D.
        #[cfg(target_os = "macos")]
        gpui::KeyBinding::new("cmd-alt-e", crate::refs::InsertEndnote, page),
        #[cfg(not(target_os = "macos"))]
        gpui::KeyBinding::new("ctrl-alt-d", crate::refs::InsertEndnote, page),
        #[cfg(not(target_os = "macos"))]
        gpui::KeyBinding::new("ctrl-alt-f", crate::refs::InsertFootnote, page),
    ];
    ely_office::bind_page_keys(chords, cx);
    ely_office::bind_find_keys(cx);
}

/// The window root with a blank document.
pub fn open(app: AppId, window: &mut Window, cx: &mut App) -> Entity<Root> {
    ely_lok::init(cx);
    let (worker, stop, work) = match ely_office::start(app, cx) {
        Ok(started) => started,
        Err(error) => ely_platform::startup::fail(app, &format!("{error}")),
    };
    let docs = crate::window::docs(|cx| Core::new(worker, stop, work, cx), cx);
    bind_keys(cx);
    ely_office::bind_zoom_keys(cx);
    ely_office::bind_undo_keys(cx);
    crate::format::bind_keys(cx);
    let root = crate::window::root(&docs, window, cx);
    let launched = ely_ui::launch_files(cx);
    docs.update(cx, |docs, cx| match launched.is_empty() {
        true => docs.new_from(Template::Blank, cx),
        false => launched
            .into_iter()
            .for_each(|path| docs.open_file(path, cx)),
    });
    ely_ui::on_ask(cx, |ask, cx| {
        ely_office::remote::route(ask, cx, Docs::answer_request)
    });
    // Files go to their window; with none, the front one.
    ely_ui::on_open(cx, |path, window, cx| {
        let front = crate::window::front(window, cx).ok_or("no window takes the file")?;
        front.update(cx, |docs, cx| docs.open_file(path, cx));
        Ok(())
    });
    root
}

impl Docs {
    pub fn new(core: Core<Self>, cx: &mut Context<Self>) -> Self {
        let worker = Arc::clone(&core.worker);
        let props = cx.new(|_| Props::new(Arc::clone(&worker)));
        let bar = cx.new(|cx| crate::props::Bar::new(props.clone(), cx));
        let docs_entity = cx.entity();
        let minibar = cx.new(|cx| crate::minibar::MiniBar::new(&docs_entity, cx));
        let review = cx.new(|_| Review::new(Arc::clone(&worker)));
        let weak = cx.weak_entity();
        let merge = cx.new(|_| crate::merge::Merge::new(weak.clone()));
        let column = cx.new(|_| crate::chrome::Column { docs: weak.clone() });
        let navigator = cx.new(|_| crate::navigate::Navigator::new(weak, Arc::clone(&worker)));
        let failed = |docs: &mut Docs, error: &LokError, cx: &mut Context<Docs>| {
            docs.engine_failed(&error.0, cx)
        };
        cx.subscribe(&props, move |docs, _, error, cx| failed(docs, error, cx))
            .detach();
        cx.subscribe(&props, |docs, _, _: &crate::props::Held, cx| {
            docs.no_document(cx)
        })
        .detach();
        cx.subscribe(&review, move |docs, _, error, cx| failed(docs, error, cx))
            .detach();
        cx.observe(&review, |docs, _, cx| docs.follow_original(cx))
            .detach();
        cx.subscribe(&navigator, move |docs, _, error, cx| {
            failed(docs, error, cx)
        })
        .detach();
        cx.observe_self(|docs, _| docs.watch_dialogs()).detach();
        // The window that comes to the front shows its menus.
        cx.observe_global::<ely_ui::tray::Front>(|docs: &mut Docs, cx| {
            if ely_ui::tray::main(cx) == docs.core.window {
                let state = docs.menu_now(cx);
                docs.install_menus(state, cx);
                if let Some(id) = docs.core.active() {
                    docs.follow_deletions(id, cx);
                }
            }
        })
        .detach();
        Docs {
            core,
            dialog: None,
            dismissed: None,
            props,
            bar,
            minibar,
            review,
            original: None,
            side: Side::Props,
            offer: None,
            merge,
            column,
            navigator,
            back: Vec::new(),
            going: None,
            dialog_asked: 0,
            dialog_seen: (None, None, None),
            menu_state: MenuState::default(),
            recent_symbols: Vec::new(),
        }
    }

    /// Find searches the original while it shows, then the document.
    fn follow_original(&mut self, cx: &mut Context<Self>) {
        let original = self.review.read(cx).original_view();
        let of = original.as_ref().map(Entity::entity_id);
        if self.original.as_ref().map(|(of, _)| *of) == of {
            return;
        }
        self.original = original.map(|view| {
            let heard = cx.subscribe(&view, |docs, view, _: &ely_lok::Reported, cx| {
                if let Some(id) = docs.core.active() {
                    docs.found(id, &view, cx);
                }
            });
            (view.entity_id(), heard)
        });
        self.follow_front(cx);
    }

    /// Shows `side` in the right column, opening it.
    pub fn show_side(&mut self, side: Side, cx: &mut Context<Self>) {
        self.side = side;
        ely_ui::settings::panels::show(false, true, cx);
        cx.notify();
    }

    /// A dialog or tab change ends earlier dialog reads.
    fn watch_dialogs(&mut self) {
        let ely = self.dialog.as_ref().map(std::mem::discriminant);
        let now = (
            ely,
            self.core.dialog.as_ref().map(std::mem::discriminant),
            self.core.active(),
        );
        if self.dialog_seen != now {
            self.dialog_seen = now;
            self.dialog_asked += 1;
        }
    }

    pub fn text(cx: &App, key: &str, args: &[(&str, &str)]) -> SharedString {
        ely_ui::i18n::text(cx, key, args)
    }

    /// A new untitled document from a bundled template (DOC-01).
    pub fn new_from(&mut self, template: Template, cx: &mut Context<Self>) {
        let name = format!("{}.fodt", template.key());
        self.new_from_text(&name, &template.fodt(cx), cx);
    }
}

impl Docs {
    /// What the menus show of the front document.
    pub(crate) fn menu_now(&self, cx: &App) -> MenuState {
        let able = self
            .active_tab()
            .filter(|_| !self.behind_original(cx))
            .map_or((false, false), |tab| {
                ely_office::undo_able(tab.view.read(cx))
            });
        let view = self.displayed_view(cx);
        let pages = view
            .as_ref()
            .is_some_and(|view| !view.read(cx).pages().is_empty());
        let marks = view
            .as_ref()
            .is_some_and(|view| view.read(cx).state(".uno:ControlCodes") == Some("true"));
        let spell = view
            .as_ref()
            .is_some_and(|view| view.read(cx).state(".uno:SpellOnline") == Some("true"));
        // The original takes no edits, but copies and finds.
        let shown = self
            .zoom_view(cx)
            .is_some_and(|view| !view.read(cx).pages().is_empty());
        let tables = self
            .active_tab()
            .filter(|_| !self.behind_original(cx))
            .map(|tab| {
                let view = tab.view.read(cx);
                let offers = |uno| view.state(uno) == Some("enabled");
                crate::insert::Tables {
                    split: offers(".uno:ConvertTableToText") && offers(".uno:SplitTable"),
                    from_text: offers(".uno:ConvertTextToTable"),
                    to_text: offers(".uno:ConvertTableToText"),
                }
            })
            .unwrap_or_default();
        let back = self.can_back(cx);
        (able, pages, back, marks, spell, shown, tables)
    }

    /// Greys menu items the front document cannot take.
    fn sync_menus(&mut self, cx: &mut Context<Self>) {
        // The app has one menu: the front window's.
        if ely_ui::tray::main(cx) != self.core.window {
            return;
        }
        let state = self.menu_now(cx);
        if state != self.menu_state {
            self.install_menus(state, cx);
        }
    }

    /// Installs this window's menus, whatever was there.
    pub(crate) fn install_menus(&mut self, state: MenuState, cx: &mut Context<Self>) {
        self.menu_state = state;
        log::info!(
            "doc: undo {}, redo {}, page items {}",
            state.0.0,
            state.0.1,
            state.1
        );
        cx.defer(move |cx| {
            ely_ui::set_document_menus(AppId::Doc, &ely_ui::commands::FILE, menus(state, cx), cx);
            cx.refresh_windows();
        });
    }
}

impl Render for Docs {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_menus(cx);
        self.drop_stale_dialog(cx);
        let title = self
            .active_tab()
            .map_or_else(|| AppId::Doc.name().into(), |tab| tab.name.clone());
        let side = self.side_view(cx);
        let shell = Shell::new(title, &self.core.focus)
            .tabs_leading(self.home_button(cx))
            .tabs(self.tab_strip(cx))
            .left(self.left_view(cx))
            .right(side)
            .status(self.status(cx))
            .child(self.body(cx));
        let root = div()
            .size_full()
            .key_context(commands::CONTEXT)
            .track_focus(&self.core.focus)
            .on_action(cx.listener(Self::on_new))
            .on_action(cx.listener(Self::on_open))
            .on_action(cx.listener(Self::on_save))
            .on_action(cx.listener(Self::on_save_as))
            .on_action(cx.listener(Self::on_close_tab))
            .child(shell)
            .children(self.core_dialog(cx))
            .children(self.dialog_element(window, cx))
            .children(self.tab_menu(cx));
        let root = Self::bind_find(root, cx);
        Self::bind_undo(
            Self::bind_zoom(
                crate::format::bind(
                    crate::menu::bind_edit(
                        crate::navigate::jump::bind(
                            crate::tint::bind(crate::insert::bind(root, cx), cx),
                            cx,
                        ),
                        cx,
                    ),
                    cx,
                ),
                cx,
            ),
            cx,
        )
    }
}

impl Zooming for Docs {
    /// The view on screen: the original while it shows.
    fn zoom_view(&self, cx: &App) -> Option<Entity<LokView>> {
        if self.core.shared.get().stopped.is_some() {
            return None;
        }
        let original = self.review.read(cx).original_view();
        original.or_else(|| self.active_tab().map(|tab| tab.view.clone()))
    }
}
