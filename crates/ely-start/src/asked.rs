//! Which app a launcher opens, and with what.

use std::ffi::OsString;

/// Every app's slug and name, tab-separated.
const APPS: &str = include_str!("../../../packaging/apps.tsv");

/// The app to open and the arguments it gets.
#[derive(Debug, PartialEq)]
pub struct Asked {
    pub slug: OsString,
    pub name: OsString,
    pub rest: Vec<OsString>,
}

/// The app `<slug>-start` is named for.
fn named(stem: &str) -> Option<(&'static str, &'static str)> {
    let slug = stem.to_ascii_lowercase();
    let slug = slug.strip_suffix("-start")?;
    APPS.lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            Some((fields.next()?, fields.next()?))
        })
        .find(|(known, _)| *known == slug)
}

/// Reads `args` for the launcher file `stem`.
pub fn asked(stem: &str, args: impl IntoIterator<Item = OsString>) -> Option<Asked> {
    let mut args: Vec<_> = args.into_iter().collect();
    let Some((slug, name)) = named(stem) else {
        let mut args = args.into_iter();
        return Some(Asked {
            slug: args.next()?,
            name: args.next()?,
            rest: args.collect(),
        });
    };
    // Only our own commands name the app (#268).
    if args.len() >= 2 && args[0] == slug && args[1] == name {
        args.drain(..2);
    }
    Some(Asked {
        slug: slug.into(),
        name: name.into(),
        rest: args,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(stem: &str, args: &[&str]) -> Option<(String, String, Vec<String>)> {
        let text = |text: OsString| text.into_string().expect("plain text");
        let asked = asked(stem, args.iter().map(OsString::from))?;
        let rest = asked.rest.into_iter().map(text).collect();
        Some((text(asked.slug), text(asked.name), rest))
    }

    fn app(slug: &str, name: &str, rest: &[&str]) -> Option<(String, String, Vec<String>)> {
        let rest = rest.iter().map(|arg| (*arg).to_owned()).collect();
        Some((slug.to_owned(), name.to_owned(), rest))
    }

    #[test]
    fn its_own_name_stands_in_for_missing_arguments() {
        let (one, two) = (r"C:\a b\one.doc", r"C:\two.doc");
        let doc = |rest: &[&str]| app("ely-doc", "ElyDoc", rest);
        assert_eq!(read("ely-doc-start", &[]), doc(&[]));
        assert_eq!(read("ely-doc-start", &[one]), doc(&[one]));
        assert_eq!(read("ely-doc-start", &[one, two]), doc(&[one, two]));
        assert_eq!(read("Ely-Doc-Start", &[one]), doc(&[one]));
        assert_eq!(
            read("ely-doc-start", &["ely-doc", "ElyDoc", one]),
            doc(&[one])
        );
        assert_eq!(
            read("ely-pdf-start", &["a.pdf"]),
            app("ely-pdf", "ElyPDF", &["a.pdf"])
        );
    }

    #[test]
    fn another_name_needs_the_app_given() {
        assert_eq!(read("ely-start", &["file.doc"]), None);
        assert_eq!(
            read("ely-start", &["probe", "Probe", "file.doc"]),
            app("probe", "Probe", &["file.doc"])
        );
    }
}
