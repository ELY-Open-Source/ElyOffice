//! German mail body menu messages.

pub(super) const DE: &[(&str, &str)] = &[
    ("mail.body.copy", "Kopieren"),
    ("mail.body.copy_link", "Linkadresse kopieren"),
    ("mail.body.copy_picture", "Bild kopieren"),
    ("mail.body.save_picture", "Bild speichern unter …"),
    (
        "mail.body.blocked",
        "Laden Sie zuerst die Bilder oben, um dieses zu kopieren oder zu speichern.",
    ),
    (
        "mail.body.uncopied",
        "Das Bild wurde nicht kopiert: {error}",
    ),
    (
        "mail.body.unsaved",
        "Das Bild wurde nicht gespeichert: {error}",
    ),
    ("mail.body.picture_name", "Bild"),
];
