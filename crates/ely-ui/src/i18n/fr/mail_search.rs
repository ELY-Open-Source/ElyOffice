//! French mail search messages.

pub(super) const FR: &[(&str, &str)] = &[
    ("mail.search", "Rechercher dans le courrier"),
    ("mail.search.in", "Rechercher dans"),
    ("mail.search.all", "Partout"),
    ("mail.search.from", "De"),
    ("mail.search.to", "À"),
    ("mail.search.subject", "Objet"),
    ("mail.search.body", "Texte"),
    ("mail.search.files", "Noms des pièces jointes"),
    ("mail.search.any_time", "N’importe quelle date"),
    (
        "mail.search.local",
        "Recherche dans le courrier gardé sur cet ordinateur, dans tous les comptes.",
    ),
    (
        "mail.search.headers",
        "Recherche dans le courrier gardé sur cet ordinateur, dans tous les comptes. {count} n’ont ici que leurs en-têtes ; leur texte n’a donc pas été cherché.",
    ),
    ("mail.search.none", "Aucun message ne correspond"),
];
