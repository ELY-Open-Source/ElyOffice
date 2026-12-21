//! A font installed while the engine runs reaches it (#183).

use std::path::Path;

use super::input::open;
use super::*;

const ABC: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:body><office:text><text:p>ABC</text:p></office:text></office:body>
</office:document>"#;

/// Text in `font`, which a missing font report would name.
fn in_font(font: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:font-face-decls><style:font-face style:name="F" svg:font-family="&apos;{font}&apos;"/></office:font-face-decls>
 <office:styles><style:default-style style:family="paragraph"><style:text-properties style:font-name="F"/></style:default-style></office:styles>
 <office:body><office:text><text:p>ABC</text:p></office:text></office:body>
</office:document>"#
    )
}

/// Names the temporary home the parent made.
const HOME: &str = "ELY_INSTALLED_TEST_HOME";

fn listed(worker: &mut Worker, doc: &Doc, family: &str) -> bool {
    let json = worker
        .values(doc, crate::commands::FONTS_NOW)
        .expect("the font list");
    crate::commands::fonts(&json)
        .expect("the families")
        .iter()
        .any(|name| name == family)
}

/// Families the layout of `doc` reports missing.
fn missing(worker: &mut Worker, doc: &Doc) -> Vec<String> {
    let seen = poll_until(
        worker,
        doc,
        &Events::default(),
        std::time::Duration::from_secs(5),
        |seen| !seen.fonts.is_empty(),
    );
    seen.fonts.into_iter().map(|(font, _)| font).collect()
}

fn install(fonts: &Path, fixture: &str) {
    std::fs::create_dir_all(fonts).expect("the fonts folder");
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(fixture);
    let name = Path::new(fixture).file_name().expect("a file name");
    std::fs::copy(source, fonts.join(name)).expect("installs");
}

/// Runs `test` in a process whose fontconfig folders are new.
fn alone(test: &str, env: &[(&str, &str)]) {
    let home = tempfile::tempdir().expect("a temp dir");
    let mut child = std::process::Command::new(std::env::current_exe().expect("this test"));
    child.args([
        "--exact",
        &format!("client::tests::installed::{test}"),
        "--nocapture",
        "--include-ignored",
    ]);
    child
        .env("XDG_DATA_HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_CACHE_HOME", home.path().join("cache"))
        .env(HOME, home.path())
        .envs(env.iter().copied());
    let out = child.output().expect("the child runs");
    // A SKIP shows here as it does in other tests.
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && stdout.contains("1 passed"),
        "the child: {stdout}"
    );
}

// Fontconfig reads the user's fonts under XDG_DATA_HOME.
#[test]
fn a_font_installed_while_the_engine_runs_is_read() {
    alone("installed_alone", &[]);
}

// The user's fonts and rules folders come later (#263).
#[cfg(target_os = "linux")]
#[test]
fn a_waiting_engine_follows_new_fonts_and_rules() {
    alone("waiting_alone", &[]);
}

// The user's rules lead there too (#262).
#[cfg(target_os = "linux")]
#[test]
fn a_system_without_fontconfig_files_keeps_the_order_of_rules() {
    alone("waiting_alone", &[("FONTCONFIG_FILE", "/nonexistent")]);
}

/// What draws `font` in a document `worker` loads now.
#[cfg(target_os = "linux")]
fn drawn_by(worker: &mut Worker, dir: &Path, name: &str, font: &str) -> Vec<String> {
    let source = dir.join(name);
    std::fs::write(&source, in_font(font)).expect("writes");
    let doc = worker.load(&crate::file_url(&source)).expect("loads");
    let seen = poll_until(
        worker,
        &doc,
        &Events::default(),
        std::time::Duration::from_secs(5),
        |seen| !seen.fonts.is_empty(),
    );
    worker.close_doc(doc).expect("closes");
    let found = seen.fonts.into_iter().find(|(asked, _)| asked == font);
    found.map(|(_, by)| by).unwrap_or_default()
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "runs alone, from a_waiting_engine_follows_new_fonts_and_rules"]
fn waiting_alone() {
    // Run directly, the folders may be the user's own.
    let Some(home) = std::env::var_os(HOME) else {
        return eprintln!("SKIP: waiting_alone runs only from its parent test");
    };
    let Some(install_dir) = super::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let home = Path::new(&home);
    let dir = tempfile::tempdir().expect("a temp dir");
    let profile = dir.path().join("profile");
    let app = format!("rules-{}", std::process::id());
    let probe = crate::Probe::default();
    let log = std::fs::File::create(dir.path().join("engine.log")).expect("the log");
    let start = crate::Start::wait(&profile).expect("the start");
    Worker::idle(&start, &install_dir, probe, &app, log)
        .and_then(Worker::release)
        .expect("an engine waits");
    drop(start);
    install(&home.join("fonts"), "office/alias.ttf");
    let mut worker = Worker::adopt(&install_dir, &profile, &app, probe).expect("it is taken");
    let mut drawn = |name: &str, font: &str| drawn_by(&mut worker, dir.path(), name, font);
    assert_eq!(
        drawn("installed.fodt", "Ely Alias Sans"),
        Vec::<String>::new(),
        "a font installed while the engine waited"
    );
    let before = drawn("before.fodt", "Ely Nobody");
    assert_ne!(before, ["Ely Alias Sans"], "no rule names it yet");
    // Ely's own rule holds until the user writes one (#262).
    let own = drawn("own.fodt", "仿宋");
    assert!(own.contains(&"Noto Serif SC".to_string()), "{own:?}");
    let rules = home.join("config/fontconfig/conf.d");
    std::fs::create_dir_all(&rules).expect("the rules folder");
    let asked = [
        ("Ely Nobody", "Liberation Mono"),
        ("Ely Nobody", "Ely Alias Sans"),
        ("仿宋", "Ely Alias Sans"),
        ("Georgia", "Ely Alias Sans"),
    ];
    for (at, (font, by)) in asked.iter().enumerate() {
        let rule = format!(
            r#"<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig><alias binding="same"><family>{font}</family><accept><family>{by}</family></accept></alias></fontconfig>"#
        );
        std::fs::write(rules.join("31-user.conf"), rule).expect("the rule");
        let now = drawn(&format!("rule{at}.fodt"), font);
        // Another font lends the marks Ely Alias Sans lacks.
        assert!(
            now.iter().any(|used| used == by) && !(at == 1 && now.contains(&asked[0].1.into())),
            "{font}: the user's rule, written while the engine ran: {now:?}"
        );
    }
    worker.shutdown().expect("the engine shuts down");
}

#[test]
#[ignore = "runs alone, from a_font_installed_while_the_engine_runs_is_read"]
fn installed_alone() {
    // Run directly, XDG_DATA_HOME may be the user's own.
    let Some(home) = std::env::var_os(HOME) else {
        return eprintln!("SKIP: installed_alone runs only from its parent test");
    };
    assert_eq!(
        std::env::var_os("XDG_DATA_HOME").as_ref(),
        Some(&home),
        "XDG_DATA_HOME is not the parent's temp dir"
    );
    if super::install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let fonts = Path::new(&home).join("fonts");
    // A subfolder fontconfig scans at the engine's start.
    let family = fonts.join("family");
    std::fs::create_dir_all(&family).expect("the subfolder");
    let (dir, mut worker, open_doc) = open(ABC);
    assert!(
        !listed(&mut worker, &open_doc, "Ely Alias Sans"),
        "listed before it is installed"
    );
    // A deck in a text edit, its own engine.
    let (deck_dir, mut deck_worker, deck) = super::show::open_deck();
    click(&mut deck_worker, &deck, 2500, 1500);
    deck_worker.post_key(&deck, 0, 1029).expect("End");
    // Within the second of that list request.
    install(&fonts, "office/alias.ttf");
    let later = dir.path().join("later.fodt");
    std::fs::write(&later, in_font("Ely Alias Sans")).expect("writes");
    let later = worker.load(&crate::file_url(&later)).expect("loads");
    // The load alone reads it: no list request in between.
    assert_eq!(
        missing(&mut worker, &later),
        Vec::<String>::new(),
        "a document opened after installing"
    );
    install(&family, "ui/gap.ttf");
    assert!(
        listed(&mut worker, &open_doc, "Ely Gap Sans"),
        "the open document's list, with no load between"
    );
    // Another document loading leaves the deck's text edit alone.
    let other = deck_dir.path().join("other.fodt");
    std::fs::write(&other, ABC).expect("writes");
    deck_worker.load(&crate::file_url(&other)).expect("loads");
    deck_worker
        .run(&deck, "format.font", &["Liberation Mono"])
        .expect("the font runs");
    deck_worker
        .post_text(&deck, false, "实施")
        .expect("the text posts");
    deck_worker
        .post_text(&deck, true, "")
        .expect("the commit posts");
    let out = deck_dir.path().join("out.fodp");
    deck.save_as(&mut deck_worker, &crate::file_url(&out), "fodp")
        .expect("saves");
    assert!(
        std::fs::read_to_string(&out)
            .expect("reads")
            .contains("实施"),
        "the typed text was lost"
    );
    // Impress, printer-free by default, updates its list too.
    assert!(
        listed(&mut deck_worker, &deck, "Ely Alias Sans"),
        "the deck's list"
    );
}
