//! French mail body menu messages.

pub(super) const FR: &[(&str, &str)] = &[
    ("mail.body.copy", "Copier"),
    ("mail.body.copy_link", "Copier l’adresse du lien"),
    ("mail.body.copy_picture", "Copier l’image"),
    ("mail.body.save_picture", "Enregistrer l’image sous…"),
    (
        "mail.body.blocked",
        "Chargez d’abord les images ci-dessus pour copier ou enregistrer celle-ci.",
    ),
    ("mail.body.uncopied", "L’image n’a pas été copiée : {error}"),
    (
        "mail.body.unsaved",
        "L’image n’a pas été enregistrée : {error}",
    ),
    ("mail.body.picture_name", "image"),
];
