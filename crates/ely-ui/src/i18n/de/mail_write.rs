//! German compose messages.

pub(super) const DE: &[(&str, &str)] = &[
    ("mail.write.title", "Neue Nachricht"),
    ("mail.write.from", "Von"),
    ("mail.write.plain", "Reiner Text"),
    ("mail.write.markdown", "Markdown"),
    ("mail.write.wrote", "Am {date} schrieb {sender}:"),
    ("mail.write.wrote_undated", "{sender} schrieb:"),
    (
        "mail.write.forwarded",
        "---------- Weitergeleitete Nachricht ----------",
    ),
    ("mail.write.lead.from", "Von: {value}"),
    ("mail.write.lead.date", "Datum: {value}"),
    ("mail.write.lead.subject", "Betreff: {value}"),
    ("mail.write.lead.to", "An: {value}"),
    ("mail.write.lead.cc", "Cc: {value}"),
    (
        "mail.write.missing",
        "{n} Anhänge sind nicht heruntergeladen und werden daher nicht weitergeleitet",
    ),
    (
        "mail.write.headers_only",
        "Von dieser Nachricht sind nur die Kopfzeilen gespeichert, daher wird ihr Text nicht zitiert",
    ),
    (
        "mail.write.sent_later",
        "Im Postausgang. Spätere Änderungen sind nicht darin; sie sind weiter hier",
    ),
    (
        "mail.write.wait",
        "Warten Sie, bis die Nachricht im Postausgang ist",
    ),
    ("mail.write.unnamed", "Unbenannte Datei"),
    (
        "mail.write.reading",
        "{n} Dateien werden gelesen; Senden wartet darauf",
    ),
    (
        "mail.write.no_account",
        "Fügen Sie vor dem Schreiben ein Konto hinzu",
    ),
    (
        "mail.write.link",
        "Dieser E-Mail-Link lässt sich nicht öffnen: {error}",
    ),
    (
        "mail.write.unread",
        "Die Nachricht konnte nicht begonnen werden: {error}",
    ),
    (
        "mail.write.unopened",
        "Das Nachrichtenfenster wurde nicht geöffnet: {error}",
    ),
    (
        "mail.write.attach_failed",
        "Eine Datei wurde nicht angehängt: {error}",
    ),
    ("mail.write.discard.title", "Diesen Entwurf löschen?"),
    (
        "mail.write.discard.message",
        "Was Sie geschrieben haben, wird gelöscht, hier und im Ordner „Entwürfe“ des Servers.",
    ),
    ("mail.write.discard.go", "Löschen"),
    ("mail.identity.name", "Absendername"),
    ("mail.identity.save", "Name und Signatur speichern"),
    ("mail.identity.saved", "Name und Signatur gespeichert"),
    (
        "mail.identity.unsaved",
        "Name und Signatur wurden nicht gespeichert: {error}",
    ),
    (
        "mail.identity.unread",
        "Name und Signatur konnten nicht gelesen werden: {error}",
    ),
];
