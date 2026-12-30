//! The data dialogs: sort, filter, duplicates, columns.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, SegmentedControl},
    forms::{Checkbox, CheckboxGroup, Choice, Input, InputEvent, SearchInput, Switch, TextInput},
    layout::Scrollbar,
    overlays::{Close, Dialog as Card},
    primitives::{Icon, IconName, Severity},
    tables::{FilterBuilder, FilterRule, SortBuilder, SortKey},
    theme::{ActiveTheme as _, ControlSize, IconSize, Radius, TextSize},
};
use ely_lok::sheet::{self, Entry, Selection};
use ely_office::prelude::*;
use gpui::{
    AnyElement, App, AppContext as _, Axis, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, ListAlignment, ListOffset, ListState, ParentElement as _, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Toggled, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::rc::Rc;
use unicase::UniCase;

use super::title;
use crate::book::Book;
use crate::dialog::{Dialog, edit};

/// The kernel sorts by up to three keys.
const KEYS: usize = 3;

/// The primary button that runs what the dialog asks.
fn go(
    this: Entity<Book>,
    (id, label): (&'static str, SharedString),
    off: bool,
    run: fn(&mut Book, &mut gpui::Context<Book>),
) -> impl FnOnce(Close) -> Button + 'static {
    move |_| {
        Button::new(id, label)
            .variant(ButtonVariant::Primary)
            .disabled(off)
            .on_click(move |_, _, cx| this.update(cx, run))
    }
}

fn header_switch(this: &Entity<Book>, id: &'static str, on: bool, cx: &App) -> Switch {
    let this = this.clone();
    Switch::new(id, on)
        .label(Book::text(cx, "table.data.header", &[]))
        .on_change(move |on, _, cx| {
            edit(&this, cx, |dialog, _, _| match dialog {
                Dialog::Sort { header, .. } | Dialog::Dedupe { header, .. } => *header = on,
                _ => {}
            })
        })
}

pub fn sort_dialog(
    this: Entity<Book>,
    (picked, keys, header): (&Selection, &[SortKey], bool),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let (first, _, last, _) = picked.area.expect("a data area");
    let columns: Vec<_> = (first..=last)
        .map(|column| (column.to_string(), title(picked, column, header)))
        .collect();
    let keyed = this.clone();
    let builder = SortBuilder::new("table-sort-keys", columns)
        .keys(keys.to_vec())
        .on_change(move |keys, _, cx| {
            let mut keys = keys.to_vec();
            let over = keys.len() > KEYS;
            keys.truncate(KEYS);
            edit(&keyed, cx, |dialog, book, cx| {
                if let Dialog::Sort { keys: held, .. } = dialog {
                    *held = keys;
                }
                if over {
                    let text = Book::text(cx, "table.data.three", &[]);
                    book.toast(text, Severity::Info, cx);
                }
            })
        });
    let label = Book::text(cx, "table.data.sort_go", &[]);
    Card::new(
        "table-sort",
        Book::text(cx, "table.data.sort_title", &[]),
        dismiss,
    )
    .child(
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(header_switch(&this, "table-sort-header", header, cx))
            .child(builder),
    )
    .action(ely_office::cancel(cx))
    .action(go(
        this,
        ("table-sort-go", label),
        keys.is_empty(),
        Book::data_asked,
    ))
}

pub fn filter_dialog(
    this: Entity<Book>,
    (picked, rules, any): (&Selection, &[FilterRule], bool),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let (first, _, last, _) = picked.area.expect("a data area");
    let columns: Vec<_> = (first..=last)
        .map(|column| (column.to_string(), title(picked, column, true)))
        .collect();
    let ruled = this.clone();
    let builder = FilterBuilder::new("table-filter-rules", columns)
        .rules(rules.to_vec(), any)
        .on_change(move |rules, any, _, cx| {
            let rules = rules.to_vec();
            edit(&ruled, cx, |dialog, _, _| {
                if let Dialog::Filter {
                    rules: held,
                    any: joined,
                    ..
                } = dialog
                {
                    *held = rules;
                    *joined = any;
                }
            })
        });
    let label = Book::text(cx, "table.data.filter_go", &[]);
    Card::new(
        "table-filter",
        Book::text(cx, "table.data.filter_title", &[]),
        dismiss,
    )
    .child(builder)
    .action(ely_office::cancel(cx))
    .action(go(
        this,
        ("table-filter-go", label),
        rules.is_empty(),
        Book::data_asked,
    ))
}

pub fn dedupe_dialog(
    this: Entity<Book>,
    (picked, header): (&Selection, bool),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let detail = Book::text(cx, "table.data.dedupe_detail", &[("range", &picked.range)]);
    let label = Book::text(cx, "table.data.dedupe_go", &[]);
    let removing = this.clone();
    Card::new(
        "table-dedupe",
        Book::text(cx, "table.data.dedupe_title", &[]),
        dismiss,
    )
    .detail(detail)
    .child(header_switch(&this, "table-dedupe-header", header, cx))
    .action(ely_office::cancel(cx))
    .action(move |_| {
        Button::new("table-dedupe-go", label)
            .variant(ButtonVariant::Danger)
            .on_click(move |_, _, cx| removing.update(cx, |book, cx| book.data_asked(cx)))
    })
}

/// Separators as kernel character codes.
const SEPARATORS: [(&str, &str); 4] = [
    ("9", "table.columns.tab"),
    ("44", "table.columns.comma"),
    ("59", "table.columns.semicolon"),
    ("32", "table.columns.space"),
];

pub fn columns_dialog(
    this: Entity<Book>,
    (separators, other): (&[SharedString], &Entity<TextInput>),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let choices = SEPARATORS
        .iter()
        .map(|(code, key)| Choice::new(*code, Book::text(cx, key, &[])));
    let picked = this.clone();
    let group = CheckboxGroup::new("table-columns-separators", choices)
        .selected(separators.to_vec())
        .on_change(move |values, _, cx| {
            let values = values.to_vec();
            edit(&picked, cx, |dialog, _, _| {
                if let Dialog::Columns { separators, .. } = dialog {
                    *separators = values;
                }
            })
        });
    let other_row = div()
        .flex()
        .items_center()
        .gap_2()
        .child(Book::text(cx, "table.columns.other", &[]))
        .child(div().w_16().child(Input::new(other).size(ControlSize::Sm)));
    let none = separators.is_empty() && other.read(cx).text().is_empty();
    let label = Book::text(cx, "table.columns.go", &[]);
    Card::new(
        "table-columns",
        Book::text(cx, "table.columns.title", &[]),
        dismiss,
    )
    .child(
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(group)
            .child(other_row),
    )
    .action(ely_office::cancel(cx))
    .action(go(
        this,
        ("table-columns-go", label),
        none,
        Book::columns_asked,
    ))
}

/// The column menu's search: each change lists the entries anew.
pub(crate) fn search_field(window: &mut Window, cx: &mut gpui::Context<Book>) -> Entity<TextInput> {
    let named = Book::text(cx, "table.filter.search", &[]);
    let search = cx.new(|cx| {
        TextInput::new(window, cx)
            .label(named.clone())
            .placeholder(named)
    });
    cx.subscribe(&search, |book, _, event: &InputEvent, cx| {
        if *event == InputEvent::Changed {
            book.list_entries(cx);
        }
    })
    .detach();
    search
}

/// What an entry shows as.
fn label<'a>(entry: &'a Entry, empty: &'a str) -> &'a str {
    match entry.text.is_empty() {
        true => empty,
        false => &entry.text,
    }
}

/// Indexes of the entries whose label holds `search`, folding case.
fn shown(entries: &[Entry], search: &str, empty: &str) -> Vec<usize> {
    let search = UniCase::new(search.trim()).to_folded_case();
    (0..entries.len())
        .filter(|ix| {
            let label = UniCase::new(label(&entries[*ix], empty));
            search.is_empty() || label.to_folded_case().contains(&search)
        })
        .collect()
}

/// The shown entries narrowed by count, then ordered (#178).
fn listed(entries: &[Entry], mut seen: Vec<usize>, show: &str, order: &str) -> Vec<usize> {
    seen.retain(|ix| match show {
        "repeated" => entries[*ix].count > 1,
        "unique" => entries[*ix].count == 1,
        _ => true,
    });
    match order {
        "most" => seen.sort_by_key(|ix| std::cmp::Reverse(entries[*ix].count)),
        "fewest" => seen.sort_by_key(|ix| entries[*ix].count),
        _ => {}
    }
    seen
}

/// The column menu's list: one Tab stop, however many entries.
pub struct Rows {
    /// Indexes of the entries shown; each listing is its own.
    shown: Rc<[usize]>,
    /// The row the keyboard is on.
    at: usize,
    list: ListState,
    focus: FocusHandle,
}

impl Rows {
    pub fn new(cx: &App) -> Self {
        Self {
            // A default one may be shared by two menus.
            shown: Rc::from(Vec::new()),
            at: 0,
            list: ListState::new(0, ListAlignment::Top, px(96.)),
            focus: cx.focus_handle().tab_stop(true),
        }
    }

    /// Lists `shown`; a new list starts at its top.
    fn set(&mut self, shown: Vec<usize>) {
        if *self.shown != *shown {
            self.list.reset(shown.len());
            (self.shown, self.at) = (shown.into(), 0);
        }
    }

    /// The entries kept when Filter is pressed: shown and ticked.
    pub fn ticked<'a>(&self, entries: &'a [Entry]) -> Vec<&'a str> {
        (self.shown.iter().map(|ix| &entries[*ix]))
            .filter(|entry| entry.selected)
            .map(|entry| entry.text.as_str())
            .collect()
    }

    /// The row `key` leads to.
    fn step(&self, key: &str) -> usize {
        let last = self.shown.len() - 1;
        match key {
            "up" => self.at.saturating_sub(1),
            "down" => (self.at + 1).min(last),
            "home" => 0,
            "end" => last,
            _ => self.at,
        }
    }

    /// Moves the keyboard to row `to` and shows it.
    fn go(&mut self, to: usize) {
        self.at = to;
        match self.list.bounds_for_item(to) {
            Some(_) => self.list.scroll_to_reveal_item(to),
            // Never measured, so revealing would miss it.
            None => self.list.scroll_to(ListOffset {
                item_ix: to,
                offset_in_item: px(0.),
            }),
        }
    }
}

impl Book {
    /// Whether the column menu still shows the listing `drawn`.
    fn lists(&self, drawn: &Rc<[usize]>) -> bool {
        matches!(&self.dialog, Some(Dialog::Column { rows, .. }) if Rc::ptr_eq(&rows.shown, drawn))
    }

    /// Lists the entries the column menu's search and choices leave.
    pub(crate) fn list_entries(&mut self, cx: &mut gpui::Context<Self>) {
        let empty = Self::text(cx, "table.filter.empty", &[]);
        if let Some(Dialog::Column {
            entries,
            rows,
            search,
            show,
            order,
            ..
        }) = &mut self.dialog
        {
            let found = shown(entries, search.read(cx).text(), &empty);
            rows.set(listed(entries, found, show, order));
        }
        cx.notify();
    }
}

/// Changes the column menu while it still lists `drawn`.
fn change(
    this: &Entity<Book>,
    drawn: &Rc<[usize]>,
    cx: &mut App,
    change: impl FnOnce(&mut [Entry], &mut Rows),
) {
    this.update(cx, |book, cx| {
        if !book.lists(drawn) {
            return log::info!("table: a press came for a filter list that is gone");
        }
        if let Some(Dialog::Column { entries, rows, .. }) = &mut book.dialog {
            change(entries, rows);
        }
        cx.notify();
    });
}

/// The checkbox of row `at` of the listing `drawn`.
fn entry_row(
    this: &Entity<Book>,
    drawn: &Rc<[usize]>,
    at: usize,
    empty: &str,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let book = this.read(cx);
    let Some(Dialog::Column { entries, rows, .. }) = &book.dialog else {
        return div().into_any_element();
    };
    let (ix, this, drawn) = (drawn[at], this.clone(), drawn.clone());
    let (entry, on) = (&entries[ix], entries[ix].selected);
    let current = rows.at == at && rows.focus.is_focused(window);
    let words = [
        ("value", label(entry, empty)),
        ("n", &entry.count.to_string()),
    ];
    let (words, named) = (
        Book::text(cx, "table.filter.count", &words),
        format!("check {}", entry.text),
    );
    let (theme, colors) = (cx.theme(), &cx.theme().colors);
    let mark = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(theme.check_size())
        .rounded(theme.radius(Radius::Sm))
        .border_1()
        .border_color(match (current, on) {
            (true, _) => colors.focus,
            (false, true) => colors.accent,
            (false, false) => colors.border_strong,
        })
        .bg(if on { colors.accent } else { colors.surface })
        .when(on, |mark| {
            mark.child(
                Icon::new(IconName::Check)
                    .size(IconSize::Xs)
                    .color(colors.on_accent),
            )
        });
    div()
        .id(("table-column-entry", ix))
        .debug_selector(move || named)
        .role(Role::CheckBox)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .aria_label(words.clone())
        .aria_position_in_set(at + 1)
        .aria_size_of_set(drawn.len())
        .when(current, |row| row.aria_active_descendant())
        .flex()
        .items_center()
        .gap_2()
        .pb_2()
        .text_size(theme.text_size(TextSize::Base))
        .text_color(colors.fg)
        .cursor_pointer()
        .on_click(move |_, _, cx| {
            change(&this, &drawn, cx, |entries, rows| {
                entries[ix].selected = !entries[ix].selected;
                rows.at = at;
            })
        })
        .child(mark)
        .child(div().flex_1().min_w_0().child(words))
        .into_any_element()
}

/// The menu's entries: arrows move, Space ticks (#303).
fn entry_list(
    this: &Entity<Book>,
    rows: &Rows,
    title: SharedString,
    cx: &App,
) -> impl IntoElement + use<> {
    let (keyed, pressed) = (this.clone(), rows.shown.clone());
    let (this, drawn) = (this.clone(), rows.shown.clone());
    let empty = Book::text(cx, "table.filter.empty", &[]);
    div()
        .id("table-column-entries")
        .role(Role::List)
        .aria_label(title)
        .track_focus(&rows.focus)
        .relative()
        .size_full()
        .on_key_down(move |event, _, cx| {
            let key = event.keystroke.key.as_str();
            if !matches!(key, "up" | "down" | "home" | "end" | "space") {
                return;
            }
            cx.stop_propagation();
            change(&keyed, &pressed, cx, |entries, rows| {
                rows.go(rows.step(key));
                if key == "space" {
                    let entry = &mut entries[rows.shown[rows.at]];
                    entry.selected = !entry.selected;
                }
            });
        })
        .child(
            // Only the rows in view are built.
            gpui::list(rows.list.clone(), move |at, window, cx| {
                entry_row(&this, &drawn, at, &empty, window, cx)
            })
            .size_full()
            .pr(cx.theme().scrollbar_track()),
        )
        .child(Scrollbar::new("table-column-bar", &rows.list, Axis::Vertical).auto())
}

pub fn column_dialog(
    this: Entity<Book>,
    (column, entries, rows, search): (u32, &[Entry], &Rows, &Entity<TextInput>),
    (show, order): (&'static str, &'static str),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let title = Book::text(
        cx,
        "table.filter.title",
        &[("column", &sheet::column_name(column))],
    );
    let drawn = &rows.shown;
    let mut ticks = rows.shown.iter().map(|ix| entries[*ix].selected);
    let (some_on, all_on) = (ticks.clone().any(|on| on), ticks.all(|on| on));
    let (every, listing) = (this.clone(), drawn.clone());
    let whole = Checkbox::new("table-column-all", some_on && all_on)
        .label(Book::text(cx, "table.filter.all", &[]))
        .on_change(move |_, _, cx| {
            change(&every, &listing, cx, |entries, rows| {
                let on = !rows.shown.iter().all(|ix| entries[*ix].selected);
                (rows.shown.iter()).for_each(|ix| entries[*ix].selected = on);
            })
        });
    let list = match rows.shown.is_empty() {
        true => div()
            .text_sm()
            .child(Book::text(cx, "table.filter.none", &[]))
            .into_any_element(),
        false => entry_list(&this, rows, title.clone(), cx).into_any_element(),
    };
    let sort = |id: &'static str, key: &str, rising: bool| {
        let (this, drawn) = (this.clone(), drawn.clone());
        Button::new(id, Book::text(cx, key, &[]))
            .size(ControlSize::Sm)
            .on_click(move |_, _, cx| {
                this.update(cx, |book, cx| {
                    if book.lists(&drawn) {
                        book.column_asked(Some(rising), cx)
                    }
                })
            })
    };
    let segment =
        |field: &'static str, id: &'static str, now: &'static str, values: [&'static str; 3]| {
            let (this, drawn) = (this.clone(), drawn.clone());
            let named = Book::text(cx, &format!("table.filter.{field}"), &[]);
            let control = values.into_iter().fold(
                SegmentedControl::new(id, now).size(ControlSize::Sm),
                |control, value| {
                    control.segment(
                        value,
                        Book::text(cx, &format!("table.filter.{field}.{value}"), &[]),
                        None,
                    )
                },
            );
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_sm()
                .child(named)
                .child(control.on_change(move |value, _, cx| {
                    let Some(value) = values.into_iter().find(|v| *v == value.as_ref()) else {
                        return log::error!("table: an unknown filter segment {value}");
                    };
                    this.update(cx, |book, cx| {
                        if !book.lists(&drawn) {
                            return;
                        }
                        if let Some(Dialog::Column { show, order, .. }) = &mut book.dialog {
                            *(if field == "show" { show } else { order }) = value;
                        }
                        book.list_entries(cx);
                    })
                }))
        };
    let narrow = segment(
        "show",
        "table-column-show",
        show,
        ["all", "repeated", "unique"],
    );
    let ordering = segment(
        "order",
        "table-column-order",
        order,
        ["value", "most", "fewest"],
    );
    let label = Book::text(cx, "table.filter.go", &[]);
    let (applying, drawn) = (this.clone(), drawn.clone());
    // Named by its menu: no press carries over.
    Card::new(("table-column", search.entity_id()), title, dismiss)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(sort("table-column-up", "table.filter.up", true))
                        .child(sort("table-column-down", "table.filter.down", false)),
                )
                .child(SearchInput::new("table-column-search", search).size(ControlSize::Sm))
                .child(narrow)
                .child(ordering)
                .child(
                    div()
                        .debug_selector(|| "table-column-all".into())
                        .child(whole),
                )
                .child(div().h_64().child(list)),
        )
        .action(ely_office::cancel(cx))
        .action(move |_| {
            div().debug_selector(|| "table-column-go".into()).child(
                Button::new("table-column-go", label)
                    .variant(ButtonVariant::Primary)
                    .disabled(!some_on)
                    .on_click(move |_, _, cx| {
                        applying.update(cx, |book, cx| {
                            if book.lists(&drawn) {
                                book.column_asked(None, cx)
                            }
                        })
                    }),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(texts: &[&str]) -> Vec<Entry> {
        texts
            .iter()
            .map(|text| Entry {
                text: (*text).into(),
                hidden: false,
                selected: true,
                count: 1,
            })
            .collect()
    }

    #[test]
    fn the_search_keeps_entries_holding_it_in_any_case() {
        let list = entries(&["Beijing", "北京", "", "Shanghai", "jing"]);
        let texts = |search| {
            shown(&list, search, "(Empty)")
                .into_iter()
                .map(|ix| list[ix].text.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(texts("JING"), ["Beijing", "jing"]);
        assert_eq!(texts(" 北 "), ["北京"]);
        assert_eq!(texts("empty"), [""], "the blank entry by its label");
        assert_eq!(texts(""), ["Beijing", "北京", "", "Shanghai", "jing"]);
        assert!(texts("x").is_empty());
        // A final sigma folds like any other.
        let greek = entries(&["ΟΣ"]);
        assert_eq!(shown(&greek, "Σ", "(Empty)").len(), 1);
        assert_eq!(shown(&greek, "ος", "(Empty)").len(), 1);
        // Folds that expand to several letters keep their order.
        let ligature = entries(&["o\u{FB03}ce"]);
        assert_eq!(shown(&ligature, "OFFICE", "(Empty)").len(), 1);
        assert!(
            shown(&ligature, "OIFFCE", "(Empty)").is_empty(),
            "a misspelling"
        );
        assert_eq!(
            shown(&entries(&["\u{390}"]), "\u{399}\u{308}\u{301}", "(Empty)").len(),
            1
        );
    }

    #[test]
    fn counts_narrow_and_order_the_list_only() {
        let list: Vec<Entry> = [
            ("Beijing", 39),
            ("Shanghai", 24),
            ("Shenzhen", 1),
            ("Wuhan", 1),
        ]
        .into_iter()
        .map(|(text, count)| Entry {
            text: text.into(),
            hidden: false,
            selected: true,
            count,
        })
        .collect();
        let texts = |show, order| {
            listed(&list, vec![0, 1, 2, 3], show, order)
                .into_iter()
                .map(|ix| list[ix].text.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            texts("all", "value"),
            ["Beijing", "Shanghai", "Shenzhen", "Wuhan"]
        );
        assert_eq!(texts("repeated", "value"), ["Beijing", "Shanghai"]);
        assert_eq!(texts("unique", "value"), ["Shenzhen", "Wuhan"]);
        assert_eq!(
            texts("all", "fewest"),
            ["Shenzhen", "Wuhan", "Shanghai", "Beijing"],
            "ties keep value order"
        );
        assert_eq!(
            texts("all", "most"),
            ["Beijing", "Shanghai", "Shenzhen", "Wuhan"]
        );
        assert_eq!(
            list[3].text, "Wuhan",
            "the entries themselves stay in place"
        );
    }
}
