//! French outbox messages.

pub(super) const FR: &[(&str, &str)] = &[
    ("mail.boxes.outbox", "Boîte d’envoi"),
    (
        "mail.outbox.pick",
        "Choisissez un message pour voir où il en est",
    ),
    ("mail.outbox.state", "État"),
    ("mail.outbox.queued_at", "Mis en file"),
    ("mail.outbox.tried_at", "Dernier essai"),
    ("mail.outbox.message_id", "Message-ID"),
    ("mail.outbox.queued", "En file d’attente"),
    ("mail.outbox.waiting", "En attente du serveur : {error}"),
    ("mail.outbox.sending", "Envoi"),
    (
        "mail.outbox.accepted",
        "Accepté par le serveur ; sa copie est en cours d’enregistrement dans Envoyés",
    ),
    (
        "mail.outbox.unfiled",
        "Accepté par le serveur ; sa copie n’a pas été enregistrée dans Envoyés : {error}",
    ),
    (
        "mail.outbox.filing_later",
        "Accepté par le serveur ; sa copie pour Envoyés attend le serveur : {error}. Nouvel essai à la prochaine synchronisation.",
    ),
    ("mail.outbox.failed", "Échec : {error}"),
    ("mail.outbox.unsure", "Résultat inconnu : {error}"),
    (
        "mail.outbox.stopped",
        "Résultat inconnu : ElyMail s’est arrêté pendant l’envoi",
    ),
    ("mail.outbox.cancelled", "Annulé"),
    (
        "mail.outbox.accepted_help",
        "Accepté signifie que le serveur l’a pris, pas qu’il a été distribué ou lu.",
    ),
    ("mail.outbox.retry", "Réessayer"),
    ("mail.outbox.send", "Envoyer"),
    ("mail.outbox.send_again", "Renvoyer quand même"),
    ("mail.outbox.cancel", "Annuler l’envoi"),
    ("mail.outbox.edit", "Modifier"),
    ("mail.outbox.forget", "Retirer"),
    ("mail.outbox.file_again", "Enregistrer de nouveau la copie"),
    ("mail.outbox.sent", "Le serveur a accepté le message"),
    (
        "mail.outbox.failed_toast",
        "Non envoyé : {error}. Le message reste dans la boîte d’envoi.",
    ),
    (
        "mail.outbox.unfiled_toast",
        "Envoyé, mais sa copie n’a pas été enregistrée dans Envoyés : {error}. Seule la copie est retentée.",
    ),
    (
        "mail.outbox.unfiled_later",
        "Envoyé, mais le serveur de sa copie pour Envoyés n’a pas été joint : {error}. La copie est retentée à la prochaine synchronisation ; le message n’est pas renvoyé.",
    ),
    (
        "mail.outbox.no_sent_folder",
        "le compte ne liste aucun dossier Envoyés",
    ),
    (
        "mail.outbox.unread",
        "La boîte d’envoi n’a pas pu être lue : {error}",
    ),
    (
        "mail.outbox.unsaved",
        "La boîte d’envoi n’a pas été mise à jour : {error}",
    ),
    (
        "mail.outbox.unqueued",
        "Le message n’a pas été placé dans la boîte d’envoi : {error}",
    ),
    ("mail.outbox.copy", "Enregistrer une copie dans Envoyés"),
    (
        "mail.outbox.copy_note",
        "Désactivé par défaut ici : ce fournisseur classe lui-même le courrier envoyé.",
    ),
    (
        "mail.outbox.unsaved_choice",
        "Le choix de la copie dans Envoyés n’a pas été enregistré : {error}",
    ),
    ("mail.outbox.files_size", "Pièces jointes : {size}"),
    (
        "mail.outbox.too_large",
        "Environ {size} au total ; le serveur de {address} accepte au plus {limit}",
    ),
    (
        "mail.outbox.quit.title",
        "Quitter avec du courrier non envoyé ?",
    ),
    (
        "mail.outbox.quit.sending",
        "Un message est en cours d’envoi ; quitter peut laisser son résultat inconnu.",
    ),
    ("mail.outbox.quit.go", "Quitter"),
    (
        "mail.outbox.unsure_help",
        "Le serveur a peut-être ce message. ElyMail ne le renvoie pas de lui-même. Vérifiez Envoyés ou demandez à un destinataire, puis retirez-le ici ou renvoyez-le.",
    ),
    (
        "mail.outbox.offline",
        "Pas encore envoyé : {error}. Le message attend dans la Boîte d’envoi. Une nouvelle tentative aura lieu à la prochaine synchronisation ou lorsque vous choisissez « Réessayer » à cet endroit. Il peut y être annulé.",
    ),
    (
        "mail.outbox.unsure_toast",
        "Le serveur a peut-être le message mais ne l’a pas confirmé : {error}. Il n’est pas renvoyé de lui-même ; voir la boîte d’envoi.",
    ),
    (
        "mail.outbox.quit.message",
        "{n} messages de la boîte d’envoi ne sont pas terminés. ElyMail ne les envoie pas après sa fermeture ; il réessaie à sa prochaine ouverture.",
    ),
    (
        "mail.outbox.quit.message.one",
        "1 message de la boîte d’envoi n’est pas terminé. ElyMail ne l’envoie pas après sa fermeture ; il réessaie à sa prochaine ouverture.",
    ),
];
