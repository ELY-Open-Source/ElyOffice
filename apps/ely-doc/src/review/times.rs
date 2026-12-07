//! When each tracked change was made, newest first (#192).

use ely_gpui_component::i18n::I18n;
use ely_lok::review::Change;
use gpui::{App, SharedString};
use jiff::civil::{Date, DateTime, Time};
use jiff::tz::TimeZone;

use crate::docs::Docs;

/// The recorded time; none when the kernel sends none.
fn read(change: &Change) -> Option<Result<DateTime, jiff::Error>> {
    (!change.at.is_empty()).then(|| {
        change.at.parse::<DateTime>().or_else(|_| {
            change
                .at
                .parse::<Date>()
                .map(|day| day.to_datetime(Time::midnight()))
        })
    })
}

/// Newest first; timeless changes last, in kernel order.
pub(super) fn newest_first<'a>(changes: impl Iterator<Item = &'a Change>) -> Vec<&'a Change> {
    let mut changes: Vec<&Change> = changes.collect();
    changes.sort_by_key(|change| std::cmp::Reverse(read(change).and_then(Result::ok)));
    changes
}

/// The interface language's date, then the time to the second.
pub(super) fn when(change: &Change, cx: &App) -> SharedString {
    // UTC only carries the recorded day across unchanged.
    match read(change).map(|at| at.and_then(|at| Ok((at, at.to_zoned(TimeZone::UTC)?.timestamp()))))
    {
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
        let json = format!(
            r#"{{"redlines":[{{"index":{index},"author":"A","type":"Insert","comment":"","description":"d","text":"x","node":1,"from":0,"to":1,"paragraph":"x","dateTime":"{at}","textRange":"1, 2, 3, 4"}}]}}"#
        );
        ely_lok::review::changes(&json).expect("parses").remove(0)
    }

    #[test]
    fn the_newest_comes_first_and_the_timeless_last() {
        let list = [
            change(1, "2026-01-02T08:00:00"),
            change(2, ""),
            change(3, "2026-03-08T02:35:00"),
            change(4, "2026-03-08T03:10:00"),
            change(5, "1970-01-01T00:00:00,000000001"),
            change(6, "2026-01-02"),
            change(7, "2026-01-02T08:00:20"),
        ];
        let order: Vec<u64> = newest_first(list.iter())
            .iter()
            .map(|change| change.index)
            .collect();
        // No zone shifts 02:35 past 03:10; seconds split a minute.
        assert_eq!(order, [4, 3, 7, 1, 6, 5, 2]);
        assert!(read(&list[1]).is_none(), "no time recorded");
        assert!(
            read(&list[4]).is_some_and(|at| at.is_ok()),
            "any written time reads"
        );
        assert!(
            read(&change(8, "1970-01-01")).is_some_and(|at| at.is_ok()),
            "a real 1970 midnight reads"
        );
        assert!(
            read(&change(9, "1970-01-01T08:00:00")).is_some_and(|at| at.is_ok()),
            "a real time that day reads"
        );
        assert!(
            read(&list[5]).is_some_and(|at| at.is_ok()),
            "a midnight change reads"
        );
    }
}
