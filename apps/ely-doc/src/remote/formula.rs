//! `formula insert|list|set FILE ...` (#271).

use ely_lok::review;
use ely_office::{prelude::*, remote};
use ely_ui::Ask;
use gpui::Context;

use super::{body, format, joined, text::FIND_PARAGRAPH};
use crate::docs::Docs;

const EMPTY: &str = "FORMULA must not be empty";
const NUMBER: &str = "invalid formula number \"{n}\" (use a positive integer starting at 1)";
const GONE: &str = "formula {n} does not exist (document has {count})";
const UNREAD: &str = "formula {n}: cannot read formula; nothing was changed";
const REFUSED: &str = "cannot insert formula; nothing was inserted";
const UNSET: &str = "formula {n}: cannot set formula; nothing was changed";

/// Sent: verb, file, then what the verb takes.
pub(super) fn request(words: &[&str]) -> Result<Vec<String>, String> {
    let written = |formula: &str| match formula.trim() {
        "" => Err(EMPTY.to_owned()),
        _ => Ok(formula.to_owned()),
    };
    Ok(match *words {
        ["list", path] => vec!["formula.list".into(), remote::absolute(path)?],
        ["list", path, "--json"] => vec![
            "formula.list".into(),
            remote::absolute(path)?,
            "--json".into(),
        ],
        ["insert", path, formula] => vec![
            "formula.insert".into(),
            remote::absolute(path)?,
            written(formula)?,
            String::new(),
        ],
        ["insert", path, formula, "--after", find] => {
            if find.is_empty() || find.contains(['\n', '\r']) {
                return Err(FIND_PARAGRAPH.into());
            }
            vec![
                "formula.insert".into(),
                remote::absolute(path)?,
                written(formula)?,
                find.into(),
            ]
        }
        ["set", path, n, formula] => {
            let number: u32 = (n.parse().ok())
                .filter(|n| *n > 0)
                .ok_or_else(|| NUMBER.replace("{n}", n))?;
            vec![
                "formula.set".into(),
                remote::absolute(path)?,
                number.to_string(),
                written(formula)?,
            ]
        }
        _ => return Err("unknown command".into()),
    })
}

/// What `list` answers: numbered lines, or JSON.
fn told(formulas: &[Option<String>], json: bool) -> String {
    let numbered = (1..).zip(formulas);
    if json {
        let listed: Vec<_> = numbered
            .map(|(n, formula)| serde_json::json!({ "n": n, "formula": formula }))
            .collect();
        return serde_json::Value::from(listed).to_string();
    }
    let line = |(n, formula): (usize, &Option<String>)| {
        let text = formula.as_deref().unwrap_or_default();
        format!("{n}\t{}", text.lines().collect::<Vec<_>>().join(" "))
    };
    numbered.map(line).collect::<Vec<_>>().join("\n")
}

/// Why formula `n` cannot be set; None when it can.
fn unset(formulas: &[Option<String>], n: &str) -> Option<String> {
    let at = n.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
    match at.and_then(|at| formulas.get(at)) {
        None => Some(
            GONE.replace("{n}", n)
                .replace("{count}", &formulas.len().to_string()),
        ),
        Some(None) => Some(UNREAD.replace("{n}", n)),
        Some(Some(_)) => None,
    }
}

/// Only the kernel's own refusal is told as `refused`.
pub(super) fn answered(
    done: std::io::Result<()>,
    refused: &str,
) -> std::io::Result<Result<(), String>> {
    match done {
        Err(error) if ely_lok::is_refused(&error) => Ok(Err(refused.into())),
        done => done.map(Ok),
    }
}

impl Docs {
    /// Answers the `formula` verbs.
    pub(super) fn answer_formula(
        &mut self,
        id: u64,
        words: &[String],
        ask: Ask,
        cx: &mut Context<Self>,
    ) {
        match words {
            [verb, _, rest @ ..] if verb == "formula.list" && rest.len() <= 1 => {
                if self.tab(id).is_none() {
                    return ask.answer(Err(format!("tab {id} closed")));
                }
                let json = !rest.is_empty();
                self.read_in(
                    id,
                    move |worker, doc| {
                        let listed = review::formulas(&worker.values(doc, review::FORMULAS)?)?;
                        Ok(told(&listed, json))
                    },
                    move |_, read, _, _| {
                        ask.answer(read.map_err(|error: std::io::Error| error.to_string()))
                    },
                    cx,
                );
            }
            [verb, file, formula, after] if verb == "formula.insert" => {
                let nothing = format::NOTHING
                    .replace("{file}", file)
                    .replace("{find}", after);
                let (formula, after) = (formula.clone(), after.clone());
                self.write_in(
                    id,
                    move |worker, doc| {
                        // FIND checked first: a refusal means the formula.
                        if !after.is_empty() && !joined(&body(worker, doc)?).contains(&after) {
                            return Ok(Err(nothing));
                        }
                        let done = worker.run(doc, "text.formula", &[&formula, &after, ""]);
                        answered(done, REFUSED)
                    },
                    ely_office::wrote_checked,
                    move |_, done, _, _| {
                        ask.answer(
                            done.map_err(|error| error.to_string())
                                .and_then(|done| done.map(|()| String::new())),
                        )
                    },
                    cx,
                );
            }
            [verb, _, n, formula] if verb == "formula.set" => {
                let (n, formula) = (n.clone(), formula.clone());
                self.write_in(
                    id,
                    move |worker, doc| {
                        let listed = review::formulas(&worker.values(doc, review::FORMULAS)?)?;
                        if let Some(why) = unset(&listed, &n) {
                            return Ok(Err(why));
                        }
                        let done = worker.run(doc, "text.formula", &[&formula, "", &n]);
                        answered(done, &UNSET.replace("{n}", &n))
                    },
                    ely_office::wrote_checked,
                    move |_, done, _, _| {
                        ask.answer(
                            done.map_err(|error| error.to_string())
                                .and_then(|done| done.map(|()| String::new())),
                        )
                    },
                    cx,
                );
            }
            _ => ask.answer(Err("unknown command".into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_formula_goes_with_its_place_or_number() {
        let sent = request(&["insert", "a.docx", "a over b"]).expect("at the end");
        assert_eq!(
            (&*sent[0], &sent[2..]),
            ("formula.insert", &["a over b".into(), String::new()][..])
        );
        let sent = request(&["insert", "a.docx", "x", "--after", "第一章"]).expect("after a match");
        assert_eq!(sent[3], "第一章");
        let sent = request(&["set", "a.docx", "02", "x\ny"]).expect("by number");
        assert_eq!(
            (&*sent[0], &*sent[2], &*sent[3]),
            ("formula.set", "2", "x\ny")
        );
        let sent = request(&["list", "a.docx", "--json"]).expect("a list");
        assert_eq!((&*sent[0], sent.len()), ("formula.list", 3));
        assert!(std::path::Path::new(&sent[1]).is_absolute(), "{sent:?}");
    }

    #[test]
    fn an_empty_formula_a_bad_number_or_flags_are_refused() {
        assert_eq!(request(&["insert", "a.docx", " \n"]), Err(EMPTY.into()));
        assert_eq!(request(&["set", "a.docx", "1", ""]), Err(EMPTY.into()));
        for n in ["0", "-1", "x", "", "1.5"] {
            assert_eq!(
                request(&["set", "a.docx", n, "x"]),
                Err(NUMBER.replace("{n}", n)),
                "{n}"
            );
        }
        for find in ["", "a\nb"] {
            assert_eq!(
                request(&["insert", "a.docx", "x", "--after", find]),
                Err(FIND_PARAGRAPH.into())
            );
        }
        for words in [
            &["insert", "a.docx"][..],
            &["insert", "a.docx", "x", "--after"],
            &["insert", "a.docx", "x", "--header", "y"],
            &["list", "a.docx", "--xml"],
            &["set", "a.docx", "1"],
        ] {
            assert!(request(words).is_err(), "{words:?}");
        }
    }

    #[test]
    fn only_the_kernels_refusal_says_nothing_went_in() {
        let refused = answered(Err(std::io::Error::other("nothing: no change")), REFUSED);
        assert_eq!(refused.expect("an answer"), Err(REFUSED.into()));
        let still = std::io::Error::other("text.table: the undo history did not move");
        let still = answered(Err(still), REFUSED).expect("an answer");
        assert_eq!(still, Err(REFUSED.into()));
        // One the kernel left broken is no plain refusal.
        let broken = "text.formula: the undo history did not move; the kernel reported None";
        answered(Err(std::io::Error::other(broken)), REFUSED).expect_err("told as it is");
        let lost = std::io::Error::from(std::io::ErrorKind::UnexpectedEof);
        let lost = answered(Err(lost), REFUSED).expect_err("the worker is gone");
        assert_eq!(lost.kind(), std::io::ErrorKind::UnexpectedEof);
        assert_eq!(answered(Ok(()), REFUSED).expect("went in"), Ok(()));
    }

    #[test]
    fn a_list_numbers_each_formula_on_one_line() {
        let listed = [Some("a over b".into()), None, Some("x\n+ y".into())];
        assert_eq!(told(&listed, false), "1\ta over b\n2\t\n3\tx + y");
        let json: serde_json::Value = serde_json::from_str(&told(&listed, true)).expect("JSON");
        assert_eq!(
            json,
            serde_json::json!([
                { "n": 1, "formula": "a over b" },
                { "n": 2, "formula": null },
                { "n": 3, "formula": "x\n+ y" }
            ])
        );
        assert_eq!(
            (told(&[], false), told(&[], true)),
            (String::new(), "[]".into())
        );
        assert_eq!(unset(&listed, "1"), None);
        assert_eq!(unset(&listed, "2"), Some(UNREAD.replace("{n}", "2")));
        assert_eq!(
            unset(&listed, "4").as_deref(),
            Some("formula 4 does not exist (document has 3)")
        );
    }
}
