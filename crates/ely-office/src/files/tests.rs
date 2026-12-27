//! Files: password asks, packages, kinds and folders.

use super::*;

#[test]
fn only_an_engine_refusal_asks_for_a_password() {
    use std::io;
    assert!(super::asks_password(&io::Error::new(
        io::ErrorKind::PermissionDenied,
        ely_ipc::Locked
    )));
    // EACCES (13) on unix, ERROR_ACCESS_DENIED (5) on Windows.
    let os = io::Error::from_raw_os_error(if cfg!(windows) { 5 } else { 13 });
    assert_eq!(os.kind(), io::ErrorKind::PermissionDenied);
    assert!(!super::asks_password(&os));
    let spawn = io::Error::new(io::ErrorKind::PermissionDenied, "the worker did not start");
    assert!(
        !super::asks_password(&spawn),
        "a codeless denial is no lock"
    );
    let no_key = ely_ipc::Worded::error(io::ErrorKind::PermissionDenied, "error.no_key", &[]);
    assert!(!super::asks_password(&no_key));
}

const KIND: Kind = Kind {
    app: ely_platform::AppId::Doc,
    kept: &["docx", "odt", "doc"],
    save_as: &["docx", "odt"],
    macros: Some(&["docm", "dotm"]),
};

#[test]
fn saves_keep_the_format_and_save_as_converts() {
    let kept = |path: &str| kept_format(&KIND, Path::new(path));
    assert_eq!(kept("/a/Contract.DOC").expect("doc"), "doc");
    assert_eq!(kept("/a/b.odt").expect("odt"), "odt");
    assert!(kept("/a/b.pages").is_err(), "unknown formats fail");
    assert_eq!(save_as_format(&KIND, Path::new("/a/b.docx")), Some("docx"));
    assert_eq!(save_as_format(&KIND, Path::new("/a/b.pdf")), None);
}

#[test]
fn a_package_name_over_other_bytes_fails_before_loading() {
    let dir = tempfile::tempdir().expect("a dir");
    let write = |name: &str, body: &[u8]| {
        let path = dir.path().join(name);
        std::fs::write(&path, body).expect("writes");
        path
    };
    let error = check_package(&write("text.docx", b"examplefile.com - Sample Files\r\n"))
        .expect_err("plain text");
    let inner = error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<NotPackage>())
        .expect("named");
    assert_eq!(inner.0, "docx");
    assert!(
        check_package(&write("pk.XLSX", b"PK not a zip")).is_err(),
        "only the full signature"
    );
    for name in [
        "plain.potm",
        "plain.ppsm",
        "plain.xltm",
        "plain.dotm",
        "plain.odp",
    ] {
        assert!(check_package(&write(name, b"plain")).is_err(), "{name}");
    }
    check_package(&write("zip.pptx", b"PK\x03\x04rest")).expect("a zip");
    check_package(&write("sealed.docx", OLE)).expect("encrypted");
    check_package(&write("empty.docx", b"")).expect("an empty file");
    check_package(&write("text.doc", b"plain")).expect("not a package format");
    check_package(&write("rows.csv", b"a,b")).expect("not a package format");
}

#[test]
fn macros_are_found_by_structure_never_by_text() {
    let dir = std::env::temp_dir().join(format!("ely-office-risk-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a dir");
    let write = |name: &str, body: &[u8]| {
        let path = dir.join(name);
        std::fs::write(&path, body).expect("writes");
        path
    };
    assert!(macro_risk(&KIND, &write("a.docm", b"PK")).expect("docm"));
    let notes = write(
        "notes.txt",
        b"The archive path is Basic/Standard/Module1.xml and vbaProject.bin",
    );
    assert!(
        !macro_risk(&KIND, &notes).expect("text"),
        "words in text are not macros"
    );
    let example = write(
        "xml-example.txt",
        b"Example: <ooo:library-embedded ooo:name=\"Standard\">",
    );
    assert!(
        !macro_risk(&KIND, &example).expect("text with a tag"),
        "unbound tags are text"
    );
    let root = |prefix: &str| {
        format!(
            "<office:document xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:{prefix}=\"http://openoffice.org/2004/office\">"
        )
    };
    let basic = format!(
        "{}<ooo:libraries><ooo:library-embedded ooo:name=\"Standard\"/>",
        root("ooo")
    );
    assert!(macro_risk(&KIND, &write("f.fodt", basic.as_bytes())).expect("flat basic"));
    let alias = format!(
        "{}<basic:libraries><basic:library-embedded basic:name=\"Standard\"/>",
        root("basic")
    );
    assert!(
        macro_risk(&KIND, &write("g.fodt", alias.as_bytes())).expect("aliased"),
        "any bound prefix counts"
    );
    let nested = format!(
        "{}<office:scripts><office:script xmlns:x=\"http://openoffice.org/2004/office\"><x:libraries><x:library-embedded x:name=\"Standard\"/>",
        root("ooo")
    );
    assert!(
        macro_risk(&KIND, &write("n.fods", nested.as_bytes())).expect("nested"),
        "a child may declare the namespace"
    );
    let shadowed = format!(
        "{}<ooo:p xmlns:ooo=\"urn:other\"><ooo:library-embedded/></ooo:p>",
        root("ooo")
    );
    assert!(
        !macro_risk(&KIND, &write("s.fodt", shadowed.as_bytes())).expect("shadowed"),
        "a prefix rebound elsewhere is not Basic"
    );
    let broken = format!("{}<a></b>", root("ooo"));
    assert!(
        macro_risk(&KIND, &write("bad.fodt", broken.as_bytes())).is_err(),
        "broken flat ODF is an error"
    );
    for (name, text) in [
        ("heart.txt", "<3 my notes\nsecond line\n"),
        ("crossed.txt", "<b>bold</i> text"),
        ("open.txt", "<p>a<br></p>"),
        ("spaced.txt", "< not a tag"),
        ("page.txt", "<html><body>hi</body></html>"),
    ] {
        let text = write(name, text.as_bytes());
        assert!(!macro_risk(&KIND, &text).expect(name), "{name} is text");
    }
    for (name, bytes) in [
        ("utf32.txt", &b"\xFF\xFE\0\0h\0\0\0i\0\0\0"[..]),
        ("odd.txt", &b"\xFF\xFEh\0i\0!"[..]),
        ("lone.txt", &b"\xFF\xFEh\0\x00\xD8i\0"[..]),
    ] {
        assert!(
            !macro_risk(&KIND, &write(name, bytes)).expect(name),
            "{name} is text"
        );
    }
    let le: Vec<u8> = [0xFF, 0xFE, 0, 0]
        .into_iter()
        .chain(basic.chars().flat_map(|c| (c as u32).to_le_bytes()))
        .collect();
    assert!(
        macro_risk(&KIND, &write("le32.fodt", &le)).expect("UTF-32LE"),
        "UTF-32 flat ODF is read"
    );
    let be: Vec<u8> = basic
        .chars()
        .flat_map(|c| (c as u32).to_be_bytes())
        .collect();
    assert!(
        macro_risk(&KIND, &write("be32.fodt", &be)).expect("UTF-32BE"),
        "no BOM, big-endian"
    );
    std::fs::remove_dir_all(&dir).expect("cleans");
}

/// A zip of one stored entry.
fn stored(name: &str, data: &[u8]) -> Vec<u8> {
    let (size, len) = (
        (data.len() as u32).to_le_bytes(),
        (name.len() as u16).to_le_bytes(),
    );
    let mut zip = b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0\0\0\0\0".to_vec();
    zip.extend(size.into_iter().chain(size).chain(len).chain([0, 0]));
    zip.extend(name.as_bytes().iter().chain(data));
    let dir = zip.len() as u32;
    zip.extend(b"PK\x01\x02\x14\0\x14\0\0\0\0\0\0\0\0\0\0\0\0\0");
    zip.extend(size.into_iter().chain(size).chain(len).chain([0; 16]));
    zip.extend(name.as_bytes());
    let mut crc = flate2::Crc::new();
    crc.update(data);
    for at in [14, dir as usize + 16] {
        zip[at..at + 4].copy_from_slice(&crc.sum().to_le_bytes());
    }
    let dir_size = zip.len() as u32 - dir;
    zip.extend(b"PK\x05\x06\0\0\0\0\x01\0\x01\0");
    zip.extend(
        dir_size
            .to_le_bytes()
            .into_iter()
            .chain(dir.to_le_bytes())
            .chain([0, 0]),
    );
    zip
}

#[test]
fn sections_are_found_in_the_presentation_part() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
    assert!(
        sections(&fixtures.join("show/sections.pptx")).expect("deflated"),
        "two sections"
    );
    assert!(
        !sections(&fixtures.join("office/t.pptx")).expect("pptx"),
        "no sections"
    );
    assert!(!sections(&fixtures.join("show/trouble.fodp")).expect("flat odp"));
    assert!(
        !sections(&fixtures.join("office/t.docx")).expect("docx"),
        "no presentation part"
    );
    let dir = tempfile::tempdir().expect("a temp dir");
    // The part named with a backslash, which the kernel opens.
    let bytes = std::fs::read(fixtures.join("show/sections.pptx")).expect("reads");
    let (from, to) = (
        b"ppt/presentation.xml".as_slice(),
        b"ppt\\presentation.xml".as_slice(),
    );
    let mut renamed = bytes.clone();
    let at: Vec<usize> = bytes
        .windows(from.len())
        .enumerate()
        .filter(|(_, w)| *w == from)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(at.len(), 2, "the local and central names");
    at.iter()
        .for_each(|&i| renamed[i..i + to.len()].copy_from_slice(to));
    let slanted = dir.path().join("slanted.pptx");
    std::fs::write(&slanted, renamed).expect("writes");
    assert!(
        sections(&slanted).expect("a backslash name"),
        "its sections are still seen"
    );
    let write = |name: &str, xml: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, stored("ppt/presentation.xml", xml.as_bytes())).expect("writes");
        path
    };
    let deck = |inner: &str| {
        format!(
            r#"<p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:p14="http://schemas.microsoft.com/office/powerpoint/2010/main">{inner}</p:presentation>"#
        )
    };
    assert!(
        sections(&write("s.pptx", &deck("<p14:sectionLst/>"))).expect("stored"),
        "a stored part"
    );
    assert!(
        !sections(&write("p.pptx", &deck("<p:sectionLst/>"))).expect("other ns"),
        "only p14 counts"
    );
    assert!(
        sections(&write("b.pptx", &deck("<a></b><p14:sectionLst/>"))).is_err(),
        "broken XML is an error"
    );
    let raw = |name: &str, xml: Vec<u8>| {
        let path = dir.path().join(name);
        std::fs::write(&path, stored("ppt/presentation.xml", &xml)).expect("writes");
        path
    };
    let text = deck("<p14:sectionLst/>");
    let le: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let be: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
    assert!(sections(&raw("le.pptx", [&[0xFF, 0xFE][..], &le].concat())).expect("UTF-16LE"));
    assert!(sections(&raw("le-bare.pptx", le.clone())).expect("UTF-16LE, no BOM"));
    assert!(sections(&raw("be.pptx", [&[0xFE, 0xFF][..], &be].concat())).expect("UTF-16BE"));
    let utf32: Vec<u8> = text
        .chars()
        .flat_map(|c| (c as u32).to_le_bytes())
        .collect();
    let key = |error: io::Error| {
        error
            .get_ref()
            .and_then(|inner| inner.downcast_ref::<ely_ipc::Worded>())
            .map(|worded| worded.key)
    };
    assert_eq!(
        key(sections(&raw("32.pptx", utf32)).expect_err("UTF-32")),
        Some("office.error.utf32"),
        "an error, not absence"
    );
    let surrogate = sections(&raw("bad.pptx", vec![0xFF, 0xFE, 0x3C, 0, 0x00, 0xD8]))
        .expect_err("a lone surrogate");
    assert_eq!(key(surrogate), Some("office.error.damaged"));
    let lzma = raw("lzma.pptx", text.into_bytes());
    let mut bytes = std::fs::read(&lzma).expect("reads");
    let central = bytes
        .windows(4)
        .position(|at| at == b"PK\x01\x02")
        .expect("a directory");
    bytes[central + 10] = 14;
    std::fs::write(&lzma, bytes).expect("writes");
    assert_eq!(
        key(sections(&lzma).expect_err("LZMA")),
        Some("office.error.zip_method")
    );
}

#[gpui::test]
fn package_errors_read_in_chinese_and_spanish(cx: &mut gpui::TestAppContext) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let deck =
        r#"<p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"/>"#;
    let wide = dir.path().join("32.pptx");
    let utf32: Vec<u8> = deck
        .chars()
        .flat_map(|c| (c as u32).to_le_bytes())
        .collect();
    std::fs::write(&wide, stored("ppt/presentation.xml", &utf32)).expect("writes");
    let mut lzma = stored("ppt/presentation.xml", deck.as_bytes());
    let central = lzma
        .windows(4)
        .position(|at| at == b"PK")
        .expect("a directory");
    lzma[central + 10] = 14;
    let packed = dir.path().join("lzma.pptx");
    std::fs::write(&packed, lzma).expect("writes");
    let errors = [&wide, &packed].map(|path| sections(path).expect_err("refused"));
    cx.update(|app| {
        for (locale, said) in [
            ("zh-CN", ["UTF-32 编码的 XML", "zip 压缩方式 14"]),
            ("es-ES", ["XML en UTF-32", "el método zip 14"]),
        ] {
            ely_ui::i18n::install_as(locale, app);
            for (error, said) in errors.iter().zip(said) {
                let shown = ely_ui::i18n::error(app, error);
                assert!(shown.contains(said), "{locale}: {shown}");
            }
        }
    });
}

#[test]
fn only_show_asks_and_a_seal_hides_the_sections() {
    let show = Kind {
        app: ely_platform::AppId::Show,
        kept: &["pptx"],
        save_as: &["pptx"],
        macros: None,
    };
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/show");
    let risk = |kind: &Kind, name: &str| section_risk(kind, &fixtures.join(name)).expect(name);
    assert_eq!(risk(&show, "sections.pptx"), Some(crate::Risk::Sections));
    assert_eq!(
        risk(&show, "sections-utf16.pptx"),
        Some(crate::Risk::Sections)
    );
    assert_eq!(
        risk(&show, "sections-locked.pptx"),
        Some(crate::Risk::Sealed)
    );
    assert_eq!(
        risk(&show, "sections-locked-tail.pptx"),
        Some(crate::Risk::Sealed),
        "the last entry"
    );
    assert_eq!(risk(&show, "trouble.fodp"), None);
    assert_eq!(
        risk(&KIND, "sections.pptx"),
        None,
        "Doc and Table never ask"
    );
}
