//! The Formula menu: calculation, names, tracing (TABLE-03..06).

use ely_gpui_component::{forms::TextInput, primitives::Severity};
use ely_lok::sheet;
use ely_office::prelude::*;
use gpui::{App, AppContext as _, Context, Div, InteractiveElement as _, Menu, MenuItem, actions};

use crate::book::Book;
use crate::dialog::Dialog;

mod dialogs;
mod steps;
mod wizard;
pub use dialogs::{define_dialog, names_dialog};
pub use steps::evaluate_dialog;
pub use wizard::wizard_dialog;

actions!(
    table,
    [
        AutoCalculate,
        Recalculate,
        RecalculateAll,
        DefineName,
        ManageNames,
        FunctionWizard,
        EvaluateFormula,
        TraceError,
        TracePrecedents,
        TraceDependents,
        RemoveArrows
    ]
);

pub fn menu(cx: &App) -> Menu {
    let label = |key: &str| Book::text(cx, key, &[]);
    Menu::new(label("menu.formula")).items([
        MenuItem::action(label("table.calc.auto"), AutoCalculate),
        MenuItem::action(label("table.calc.now"), Recalculate),
        MenuItem::action(label("table.calc.all"), RecalculateAll),
        MenuItem::separator(),
        MenuItem::action(label("table.names.define"), DefineName),
        MenuItem::action(label("table.names.manage"), ManageNames),
        MenuItem::separator(),
        MenuItem::action(label("table.formula.wizard"), FunctionWizard),
        MenuItem::action(label("table.formula.evaluate"), EvaluateFormula),
        MenuItem::separator(),
        MenuItem::action(label("table.trace.error"), TraceError),
        MenuItem::action(label("table.trace.precedents"), TracePrecedents),
        MenuItem::action(label("table.trace.dependents"), TraceDependents),
        MenuItem::action(label("table.trace.clear"), RemoveArrows),
    ])
}

/// Binds an action to a command without values.
macro_rules! run {
    ($root:expr, $cx:expr, $action:ty, $id:literal) => {
        $root.on_action($cx.listener(|book, _: &$action, _, cx| book.run_active($id, &[], cx)))
    };
}

pub fn bind(root: Div, cx: &mut Context<Book>) -> Div {
    let root = run!(root, cx, Recalculate, "calc.now");
    let root = run!(root, cx, RecalculateAll, "calc.all");
    let root = run!(root, cx, TraceError, "trace.error");
    let root = run!(root, cx, TracePrecedents, "trace.precedents");
    let root = run!(root, cx, TraceDependents, "trace.dependents");
    let root = run!(root, cx, RemoveArrows, "trace.clear");
    root.on_action(cx.listener(|book, _: &AutoCalculate, _, cx| book.toggle_calculation(cx)))
        .on_action(cx.listener(|book, _: &DefineName, _, cx| book.ask_define(cx)))
        .on_action(cx.listener(|book, _: &ManageNames, _, cx| book.ask_names(cx)))
        .on_action(cx.listener(|book, _: &FunctionWizard, _, cx| book.ask_wizard(cx)))
        .on_action(cx.listener(|book, _: &EvaluateFormula, _, cx| book.ask_evaluate(cx)))
}

impl Book {
    /// Whether the active workbook calculates by itself.
    pub fn automatic(&self, cx: &App) -> Option<bool> {
        let tab = self.active_tab()?;
        match tab.view.read(cx).state(".uno:AutomaticCalculation")? {
            "true" => Some(true),
            "false" => Some(false),
            other => {
                log::warn!("table: calculation state {other:?}");
                None
            }
        }
    }

    fn toggle_calculation(&mut self, cx: &mut Context<Self>) {
        let Some(automatic) = self.automatic(cx) else {
            let text = Book::text(cx, "command.blocked.no_document", &[]);
            return self.toast(text, Severity::Warning, cx);
        };
        let next = (!automatic).to_string();
        self.run_active("calc.auto", &[&next], cx);
    }

    /// Asks for a name, prefilled with the selection.
    pub(crate) fn ask_define(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            let text = Book::text(cx, "command.blocked.no_document", &[]);
            return self.toast(text, Severity::Warning, cx);
        };
        self.define_in(id, cx);
    }

    /// The define dialog for tab `id`, once its input lands.
    fn define_in(&mut self, id: u64, cx: &mut Context<Self>) {
        if !self.settled(id, cx) {
            return self.when_settled(id, move |book, _, cx| book.define_in(id, cx));
        }
        self.ask_in(
            id,
            |worker, doc| {
                Ok((
                    crate::cells::seen(worker, doc)?,
                    sheet::selected_range(&worker.values(doc, sheet::SELECTED)?)?,
                ))
            },
            move |book, read, window, cx| {
                let (seen, picked) = match read {
                    Ok(read) => read,
                    Err(error) => return book.engine_failed(&error.to_string(), cx),
                };
                let refers = match picked {
                    Some(picked) => picked.range,
                    None => {
                        // Several ranges: the person types it.
                        let text = Book::text(cx, "table.names.unresolved", &[]);
                        book.toast(text, Severity::Info, cx);
                        String::new()
                    }
                };
                let name = cx.new(|cx| TextInput::new(window, cx));
                let range = cx.new(|cx| TextInput::new(window, cx));
                range.update(cx, |range, cx| range.set_text(refers, cx));
                book.open_dialog(Dialog::Define {
                    tab: id,
                    read: seen,
                    name,
                    range,
                    scope: String::new(),
                });
                cx.notify();
            },
            cx,
        );
    }

    /// Defines the asked name once the kernel takes it (TABLE-06).
    pub(crate) fn define(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Define {
            tab,
            read: seen,
            name,
            range,
            scope,
        }) = &self.dialog
        else {
            return;
        };
        let (tab, seen, scope) = (*tab, seen.clone(), scope.clone());
        let name = name.read(cx).text().trim().to_string();
        let range = range.read(cx).text().trim().to_string();
        let (asked, opened) = (name.clone(), seen.clone());
        self.read_in(
            tab,
            move |worker, doc| {
                if crate::cells::seen(worker, doc)? != opened {
                    return Ok(None);
                }
                let names = sheet::names(&worker.values(doc, sheet::NAMES)?)?;
                let check =
                    sheet::name_check(&worker.values(doc, &sheet::name_check_query(&asked))?)?;
                Ok(Some((names, check)))
            },
            move |book, read, _, cx| {
                let Some((names, check)) = (match read {
                    Ok(read) => read,
                    Err(error) => return book.engine_failed(&error.to_string(), cx),
                }) else {
                    log::info!("table: tab {tab} changed since the define dialog opened");
                    book.dialog = None;
                    let text = Book::text(cx, "office.error.changed", &[]);
                    return book.toast(text, Severity::Warning, cx);
                };
                let lower = name.to_lowercase();
                let taken = names
                    .iter()
                    .any(|known| known.scope == scope && known.name.to_lowercase() == lower);
                let refused = match check {
                    _ if taken => Some("table.names.taken"),
                    "valid" => None,
                    "address" => Some("table.names.address"),
                    _ => Some("table.names.characters"),
                };
                if let Some(key) = refused {
                    let text = Book::text(cx, key, &[("name", &name)]);
                    return book.toast(text, Severity::Warning, cx);
                }
                book.dialog = None;
                book.run_read(
                    tab,
                    seen,
                    vec![("names.define", vec![name, range, scope])],
                    cx,
                );
            },
            cx,
        );
    }

    /// Lists the names to change, jump to or remove.
    fn ask_names(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            let text = Book::text(cx, "command.blocked.no_document", &[]);
            return self.toast(text, Severity::Warning, cx);
        };
        self.names_in(id, cx);
    }

    /// The names dialog for tab `id`, once its input lands.
    pub(crate) fn names_in(&mut self, id: u64, cx: &mut Context<Self>) {
        if !self.settled(id, cx) {
            return self.when_settled(id, move |book, _, cx| book.names_in(id, cx));
        }
        self.ask_in(
            id,
            |worker, doc| {
                Ok((
                    crate::cells::seen(worker, doc)?,
                    sheet::names(&worker.values(doc, sheet::NAMES)?)?,
                ))
            },
            move |book, read, window, cx| {
                let (seen, names) = match read {
                    Ok(names) => names,
                    Err(error) => return book.engine_failed(&error.to_string(), cx),
                };
                let Some(first) = names.first() else {
                    let text = Book::text(cx, "table.names.none", &[]);
                    return book.toast(text, Severity::Info, cx);
                };
                let range = cx.new(|cx| TextInput::new(window, cx));
                let formula = first.formula.clone();
                range.update(cx, |range, cx| range.set_text(formula, cx));
                book.open_dialog(Dialog::Names {
                    tab: id,
                    read: seen,
                    names,
                    chosen: 0,
                    range,
                });
                cx.notify();
            },
            cx,
        );
    }

    /// Picks name `index` in the open list.
    pub(crate) fn choose_name(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(Dialog::Names {
            names,
            chosen,
            range,
            ..
        }) = &mut self.dialog
        {
            *chosen = index;
            let formula = names[index].formula.clone();
            range.update(cx, |range, cx| range.set_text(formula, cx));
        }
        cx.notify();
    }

    /// Applies, jumps to or removes the chosen name.
    pub(crate) fn act_on_name(&mut self, act: NameAct, cx: &mut Context<Self>) {
        let Some(Dialog::Names {
            tab,
            read,
            names,
            chosen,
            range,
        }) = self.dialog.take()
        else {
            return;
        };
        let name = &names[chosen];
        match act {
            NameAct::Apply => {
                let range = range.read(cx).text().trim().to_string();
                let values = vec![name.name.clone(), range, name.scope.clone()];
                self.run_read(tab, read, vec![("names.define", values)], cx);
            }
            NameAct::Go => {
                // The jump shows its own workbook.
                self.core.set_active(Some(tab));
                self.run_in(Some(tab), "cell.goto", &[&name.range], cx);
            }
            NameAct::Remove => {
                self.run_read(
                    tab,
                    read,
                    vec![("names.remove", vec![name.name.clone(), name.scope.clone()])],
                    cx,
                );
            }
        }
        cx.notify();
    }

    /// Opens the function wizard on the kernel's list.
    pub(crate) fn ask_wizard(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            let text = Book::text(cx, "command.blocked.no_document", &[]);
            return self.toast(text, Severity::Warning, cx);
        };
        self.wizard_in(id, cx);
    }

    fn wizard_in(&mut self, id: u64, cx: &mut Context<Self>) {
        if !self.settled(id, cx) {
            return self.when_settled(id, move |book, _, cx| book.wizard_in(id, cx));
        }
        self.ask_in(
            id,
            |worker, doc| {
                Ok((
                    crate::cells::seen(worker, doc)?,
                    sheet::functions(&worker.values(doc, sheet::FUNCTIONS)?)?,
                ))
            },
            move |book, read, window, cx| {
                let (seen, functions) = match read {
                    Ok(read) => read,
                    Err(error) => return book.engine_failed(&error.to_string(), cx),
                };
                let search = cx.new(|cx| TextInput::new(window, cx));
                cx.observe(&search, |_, _, cx| cx.notify()).detach();
                book.open_dialog(Dialog::Wizard {
                    tab: id,
                    read: seen,
                    functions,
                    search,
                    chosen: String::new(),
                    detail: None,
                    args: Vec::new(),
                });
                cx.notify();
            },
            cx,
        );
    }

    /// Loads one function into the open wizard.
    pub(crate) fn choose_function(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(Dialog::Wizard {
            tab,
            chosen,
            detail,
            args,
            ..
        }) = &mut self.dialog
        else {
            return;
        };
        let tab = *tab;
        let name = name.to_string();
        *chosen = name.clone();
        *detail = None;
        args.clear();
        cx.notify();
        self.ask_in(
            tab,
            {
                let name = name.clone();
                move |worker, doc| {
                    sheet::detail(&worker.values(doc, &sheet::function_query(&name))?)
                }
            },
            move |book, read, window, cx| {
                let detail = match read {
                    Ok(detail) => detail,
                    Err(error) => return book.engine_failed(&error.to_string(), cx),
                };
                let args = detail
                    .parameters
                    .iter()
                    .map(|_| cx.new(|cx| TextInput::new(window, cx)))
                    .collect();
                // Another choice or wizard may have come since.
                if let Some(Dialog::Wizard {
                    tab: at,
                    chosen,
                    detail: slot @ None,
                    args: fields,
                    ..
                }) = &mut book.dialog
                    && *at == tab
                    && *chosen == name
                {
                    *slot = Some(detail);
                    *fields = args;
                }
                cx.notify();
            },
            cx,
        );
    }

    /// Writes the wizard's formula into the cursor cell.
    pub(crate) fn insert_function(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Wizard {
            tab,
            read,
            detail: Some(detail),
            args,
            ..
        }) = &self.dialog
        else {
            return;
        };
        let tab = *tab;
        let read = read.clone();
        let formula = wizard::built(detail, args, cx);
        self.dialog = None;
        self.run_read(tab, read, vec![("cell.enter", vec![formula])], cx);
    }

    /// Opens step evaluation of the cursor formula.
    pub(crate) fn ask_evaluate(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            let text = Book::text(cx, "command.blocked.no_document", &[]);
            return self.toast(text, Severity::Warning, cx);
        };
        self.evaluate_in(id, cx);
    }

    fn evaluate_in(&mut self, id: u64, cx: &mut Context<Self>) {
        if !self.settled(id, cx) {
            return self.when_settled(id, move |book, _, cx| book.evaluate_in(id, cx));
        }
        self.ask_in(
            id,
            |worker, doc| {
                let seen = crate::cells::seen(worker, doc)?;
                let marked: serde_json::Value =
                    serde_json::from_str(&worker.values(doc, sheet::MARKED)?)
                        .map_err(|error| std::io::Error::other(error.to_string()))?;
                let address = marked["cursor"]
                    .as_str()
                    .ok_or_else(|| std::io::Error::other("no cursor"))?
                    .to_string();
                let step =
                    sheet::step(&worker.values(doc, &sheet::evaluate_query(&address, "", false))?)?;
                Ok((seen, address, step))
            },
            move |book, read, _, cx| {
                let (seen, address, step) = match read {
                    Ok(read) => read,
                    Err(error) => return book.engine_failed(&error.to_string(), cx),
                };
                book.open_dialog(Dialog::Evaluate {
                    tab: id,
                    read: seen,
                    address,
                    step,
                });
                cx.notify();
            },
            cx,
        );
    }

    /// Evaluates the marked part and shows the rewritten formula.
    pub(crate) fn step_formula(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Evaluate {
            tab,
            read,
            address,
            step,
        }) = &self.dialog
        else {
            return;
        };
        let tab = *tab;
        let read = read.clone();
        let address = address.clone();
        let formula = step.formula.clone();
        let asked = (read.clone(), address.clone(), formula.clone());
        self.ask_in(
            tab,
            move |worker, doc| {
                if crate::cells::seen(worker, doc)? != read {
                    return Ok(None);
                }
                Ok(Some(sheet::step(&worker.values(
                    doc,
                    &sheet::evaluate_query(&address, &formula, true),
                )?)?))
            },
            move |book, read, _, cx| {
                // Another evaluation may have opened since.
                let due = matches!(
                    &book.dialog,
                    Some(Dialog::Evaluate { tab: at, read, address, step })
                        if *at == tab
                            && (read, address, &step.formula) == (&asked.0, &asked.1, &asked.2)
                );
                if !due {
                    return log::info!("table: a formula step came too late");
                }
                let step = match read {
                    Ok(Some(step)) => step,
                    Ok(None) => {
                        book.dialog = None;
                        let text = Book::text(cx, "office.error.changed", &[]);
                        return book.toast(text, Severity::Warning, cx);
                    }
                    Err(error) => return book.engine_failed(&error.to_string(), cx),
                };
                if let Some(Dialog::Evaluate { step: slot, .. }) = &mut book.dialog {
                    *slot = step;
                }
                cx.notify();
            },
            cx,
        );
    }
}

/// What the names list does with the chosen name.
#[derive(Clone, Copy)]
pub enum NameAct {
    Apply,
    Go,
    Remove,
}
