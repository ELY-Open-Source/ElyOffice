//! Printing a written PDF (§19.3).

use gpui::Context;

use crate::Tabs;

/// Prints `pdf`; Windows shows its pages first.
pub fn print_later<H: Tabs>(pdf: std::path::PathBuf, cx: &mut Context<H>) {
    #[cfg(windows)]
    crate::preview::show(pdf, cx);
    #[cfg(not(windows))]
    print_now(pdf, cx);
}

/// Opens the print panel after GPUI releases the app.
pub(crate) fn print_now<H: Tabs>(pdf: std::path::PathBuf, cx: &mut Context<H>) {
    let sides = ely_ui::settings::current(cx).two_sided;
    // The panel's modal loop calls back into GPUI.
    cx.spawn(async move |this, cx| {
        let printed = ely_platform::print::print_pdf(&pdf, sides).await;
        // The copy may hold what a password guarded.
        if let Err(error) = std::fs::remove_file(&pdf) {
            log::error!("office: the print copy {} stays: {error}", pdf.display());
        }
        match printed {
            Ok(printed) => log::info!("office: print done, printed {printed}"),
            Err(error) => {
                if this
                    .update(cx, |host, cx| host.print_failed(&error.to_string(), cx))
                    .is_err()
                {
                    log::error!("office: printing failed after its window closed: {error}");
                }
            }
        }
    })
    .detach();
}
