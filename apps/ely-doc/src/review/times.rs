//! When each tracked change was made, newest first (#192).

use ely_gpui_component::i18n::I18n;
use ely_lok::review::Change;
use gpui::{App, SharedString};
use jiff::civil::{Date, DateTime, Time};
use jiff::tz::TimeZone;

use crate::docs::Docs;

/// What the kernel reports for a change saved without a time (DOCX `w:ins` lacking `w:date`).
const NO_TIME: &str = "1970-01-01";

/// The time as recorded, no zone applied; none when none was. A zero time drops its `T` part.
fn read(change: &Change) -> Option<Result<DateTime, jiff::Error>> {
    (!change.at.is_empty() && change.at != NO_TIME)
        .then(|| change.at.parse::<DateTime>().or_else(|_| change.at.parse::<Date>().map(|day| day.to_datetime(Time::midnight()))))
}

/// Newest first; changes without a time last, in the kernel's order.
pub(super) fn newest_first<'a>(changes: impl Iterator<Item = &'a Change>) -> Vec<&'a Change> {
    let mut changes: Vec<&Change> = changes.collect();
    changes.sort_by_key(|change| std::cmp::Reverse(read(change).and_then(Result::ok)));
    changes
}

/// The date as the interface language writes dates, then the time to the second.
pub(super) fn when(change: &Change, cx: &App) -> SharedString {
    // UTC only carries the recorded day across unchanged.
    match read(change).map(|at| at.and_then(|at| Ok((at, at.to_zoned(TimeZone::UTC)?.timestamp())))) {
        None => Docs::text(cx, "doc.review.time_unknown", &[]),
        Some(Ok((at, day))) => {
            let date = cx.global::<I18n>().locale().date(day, &TimeZone::UTC);
            format!("{date} {}", at.strftime("%H:%M:%S")).into()
        }
        Some(Err(error)) => {
            log::error!("doc: a tracked change's time does not parse: {error}");
            change.at.clone().into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(index: u64, at: &str) -> Change {
        let json = format!(r#"{{"redlines":[{{"index":{index},"author":"A","type":"Insert","comment":"","description":"d","text":"x","node":1,"from":0,"to":1,"paragraph":"x","dateTime":"{at}","textRange":"1, 2, 3, 4"}}]}}"#);
        ely_lok::review::changes(&json).expect("parses").remove(0)
    }

    #[test]
    fn the_newest_comes_first_and_the_timeless_last() {
        let list = [
            change(1, "2026-01-02T08:00:00"),
            change(2, ""),
            change(3, "2026-03-08T02:35:00"),
            change(4, "2026-03-08T03:10:00"),
            change(5, NO_TIME),
            change(6, "2026-01-02"),
            change(7, "2026-01-02T08:00:20"),
        ];
        let order: Vec<u64> = newest_first(list.iter()).iter().map(|change| change.index).collect();
        // No zone shifts 02:35 past 03:10, and seconds part the same minute.
        assert_eq!(order, [4, 3, 7, 1, 6, 2, 5]);
        assert!(read(&list[4]).is_none(), "no time recorded");
        assert!(read(&list[5]).is_some_and(|at| at.is_ok()), "a midnight change reads");
    }
}
