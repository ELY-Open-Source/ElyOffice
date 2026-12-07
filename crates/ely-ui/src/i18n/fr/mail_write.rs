//! French message writing messages.

pub(super) const FR: &[(&str, &str)] = &[
    ("mail.write.title", "Nouveau message"),
    ("mail.write.from", "De"),
    ("mail.write.plain", "Texte brut"),
    ("mail.write.markdown", "Markdown"),
    ("mail.write.wrote", "Le {date}, {sender} a écrit :"),
    ("mail.write.wrote_undated", "{sender} a écrit :"),
    (
        "mail.write.forwarded",
        "---------- Message transféré ----------",
    ),
    ("mail.write.lead.from", "De : {value}"),
    ("mail.write.lead.date", "Date : {value}"),
    ("mail.write.lead.subject", "Objet : {value}"),
    ("mail.write.lead.to", "À : {value}"),
    ("mail.write.lead.cc", "Cc : {value}"),
    (
        "mail.write.missing",
        "{n} pièces jointes ne sont pas téléchargées ; elles ne sont donc pas transférées",
    ),
    (
        "mail.write.headers_only",
        "Seuls les en-têtes de ce message sont gardés ; son texte n’est donc pas cité",
    ),
    (
        "mail.write.sent_later",
        "Dans la boîte d’envoi. Les modifications faites ensuite n’y sont pas ; elles restent ici",
    ),
    (
        "mail.write.wait",
        "Attendez que le message soit dans la boîte d’envoi",
    ),
    ("mail.write.unnamed", "Fichier sans nom"),
    (
        "mail.write.reading",
        "Lecture de {n} fichiers ; Envoyer les attend",
    ),
    ("mail.write.no_account", "Ajoutez un compte avant d’écrire"),
    (
        "mail.write.link",
        "Ce lien de courrier ne s’ouvre pas : {error}",
    ),
    (
        "mail.write.unread",
        "Le message n’a pas pu être commencé : {error}",
    ),
    (
        "mail.write.unopened",
        "La fenêtre du message ne s’est pas ouverte : {error}",
    ),
    (
        "mail.write.attach_failed",
        "Un fichier n’a pas été joint : {error}",
    ),
    ("mail.write.discard.title", "Supprimer ce brouillon ?"),
    (
        "mail.write.discard.message",
        "Ce que vous avez écrit disparaît, ici et dans les brouillons du serveur.",
    ),
    ("mail.write.discard.go", "Supprimer"),
    ("mail.identity.name", "Nom de l’expéditeur"),
    ("mail.identity.save", "Enregistrer le nom et la signature"),
    ("mail.identity.saved", "Nom et signature enregistrés"),
    (
        "mail.identity.unsaved",
        "Le nom et la signature n’ont pas été enregistrés : {error}",
    ),
    (
        "mail.identity.unread",
        "Le nom et la signature n’ont pas pu être lus : {error}",
    ),
];
