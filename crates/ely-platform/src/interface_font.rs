//! The system's interface font, the default when none is chosen.

/// gpui's name for the platform's interface font.
pub const SYSTEM_UI: &str = ".SystemUIFont";

/// Interface families to try, the most native first (#228).
#[cfg(target_os = "macos")]
pub fn families() -> impl Iterator<Item = String> {
    std::iter::once(SYSTEM_UI.to_string())
}

/// Interface families to try, the most native first (#228).
#[cfg(windows)]
pub fn families() -> impl Iterator<Item = String> {
    // Windows 11 ships this file; older versions lack the font.
    let variable = std::env::var_os("WINDIR")
        .map(|windows| {
            std::path::Path::new(&windows)
                .join("Fonts")
                .join("SegUIVar.ttf")
        })
        .is_some_and(|file| file.is_file());
    let first = variable.then(|| "Segoe UI Variable Text".to_string());
    // gpui's system name is the icon title face, a locale's.
    first
        .into_iter()
        .chain(["Segoe UI", SYSTEM_UI].map(String::from))
}

/// Interface families to try, the most native first (#228).
#[cfg(not(any(target_os = "macos", windows)))]
pub fn families() -> impl Iterator<Item = String> {
    // gpui's system name means IBM Plex Sans here.
    std::iter::once_with(desktop)
        .chain(std::iter::once_with(sans))
        .flatten()
}

/// The GTK desktop's interface font, which KDE also writes.
#[cfg(not(any(target_os = "macos", windows)))]
fn desktop() -> Option<String> {
    let said = run(
        "gsettings",
        &["get", "org.gnome.desktop.interface", "font-name"],
    )?;
    pango_family(&said)
}

/// Fontconfig's sans-serif match.
#[cfg(not(any(target_os = "macos", windows)))]
fn sans() -> Option<String> {
    let said = run("fc-match", &["--format=%{family[0]}", "sans-serif"])?;
    Some(said.trim().to_string()).filter(|family| !family.is_empty())
}

#[cfg(not(any(target_os = "macos", windows)))]
fn run(program: &str, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new(program)
        .args(args)
        .output()
        .map_err(|error| log::debug!("interface font: {program} did not run: {error}"))
        .ok()?;
    if !output.status.success() {
        log::debug!("interface font: {program} failed with {}", output.status);
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Pango's style, weight, variant, stretch and gravity words.
#[cfg(any(not(any(target_os = "macos", windows)), test))]
const PANGO_WORDS: [&str; 48] = [
    "normal",
    "roman",
    "oblique",
    "italic",
    "small-caps",
    "all-small-caps",
    "petite-caps",
    "all-petite-caps",
    "unicase",
    "title-caps",
    "ultra-condensed",
    "extra-condensed",
    "condensed",
    "semi-condensed",
    "semi-expanded",
    "expanded",
    "extra-expanded",
    "ultra-expanded",
    "thin",
    "ultra-light",
    "extra-light",
    "light",
    "semi-light",
    "demi-light",
    "book",
    "regular",
    "medium",
    "semi-bold",
    "demi-bold",
    "bold",
    "ultra-bold",
    "extra-bold",
    "heavy",
    "black",
    "ultra-black",
    "extra-black",
    "ultralight",
    "ultrabold",
    "ultraheavy",
    "semibold",
    "not-rotated",
    "south",
    "upside-down",
    "north",
    "rotated-left",
    "east",
    "rotated-right",
    "west",
];

/// A Pango description's first family, as in `'Cantarell Bold 11'`.
#[cfg(any(not(any(target_os = "macos", windows)), test))]
fn pango_family(said: &str) -> Option<String> {
    let quoted = said.trim().trim_matches('\'').trim();
    // Variation axes and features end the description.
    let end = quoted
        .split_whitespace()
        .position(|word| word.starts_with(['@', '#']))
        .unwrap_or(usize::MAX);
    let description = quoted
        .split_whitespace()
        .take(end)
        .collect::<Vec<_>>()
        .join(" ");
    let description = description.as_str();
    // Families end at a comma; style and size follow.
    let (families, rest) = match description.split_once(',') {
        Some((families, rest)) => (families, Some(rest)),
        None => (description, None),
    };
    let mut words: Vec<&str> = families.split_whitespace().collect();
    if rest.is_none() {
        if words
            .last()
            .is_some_and(|size| size.trim_end_matches("px").parse::<f32>().is_ok())
        {
            words.pop();
        }
        while words.len() > 1
            && words
                .last()
                .is_some_and(|word| PANGO_WORDS.contains(&word.to_lowercase().as_str()))
        {
            words.pop();
        }
    }
    Some(words.join(" ")).filter(|family| !family.is_empty())
}

#[cfg(test)]
mod tests {
    use super::pango_family;

    #[test]
    fn a_pango_description_gives_its_first_family_alone() {
        let cases = [
            ("'Ubuntu Sans 11'\n", Some("Ubuntu Sans")),
            ("'Adwaita Sans 11'", Some("Adwaita Sans")),
            ("'Noto Sans 10.5'", Some("Noto Sans")),
            ("'Inter 14px'", Some("Inter")),
            ("'Cantarell'", Some("Cantarell")),
            ("'Cantarell Bold 11'", Some("Cantarell")),
            ("'Noto Sans Semi-Bold Italic 10'", Some("Noto Sans")),
            ("'Source Sans 3, Noto Sans, 11'", Some("Source Sans 3")),
            ("'Sans Condensed 11'", Some("Sans")),
            ("'Bold 11'", Some("Bold")),
            ("'Cantarell Bold 11 @wght=700'", Some("Cantarell")),
            (
                "'Cantarell 11 @wght=700,wdth=90 #tnum=1'",
                Some("Cantarell"),
            ),
            ("'Inter #ss01=1,tnum=1'", Some("Inter")),
            ("''", None),
        ];
        for (said, family) in cases {
            assert_eq!(pango_family(said).as_deref(), family, "{said}");
        }
    }
}
