//! A page color on a master or a slide (0186).

use super::analysis::steps;
use super::show::open_deck;
use super::*;

/// The `<p:bg>` of a part in `pptx`.
fn background(pptx: &std::path::Path, part: &str) -> Option<String> {
    let parts = super::zip::entries(&std::fs::read(pptx).expect("reads the pptx"));
    let (_, body) = parts.into_iter().find(|(name, _)| name == part).unwrap_or_else(|| panic!("no {part}"));
    let xml = String::from_utf8(body).expect("UTF-8 XML");
    let start = xml.find("<p:bg>")?;
    let end = xml[start..].find("</p:bg>").expect("a closed background") + start;
    Some(xml[start..end].to_string())
}

#[test]
fn a_master_color_is_saved_and_a_slide_color_undoes() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open_deck();
    worker.run(&doc, "master.edit", &[]).expect("the master view");
    let before = steps(&mut worker, &doc);
    worker.run(&doc, "page.fill", &[&0x14213D.to_string()]).expect("the master's color");
    assert_eq!(steps(&mut worker, &doc), before + 1, "a master color is one undo step");
    worker.run(&doc, "master.close", &[]).expect("back to slides");
    let odp = dir.path().join("styled.odp");
    doc.save_as(&mut worker, &crate::file_url(&odp), "odp").expect("saves odp");
    worker.close_doc(doc).expect("closes");
    // Reopened, the master still has it; PowerPoint gets it too.
    let back = worker.load(&crate::file_url(&odp)).expect("reopens");
    let pptx = dir.path().join("styled.pptx");
    back.save_as(&mut worker, &crate::file_url(&pptx), "pptx").expect("saves pptx");
    let master = background(&pptx, "ppt/slideMasters/slideMaster1.xml").expect("the master has a background");
    assert!(master.contains("<a:srgbClr val=\"14213D\""), "a solid fill, not a picture: {master}");
    assert_eq!(background(&pptx, "ppt/slides/slide1.xml"), None, "the slide follows its master");
    let before = steps(&mut worker, &back);
    worker.run(&back, "page.fill", &[&0xF5EFE0.to_string()]).expect("the slide's color");
    assert_eq!(steps(&mut worker, &back), before + 1, "a slide color is one undo step");
    back.save_as(&mut worker, &crate::file_url(&pptx), "pptx").expect("saves pptx");
    let own = background(&pptx, "ppt/slides/slide1.xml").expect("the slide has its own");
    assert!(own.contains("F5EFE0"), "{own}");
    worker.run(&back, "edit.undo", &[]).expect("undoes");
    back.save_as(&mut worker, &crate::file_url(&pptx), "pptx").expect("saves pptx");
    assert_eq!(background(&pptx, "ppt/slides/slide1.xml"), None, "undone, the slide follows its master again");
}
