//! Windows: printing from the preview, and the printers it offers.

use std::{
    future::Future,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
};

use anyhow::{Context as _, bail};
use futures::channel::oneshot;

use super::{
    Job, Ready, TO_FILE, ask, open, owner,
    printer::{default_printer, kept, listed, one_sided, settings, speaks},
    sizes, wide, winrt,
};
use crate::{print::pages::Subset, settings::Sides};

/// An installed printer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Printer {
    pub name: String,
    pub default: bool,
}

/// What a printer's driver does by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Abilities {
    pub two_sided: bool,
    /// Prints both sides of that paper unless told.
    pub both: bool,
    /// One when it cannot keep each copy together.
    pub copies: u32,
}

/// A print as the preview has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub printer: String,
    pub copies: u32,
    pub sides: Sides,
    /// Counted from zero.
    pub pages: Vec<u32>,
}

/// Ties a job to the preview it left.
pub struct Tie {
    /// Told once the printer took the job.
    pub begun: oneshot::Sender<()>,
    pub fate: Arc<Fate>,
}

/// Whether the print began or was left; the first stands.
#[derive(Debug, Default)]
pub struct Fate(AtomicU8);

const BEGAN: u8 = 1;
const LEFT: u8 = 2;

impl Fate {
    /// False when the print was left before.
    pub fn begin(&self) -> bool {
        self.settle(BEGAN)
    }

    /// False when the print began before.
    pub fn leave(&self) -> bool {
        self.settle(LEFT)
    }

    pub fn left(&self) -> bool {
        self.0.load(Ordering::Acquire) == LEFT
    }

    fn settle(&self, to: u8) -> bool {
        match self
            .0
            .compare_exchange(0, to, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(_) => true,
            Err(now) => now == to,
        }
    }
}

/// The installed printers, read without asking any of them.
pub async fn printers() -> anyhow::Result<Vec<Printer>> {
    super::super::off(|| {
        let default = default_printer().ok();
        let printers: Vec<Printer> = listed()?
            .into_iter()
            .map(|name| Printer {
                default: default.as_ref() == Some(&name),
                name: String::from_utf16_lossy(&name[..name.len() - 1]),
            })
            .collect();
        log::info!("print: {} printers", printers.len());
        Ok(printers)
    })
    .await
}

/// What `printer` does on `paper`; one away may take long.
pub async fn abilities(printer: &str, paper: (f64, f64)) -> anyhow::Result<Abilities> {
    let printer = wide(printer);
    super::super::off(move || speaks(&printer, paper)).await
}

/// Prints `order`; false when its save prompt cancels.
pub async fn print_with(pdf: &Path, order: Order, tie: Tie) -> anyhow::Result<bool> {
    let pdf = std::path::absolute(pdf)?;
    let printed = super::super::off(move || {
        winrt(|| {
            let document = open(&pdf)?;
            let sizes = sizes(&document)?;
            job(&sizes, order)?.print(&document, tie)
        })
    })
    .await?;
    log::info!("print: the job ended, printed {printed}");
    Ok(printed)
}

/// The system dialog over the front window, then `subset` prints.
pub fn print_dialog(
    pdf: &Path,
    order: Order,
    subset: Subset,
    tie: Tie,
) -> impl Future<Output = anyhow::Result<bool>> + use<> {
    // Another window may be in front later.
    let owner = owner();
    dialog(pdf.to_path_buf(), owner, order, subset, tie)
}

async fn dialog(
    pdf: PathBuf,
    owner: anyhow::Result<super::HWND>,
    order: Order,
    subset: Subset,
    tie: Tie,
) -> anyhow::Result<bool> {
    let owner = owner?;
    let pdf = std::path::absolute(pdf)?;
    let read = pdf.clone();
    // A printer may be slow: only the dialog runs here.
    let ready =
        super::super::off(move || winrt(|| ready(&sizes(&open(&read)?)?, &order, subset))).await?;
    if tie.fate.left() {
        log::info!("print: the preview closed before the dialog");
        return Ok(false);
    }
    let Some(mut job) = ask(owner, ready)? else {
        log::info!("print: the dialog was cancelled");
        return Ok(false);
    };
    job.pages.retain(|&n| subset.holds(n));
    if job.pages.is_empty() {
        bail!("the dialog chose no such page");
    }
    let printed = super::super::off(move || {
        if subset != Subset::All {
            // The dialog may have set both sides again.
            one_sided(&job.printer, &mut job.settings)?;
        }
        winrt(|| job.print(&open(&pdf)?, tie))
    })
    .await?;
    log::info!("print: the job ended, printed {printed}");
    Ok(printed)
}

/// What the dialog starts on: `order`, on its pages' paper.
fn ready(sizes: &[(f64, f64)], order: &Order, subset: Subset) -> anyhow::Result<Ready> {
    let pages = order.pages.iter().copied().filter(|&n| subset.holds(n));
    let paper = paper(sizes, pages)?;
    let printer = wide(&order.printer);
    let mut settings = settings(&printer, paper, order.sides, order.copies)?;
    // The dialog's first page would not show another choice.
    kept(&mut settings, order.sides, order.copies)?;
    Ok(Ready {
        printer,
        settings,
        pages: order.pages.clone(),
        count: sizes.len() as u32,
    })
}

/// The paper that holds `pages`.
fn paper(sizes: &[(f64, f64)], pages: impl Iterator<Item = u32>) -> anyhow::Result<(f64, f64)> {
    let chosen = pages
        .map(|n| sizes.get(n as usize).copied())
        .collect::<Option<Vec<_>>>()
        .context("the document has fewer pages")?;
    let paper = crate::print::paper_for(&chosen).context("no page was chosen")?;
    log::info!("print: paper {}x{} points", paper.0, paper.1);
    Ok(paper)
}

/// `order` made ready, on the paper its pages need.
fn job(sizes: &[(f64, f64)], order: Order) -> anyhow::Result<Job> {
    // Tests read the real job: written by the file printer.
    let (printer, output) = match crate::env::value("ELY_PRINT_TO") {
        Some(to) => (wide(TO_FILE), Some(wide(&to))),
        None => (wide(&order.printer), None),
    };
    let paper = paper(sizes, order.pages.iter().copied())?;
    let able = speaks(&printer, paper)?;
    if matches!(order.sides, Sides::Long | Sides::Short) && !able.two_sided {
        bail!("the printer does not print on both sides");
    }
    if order.copies > able.copies {
        bail!("the printer makes {} copies at most", able.copies);
    }
    let mut settings = settings(&printer, paper, order.sides, order.copies)?;
    kept(&mut settings, order.sides, order.copies)?;
    Ok(Job {
        printer,
        settings,
        pages: order.pages,
        output,
    })
}

#[cfg(test)]
mod tests {
    use super::{Fate, paper};

    #[test]
    fn a_print_begins_or_is_left_never_both() {
        let fate = Fate::default();
        assert!(!fate.left());
        assert!(fate.begin() && !fate.leave() && !fate.left());
        let fate = Fate::default();
        assert!(fate.leave() && !fate.begin() && fate.left());
        assert!(fate.leave(), "closing twice is one leaving");
    }

    #[test]
    fn the_dialog_starts_on_the_paper_its_pages_need() {
        let (a4, a3) = ((595.0, 842.0), (842.0, 1191.0));
        let sizes = [a4, a4, a4, a3, a4];
        assert_eq!(paper(&sizes, 0..3).expect("A4"), a4);
        assert_eq!(paper(&sizes, 2..5).expect("A3"), a3);
        assert!(paper(&sizes, 0..0).is_err() && paper(&sizes, 4..6).is_err());
    }
}
