//! A page color on a master or a slide (0186).

use super::analysis::steps;
use super::show::open_deck;
use super::*;

/// The `<p:bg>` of a part in `pptx`.
fn background(pptx: &std::path::Path, part: &str) -> Option<String> {
    let parts = super::zip::entries(&std::fs::read(pptx).expect("reads the pptx"));
    let (_, body) = parts
        .into_iter()
        .find(|(name, _)| name == part)
        .unwrap_or_else(|| panic!("no {part}"));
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
    worker
        .run(&doc, "master.edit", &[])
        .expect("the master view");
    let before = steps(&mut worker, &doc);
    worker
        .run(&doc, "page.fill", &[&0x14213D.to_string()])
        .expect("the master's color");
    assert_eq!(
        steps(&mut worker, &doc),
        before + 1,
        "a master color is one undo step"
    );
    worker
        .run(&doc, "master.close", &[])
        .expect("back to slides");
    let odp = dir.path().join("styled.odp");
    doc.save_as(&mut worker, &crate::file_url(&odp), "odp")
        .expect("saves odp");
    worker.close_doc(doc).expect("closes");
    // Reopened, the master still has it; PowerPoint gets it too.
    let back = worker.load(&crate::file_url(&odp)).expect("reopens");
    let pptx = dir.path().join("styled.pptx");
    back.save_as(&mut worker, &crate::file_url(&pptx), "pptx")
        .expect("saves pptx");
    let master = background(&pptx, "ppt/slideMasters/slideMaster1.xml")
        .expect("the master has a background");
    assert!(
        master.contains("<a:srgbClr val=\"14213D\""),
        "a solid fill, not a picture: {master}"
    );
    assert_eq!(
        background(&pptx, "ppt/slides/slide1.xml"),
        None,
        "the slide follows its master"
    );
    let before = steps(&mut worker, &back);
    worker
        .run(&back, "page.fill", &[&0xF5EFE0.to_string()])
        .expect("the slide's color");
    assert_eq!(
        steps(&mut worker, &back),
        before + 1,
        "a slide color is one undo step"
    );
    back.save_as(&mut worker, &crate::file_url(&pptx), "pptx")
        .expect("saves pptx");
    let own = background(&pptx, "ppt/slides/slide1.xml").expect("the slide has its own");
    assert!(own.contains("F5EFE0"), "{own}");
    worker.run(&back, "edit.undo", &[]).expect("undoes");
    back.save_as(&mut worker, &crate::file_url(&pptx), "pptx")
        .expect("saves pptx");
    assert_eq!(
        background(&pptx, "ppt/slides/slide1.xml"),
        None,
        "undone, the slide follows its master again"
    );
}

/// One slide on a half-transparent white master.
const SHEER: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
 xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.presentation">
 <office:styles>
  <style:style style:name="Default-background" style:family="presentation">
   <style:graphic-properties draw:stroke="none" draw:fill="solid" draw:fill-color="#ffffff" draw:opacity="50%"/>
  </style:style>
 </office:styles>
 <office:automatic-styles>
  <style:style style:name="Mdp1" style:family="drawing-page">
   <style:drawing-page-properties draw:fill="solid" draw:fill-color="#ffffff" draw:opacity="50%"/>
  </style:style>
 </office:automatic-styles>
 <office:master-styles><style:master-page style:name="Default" draw:style-name="Mdp1"/></office:master-styles>
 <office:body><office:presentation>
 <draw:page draw:name="One" draw:master-page-name="Default"><draw:frame svg:x="2cm" svg:y="2cm" svg:width="10cm" svg:height="3cm"><draw:text-box><text:p>First</text:p></draw:text-box></draw:frame></draw:page>
 </office:presentation></office:body>
</office:document>"##;

/// The master's background style, as saved flat.
fn master_ground(worker: &mut Worker, doc: &Doc, flat: &std::path::Path) -> String {
    doc.save_as(worker, &crate::file_url(flat), "fodp")
        .expect("saves flat");
    let xml = std::fs::read_to_string(flat).expect("reads");
    let style = &xml[xml
        .find("style:name=\"Default-background\"")
        .expect("the background style")..];
    // An empty style closes itself; never read into the next.
    let open = style.find('>').expect("the start tag");
    match style[..open].ends_with('/') {
        true => style[..open].to_string(),
        false => style[..style.find("</style:style>").expect("closed")].to_string(),
    }
}

#[test]
fn a_master_color_redoes_with_what_it_kept() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install().expect("LOK"), &dir.path().join("p")).expect("up");
    let path = dir.path().join("sheer.fodp");
    std::fs::write(&path, SHEER).expect("writes");
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    let flat = dir.path().join("out.fodp");
    let start = master_ground(&mut worker, &doc, &flat);
    assert!(
        start.contains("draw:opacity=\"50%\""),
        "the master starts half clear: {start}"
    );
    worker
        .run(&doc, "master.edit", &[])
        .expect("the master view");
    worker
        .run(&doc, "page.fill", &[&0x14213D.to_string()])
        .expect("the master's color");
    let set = master_ground(&mut worker, &doc, &flat);
    assert!(
        set.contains("#14213d") && set.contains("draw:opacity=\"50%\""),
        "the color joins what was kept: {set}"
    );
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    let undone = master_ground(&mut worker, &doc, &flat);
    assert!(
        undone.contains("#ffffff") && !undone.contains("#14213d"),
        "{undone}"
    );
    worker.run(&doc, "edit.redo", &[]).expect("redoes");
    assert_eq!(
        master_ground(&mut worker, &doc, &flat),
        set,
        "redo sets what the change set"
    );
}

/// The background inherits half clarity from its master's objects style.
const INHERITED: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
 xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.presentation">
 <office:styles>
  <style:style style:name="Default-backgroundobjects" style:family="presentation">
   <style:graphic-properties draw:opacity="50%"/>
  </style:style>
  <style:style style:name="Default-background" style:family="presentation" style:parent-style-name="Default-backgroundobjects">
   <style:graphic-properties draw:fill="solid" draw:fill-color="#ffffff"/>
  </style:style>
 </office:styles>
 <office:master-styles><style:master-page style:name="Default"/></office:master-styles>
 <office:body><office:presentation>
 <draw:page draw:name="One" draw:master-page-name="Default"><draw:frame svg:x="2cm" svg:y="2cm" svg:width="10cm" svg:height="3cm"><draw:text-box><text:p>First</text:p></draw:text-box></draw:frame></draw:page>
 </office:presentation></office:body>
</office:document>"##;

#[test]
fn an_inherited_property_stays_inherited_through_redo() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install().expect("LOK"), &dir.path().join("p")).expect("up");
    let path = dir.path().join("inherited.fodp");
    std::fs::write(&path, INHERITED).expect("writes");
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    let flat = dir.path().join("out.fodp");
    let start = master_ground(&mut worker, &doc, &flat);
    let inherits = |style: &str| {
        style.contains("style:parent-style-name=\"Default-backgroundobjects\"")
            && !style.contains("draw:opacity")
    };
    assert!(
        inherits(&start),
        "the clarity is inherited, not its own: {start}"
    );
    worker
        .run(&doc, "master.edit", &[])
        .expect("the master view");
    worker
        .run(&doc, "page.fill", &[&0x14213D.to_string()])
        .expect("the master's color");
    let set = master_ground(&mut worker, &doc, &flat);
    assert!(
        set.contains("#14213d") && inherits(&set),
        "the color alone becomes its own: {set}"
    );
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    assert!(
        master_ground(&mut worker, &doc, &flat).contains("#ffffff"),
        "undone"
    );
    worker.run(&doc, "edit.redo", &[]).expect("redoes");
    assert_eq!(
        master_ground(&mut worker, &doc, &flat),
        set,
        "redo sets what the change set"
    );
}

/// Slide one's XML in `pptx`.
fn first_slide(pptx: &std::path::Path) -> String {
    let parts = super::zip::entries(&std::fs::read(pptx).expect("reads the pptx"));
    let (_, body) = parts
        .into_iter()
        .find(|(name, _)| name == "ppt/slides/slide1.xml")
        .expect("slide one");
    String::from_utf8(body).expect("UTF-8 XML")
}

#[test]
fn a_slide_follows_its_master_again_and_hides_its_objects_in_one_step() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open_deck();
    let pptx = dir.path().join("own.pptx");
    let saved = |worker: &mut Worker| {
        doc.save_as(worker, &crate::file_url(&pptx), "pptx")
            .expect("saves pptx");
        first_slide(&pptx)
    };
    worker
        .run(&doc, "page.fill", &[&0xF5EFE0.to_string()])
        .expect("the slide's color");
    assert!(saved(&mut worker).contains("F5EFE0"), "its own color");
    let before = steps(&mut worker, &doc);
    worker
        .run(&doc, "page.follow", &[])
        .expect("follows its master");
    assert_eq!(
        steps(&mut worker, &doc),
        before + 1,
        "following is one undo step"
    );
    let followed = saved(&mut worker);
    assert!(
        !followed.contains("<p:bg>"),
        "no background of its own: {followed}"
    );
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    assert!(
        saved(&mut worker).contains("F5EFE0"),
        "undone, its own color is back"
    );
    assert!(
        !saved(&mut worker).contains("showMasterSp=\"0\""),
        "the master's objects show"
    );
    let before = steps(&mut worker, &doc);
    worker
        .run(&doc, "slide.master_objects", &[])
        .expect("hides them");
    assert_eq!(
        steps(&mut worker, &doc),
        before + 1,
        "hiding is one undo step"
    );
    assert!(
        saved(&mut worker).contains("showMasterSp=\"0\""),
        "hidden on this slide"
    );
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    assert!(
        !saved(&mut worker).contains("showMasterSp=\"0\""),
        "undone, they show again"
    );
    worker.run(&doc, "edit.redo", &[]).expect("redoes");
    assert!(
        saved(&mut worker).contains("showMasterSp=\"0\""),
        "redone, hidden again"
    );
}
