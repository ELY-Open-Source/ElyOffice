//! Increase and Decrease Decimal, refused where Calc misapplies them.

use ely_gpui_component::primitives::Severity;
use ely_lok::sheet::{self, Decimals};
use ely_office::prelude::*;
use gpui::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, div,
};

use super::{Panel, symbol::symbol};
use crate::book::Book;

/// The revision and marked ranges a read saw.
pub(crate) type Shown = (ely_lok::Doc, String);

/// Kinds ChangeNumFmtDecimals steps (viewfunc.cxx).
const STEPPED: [&str; 7] = [
    "general",
    "number",
    "currency",
    "percent",
    "scientific",
    "time",
    "datetime",
];

/// Why a step `up` is refused, as a text key.
pub(super) fn refusal(kind: &str, decimals: Decimals, up: bool) -> Option<&'static str> {
    if decimals.mixed {
        return Some("table.format.why_mixed");
    }
    if !STEPPED.contains(&kind) {
        return Some("table.format.why_kind");
    }
    // General counts places from the value.
    match (kind == "general", up) {
        (true, _) => None,
        (false, true) if decimals.places >= 20 => Some("table.format.why_most"),
        (false, false) if decimals.places == 0 => Some("table.format.why_fewest"),
        _ => None,
    }
}

fn step(up: bool) -> (&'static str, &'static str, &'static str) {
    match up {
        true => ("number.inc_decimals", ".0→", "table.format.inc_decimals"),
        false => ("number.dec_decimals", ".0←", "table.format.dec_decimals"),
    }
}

fn named(cx: &App, key: &str, why: Option<&str>) -> SharedString {
    let action = Book::text(cx, key, &[]);
    match why {
        Some(why) => Book::text(
            cx,
            "office.props.disabled_named",
            &[("action", &action), ("why", &Book::text(cx, why, &[]))],
        ),
        None => action,
    }
}

impl Panel {
    /// A decimal step for `prefix`, grey with its reason.
    pub(super) fn decimal_cmd(
        &self,
        prefix: &'static str,
        up: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let (command, glyph, key) = step(up);
        let why = match (&self.number, self.decimals, &self.seen) {
            (Some((_, kind)), Some(decimals), Some(_)) => refusal(kind, decimals, up),
            _ => Some("table.format.why"),
        };
        let (book, seen) = (self.book.clone(), self.seen.clone());
        let press = move |_: &mut gpui::Window, cx: &mut App| {
            if let (Some(book), Some(seen)) = (book.upgrade(), seen.clone()) {
                book.update(cx, |book, cx| book.step_decimals(up, seen, cx));
            }
        };
        let id = SharedString::from(format!("{prefix}-{command}"));
        let button = symbol(id, (glyph, named(cx, key, why)), why.is_some(), press, cx);
        div()
            .debug_selector(move || format!("{prefix} {command}"))
            .child(button)
            .into_any_element()
    }
}

/// Why a step did not run.
enum Refused {
    /// The document or selection moved since `read`.
    Changed,
    Why(&'static str),
}

impl Book {
    /// Steps the decimals `read` showed, where the worker agrees.
    pub(crate) fn step_decimals(&mut self, up: bool, read: Shown, cx: &mut Context<Self>) {
        let Some(tab) = self.core.active() else {
            return self.run_active(step(up).0, &[], cx);
        };
        self.write_in(
            tab,
            move |worker, doc| {
                let json = worker.values(doc, sheet::NUMBER)?;
                if (worker.now(doc)?, sheet::marks(&json)?) != read {
                    return Ok(Some(Refused::Changed));
                }
                let (_, kind) = sheet::number_format(&json)?;
                if let Some(why) = refusal(&kind, sheet::decimals(&json)?, up) {
                    return Ok(Some(Refused::Why(why)));
                }
                worker.run(doc, step(up).0, &[])?;
                Ok(None)
            },
            |done: &std::io::Result<Option<Refused>>| {
                done.as_ref()
                    .map_or_else(|_| ely_office::wrote(done), Option::is_none)
            },
            move |book, done, _, cx| {
                let text = match done {
                    Ok(None) => return,
                    Ok(Some(Refused::Changed)) => {
                        log::info!("table: tab {tab} changed since its read; no decimal step");
                        Book::text(cx, "office.error.changed", &[])
                    }
                    Ok(Some(Refused::Why(why))) => {
                        log::info!("table: the kernel refused the decimal step");
                        named(cx, step(up).2, Some(why))
                    }
                    Err(error) => return book.engine_failed(&error.to_string(), cx),
                };
                book.toast(text, Severity::Warning, cx);
                book.panel.update(cx, |panel, cx| panel.refresh(cx));
            },
            cx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: Decimals = Decimals {
        mixed: false,
        places: 2,
    };

    #[test]
    fn steps_follow_calc_and_refuse_with_a_reason() {
        assert_eq!(
            refusal("currency", Decimals { mixed: true, ..ONE }, true),
            Some("table.format.why_mixed")
        );
        assert_eq!(refusal("date", ONE, true), Some("table.format.why_kind"));
        assert_eq!(refusal("text", ONE, false), Some("table.format.why_kind"));
        assert_eq!(
            refusal("number", Decimals { places: 20, ..ONE }, true),
            Some("table.format.why_most")
        );
        assert_eq!(
            refusal("number", Decimals { places: 20, ..ONE }, false),
            None
        );
        assert_eq!(
            refusal("percent", Decimals { places: 0, ..ONE }, false),
            Some("table.format.why_fewest")
        );
        assert_eq!(
            refusal("general", Decimals { places: 0, ..ONE }, false),
            None,
            "the value decides"
        );
        assert_eq!(
            refusal("datetime", ONE, true),
            None,
            "seconds take decimals"
        );
    }
}
