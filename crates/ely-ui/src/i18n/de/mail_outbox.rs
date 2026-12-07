//! German outbox messages.

pub(super) const DE: &[(&str, &str)] = &[
    ("mail.boxes.outbox", "Postausgang"),
    (
        "mail.outbox.pick",
        "Wählen Sie eine Nachricht, um ihren Stand zu sehen",
    ),
    ("mail.outbox.state", "Status"),
    ("mail.outbox.queued_at", "Eingereiht"),
    ("mail.outbox.tried_at", "Zuletzt versucht"),
    ("mail.outbox.message_id", "Message-ID"),
    ("mail.outbox.queued", "Eingereiht"),
    ("mail.outbox.waiting", "Wartet auf den Server: {error}"),
    ("mail.outbox.sending", "Wird gesendet"),
    (
        "mail.outbox.accepted",
        "Vom Server angenommen; die Kopie wird in „Gesendet“ gespeichert",
    ),
    (
        "mail.outbox.unfiled",
        "Vom Server angenommen; die Kopie wurde nicht in „Gesendet“ gespeichert: {error}",
    ),
    (
        "mail.outbox.filing_later",
        "Vom Server angenommen; die Kopie für „Gesendet“ wartet auf den Server: {error}. Bei der nächsten Synchronisierung wird es erneut versucht.",
    ),
    ("mail.outbox.failed", "Fehlgeschlagen: {error}"),
    ("mail.outbox.unsure", "Ergebnis unbekannt: {error}"),
    (
        "mail.outbox.stopped",
        "Ergebnis unbekannt: ElyMail wurde beim Senden beendet",
    ),
    ("mail.outbox.cancelled", "Abgebrochen"),
    (
        "mail.outbox.unsure_help",
        "Der Server hat diese Nachricht vielleicht. ElyMail sendet sie nicht von selbst erneut. Prüfen Sie „Gesendet“ oder fragen Sie einen Empfänger, und entfernen Sie sie dann hier oder senden Sie sie erneut.",
    ),
    (
        "mail.outbox.accepted_help",
        "Angenommen heißt, dass der Server sie entgegengenommen hat, nicht, dass sie zugestellt oder gelesen wurde.",
    ),
    ("mail.outbox.retry", "Erneut versuchen"),
    ("mail.outbox.send", "Senden"),
    ("mail.outbox.send_again", "Trotzdem erneut senden"),
    ("mail.outbox.cancel", "Senden abbrechen"),
    ("mail.outbox.edit", "Bearbeiten"),
    ("mail.outbox.forget", "Entfernen"),
    ("mail.outbox.file_again", "Kopie erneut speichern"),
    (
        "mail.outbox.sent",
        "Der Server hat die Nachricht angenommen",
    ),
    (
        "mail.outbox.failed_toast",
        "Nicht gesendet: {error}. Die Nachricht bleibt im Postausgang.",
    ),
    (
        "mail.outbox.unfiled_toast",
        "Gesendet, aber die Kopie wurde nicht in „Gesendet“ gespeichert: {error}. Nur die Kopie wird erneut versucht.",
    ),
    (
        "mail.outbox.unfiled_later",
        "Gesendet, aber der Server für die Kopie in „Gesendet“ war nicht erreichbar: {error}. Die Kopie wird bei der nächsten Synchronisierung erneut versucht; die Nachricht wird nicht erneut gesendet.",
    ),
    (
        "mail.outbox.no_sent_folder",
        "das Konto listet keinen Ordner „Gesendet“ auf",
    ),
    (
        "mail.outbox.unread",
        "Der Postausgang konnte nicht gelesen werden: {error}",
    ),
    (
        "mail.outbox.unsaved",
        "Der Postausgang wurde nicht aktualisiert: {error}",
    ),
    (
        "mail.outbox.unqueued",
        "Die Nachricht wurde nicht in den Postausgang gelegt: {error}",
    ),
    ("mail.outbox.copy", "Eine Kopie in „Gesendet“ speichern"),
    (
        "mail.outbox.copy_note",
        "Hier standardmäßig aus: Dieser Anbieter legt gesendete E-Mails selbst ab.",
    ),
    (
        "mail.outbox.unsaved_choice",
        "Die Wahl für die Kopie in „Gesendet“ wurde nicht gespeichert: {error}",
    ),
    ("mail.outbox.files_size", "Anhänge: {size}"),
    (
        "mail.outbox.too_large",
        "Insgesamt etwa {size}; der Server von {address} nimmt höchstens {limit} an",
    ),
    (
        "mail.outbox.quit.title",
        "Mit nicht gesendeten E-Mails beenden?",
    ),
    (
        "mail.outbox.quit.sending",
        "Eine wird gerade gesendet; beim Beenden kann ihr Ergebnis unbekannt bleiben.",
    ),
    ("mail.outbox.quit.go", "Beenden"),
    (
        "mail.outbox.offline",
        "Noch nicht gesendet: {error}. Die Nachricht wartet im Postausgang. Der Versand wird bei der nächsten Synchronisierung oder über „Erneut versuchen“ dort erneut versucht. Er kann dort abgebrochen werden.",
    ),
    (
        "mail.outbox.unsure_toast",
        "Der Server hat die Nachricht vielleicht, hat sie aber nicht bestätigt: {error}. Sie wird nicht von selbst erneut gesendet; siehe Postausgang.",
    ),
    (
        "mail.outbox.quit.message",
        "{n} Nachrichten im Postausgang sind noch nicht erledigt. ElyMail sendet sie nach dem Beenden nicht; beim nächsten Öffnen versucht es sie erneut.",
    ),
    (
        "mail.outbox.quit.message.one",
        "Eine Nachricht im Postausgang ist noch nicht erledigt. ElyMail sendet sie nach dem Beenden nicht; beim nächsten Öffnen versucht es sie erneut.",
    ),
];
