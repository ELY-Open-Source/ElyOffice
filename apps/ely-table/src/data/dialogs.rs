//! The data dialogs: sort, filter, duplicates, columns.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, SegmentedControl},
    forms::{Checkbox, CheckboxGroup, Choice, Input, InputEvent, SearchInput, Switch, TextInput},
    layout::Scrollbar,
    overlays::{Close, Dialog as Card},
    primitives::Severity,
    tables::{FilterBuilder, FilterRule, SortBuilder, SortKey},
    theme::ControlSize,
};
use ely_lok::sheet::{self, Entry, Selection};
use ely_office::prelude::*;
use gpui::{
    AnyElement, App, AppContext as _, Axis, Entity, InteractiveElement as _, IntoElement as _,
    ListAlignment, ListState, ParentElement as _, SharedString, Styled as _, Window, canvas, div,
    px,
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

/// The column menu's search: each change redraws the list.
pub(crate) fn search_field(window: &mut Window, cx: &mut gpui::Context<Book>) -> Entity<TextInput> {
    let named = Book::text(cx, "table.filter.search", &[]);
    let search = cx.new(|cx| {
        TextInput::new(window, cx)
            .label(named.clone())
            .placeholder(named)
    });
    cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
        if *event == InputEvent::Changed {
            cx.notify();
        }
    })
    .detach();
    search
}

/// A new menu's list, with rows to spare for Tab.
pub(crate) fn entry_list() -> ListState {
    ListState::new(0, ListAlignment::Top, px(96.))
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

/// The entries kept when Filter is pressed: shown and ticked.
pub(crate) fn applied<'a>(
    entries: &'a [Entry],
    search: &str,
    show: &str,
    empty: &str,
) -> Vec<&'a str> {
    listed(entries, shown(entries, search, empty), show, "value")
        .into_iter()
        .filter(|ix| entries[*ix].selected)
        .map(|ix| entries[ix].text.as_str())
        .collect()
}

/// Ticks the entries at `at`, or clears them.
fn tick(this: &Entity<Book>, at: &[usize], on: bool, cx: &mut App) {
    edit(this, cx, |dialog, _, _| {
        if let Dialog::Column { entries, .. } = dialog {
            // The press may land on a menu opened since.
            for ix in at {
                if let Some(entry) = entries.get_mut(*ix) {
                    entry.selected = on;
                }
            }
        }
    });
}

/// Entry `ix`'s checkbox; taking focus scrolls it into view.
fn entry_row(
    this: &Entity<Book>,
    ix: usize,
    empty: &str,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let Some(Dialog::Column { entries, .. }) = &this.read(cx).dialog else {
        return div().into_any_element();
    };
    let (entry, ticking) = (&entries[ix], this.clone());
    let words = [
        ("value", label(entry, empty)),
        ("n", &entry.count.to_string()),
    ];
    let (named, on) = (format!("check {}", entry.text), entry.selected);
    let check = Checkbox::new("check", on)
        .label(Book::text(cx, "table.filter.count", &words))
        .on_change(move |on, _, cx| tick(&ticking, &[ix], on, cx));
    let inside = window
        .use_keyed_state(("table-column-entry", ix), cx, |_, cx| {
            (cx.focus_handle(), false)
        })
        .clone();
    let focus = inside.read(cx).0.clone();
    let reveal = canvas(
        move |bounds, window, cx| {
            let (handle, held) = inside.read(cx);
            let (held, focused) = (*held, handle.contains_focused(window, cx));
            if focused != held {
                inside.update(cx, |inside, _| inside.1 = focused);
            }
            if focused && !held {
                window.request_autoscroll(bounds);
            }
        },
        |_, _, _, _| {},
    );
    div()
        .id(("table-column-entry", ix))
        .debug_selector(move || named)
        .track_focus(&focus)
        .relative()
        .pb_2()
        .child(check)
        .child(reveal.absolute().size_full())
        .into_any_element()
}

pub fn column_dialog(
    this: Entity<Book>,
    (column, entries, list, search): (u32, &[Entry], &ListState, &Entity<TextInput>),
    (show, order): (&'static str, &'static str),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let empty = Book::text(cx, "table.filter.empty", &[]);
    let seen: Rc<[usize]> = listed(
        entries,
        shown(entries, search.read(cx).text(), &empty),
        show,
        order,
    )
    .into();
    if list.item_count() != seen.len() {
        list.reset(seen.len());
    }
    let (some_on, all_on) = (
        seen.iter().any(|ix| entries[*ix].selected),
        seen.iter().all(|ix| entries[*ix].selected),
    );
    let (every, visible) = (this.clone(), seen.clone());
    let whole = Checkbox::new("table-column-all", some_on && all_on)
        .label(Book::text(cx, "table.filter.all", &[]))
        .on_change(move |on, _, cx| tick(&every, &visible, on, cx));
    let rows = match seen.is_empty() {
        true => div()
            .text_sm()
            .child(Book::text(cx, "table.filter.none", &[])),
        false => {
            let this = this.clone();
            // Only the rows in view are built (#303).
            let rows = gpui::list(list.clone(), move |at, window, cx| {
                entry_row(&this, seen[at], &empty, window, cx)
            });
            div()
                .relative()
                .size_full()
                .child(rows.size_full())
                .child(Scrollbar::new("table-column-bar", list, Axis::Vertical))
        }
    };
    let sort = |id: &'static str, key: &str, rising: bool| {
        let this = this.clone();
        Button::new(id, Book::text(cx, key, &[]))
            .size(ControlSize::Sm)
            .on_click(move |_, _, cx| {
                this.update(cx, |book, cx| book.column_asked(Some(rising), cx))
            })
    };
    let segment =
        |field: &'static str, id: &'static str, now: &'static str, values: [&'static str; 3]| {
            let this = this.clone();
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
                    edit(&this, cx, move |dialog, _, _| {
                        if let Dialog::Column { show, order, .. } = dialog {
                            *(if field == "show" { show } else { order }) = value;
                        }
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
    let title = Book::text(
        cx,
        "table.filter.title",
        &[("column", &sheet::column_name(column))],
    );
    let label = Book::text(cx, "table.filter.go", &[]);
    let applying = this.clone();
    Card::new("table-column", title, dismiss)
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
                .child(div().h_64().child(rows)),
        )
        .action(ely_office::cancel(cx))
        .action(move |_| {
            div().debug_selector(|| "table-column-go".into()).child(
                Button::new("table-column-go", label)
                    .variant(ButtonVariant::Primary)
                    .disabled(!some_on)
                    .on_click(move |_, _, cx| {
                        applying.update(cx, |book, cx| book.column_asked(None, cx))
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

    #[test]
    fn applied_keeps_only_shown_and_ticked_entries() {
        let mut list = entries(&["990697", "992647", "992709"]);
        assert_eq!(
            applied(&list, "992647", "all", "(Empty)"),
            ["992647"],
            "searching narrows what Filter applies"
        );
        list[1].selected = false;
        assert!(
            applied(&list, "992647", "all", "(Empty)").is_empty(),
            "unticking the only shown match leaves nothing to apply"
        );
        assert_eq!(
            applied(&list, "", "all", "(Empty)"),
            ["990697", "992709"],
            "clearing search applies all ticked entries"
        );
    }
}
