//! Spanish mail body menu messages.

pub(super) const ES: &[(&str, &str)] = &[
    ("mail.body.copy", "Copiar"),
    ("mail.body.copy_link", "Copiar dirección del enlace"),
    ("mail.body.copy_picture", "Copiar imagen"),
    ("mail.body.save_picture", "Guardar imagen como…"),
    (
        "mail.body.blocked",
        "Carga primero las imágenes de arriba para copiar o guardar esta.",
    ),
    ("mail.body.uncopied", "No se copió la imagen: {error}"),
    ("mail.body.unsaved", "No se guardó la imagen: {error}"),
    ("mail.body.picture_name", "imagen"),
];
