//! German stages a mail server can stall in.

pub(super) const DE: &[(&str, &str)] = &[
    (
        "mail.error.timeout_tls",
        "keine Antwort beim Aufbau einer sicheren Verbindung. Über einen Proxy erreicht der Proxy diesen Server vielleicht nicht: Versuchen Sie einen anderen Weg oder schalten Sie den Proxy aus",
    ),
    ("mail.stage.connecting", "Verbinden"),
    ("mail.stage.proxy", "Verbinden über den Proxy"),
    (
        "mail.stage.greeting_wait",
        "Warten auf die Begrüßung des Servers",
    ),
    ("mail.stage.tls", "Aufbauen einer sicheren Verbindung"),
    (
        "mail.error.closed",
        "die Verbindung wurde beim {detail} geschlossen, bevor der Server geantwortet hat. Über einen Proxy kann der Proxy den Port dieses Servers blockieren: Versuchen Sie eine andere Route oder schalten Sie den Proxy aus",
    ),
    ("mail.stage.greeting", "Begrüßen des Servers"),
    ("mail.stage.login", "Anmelden"),
    ("mail.stage.logout", "Abmelden"),
    ("mail.stage.mailboxes", "Auflisten der Postfächer"),
    ("mail.stage.capabilities", "Lesen der Serverfunktionen"),
    (
        "mail.stage.identify",
        "Nennen des Programms gegenüber dem Server",
    ),
    ("mail.stage.open", "Öffnen des Postfachs"),
    ("mail.stage.open_drafts", "Öffnen des Ordners „Entwürfe“"),
    ("mail.stage.open_change", "Öffnen des Postfachs zum Ändern"),
    ("mail.stage.search_date", "Suchen nach Datum"),
    (
        "mail.stage.find_moved",
        "Finden einer verschobenen Nachricht",
    ),
    ("mail.stage.flags", "Lesen der Markierungen"),
    ("mail.stage.headers", "Abrufen der Kopfzeilen"),
    ("mail.stage.messages", "Abrufen der Nachrichten"),
    ("mail.stage.structures", "Lesen der Nachrichtenstruktur"),
    ("mail.stage.text", "Abrufen des Nachrichtentexts"),
    ("mail.stage.check", "Prüfen der Nachrichten"),
    ("mail.stage.change_flags", "Ändern der Markierungen"),
    ("mail.stage.move", "Verschieben der Nachrichten"),
    ("mail.stage.remove", "Entfernen der Nachrichten"),
    ("mail.stage.mark_draft", "Markieren des alten Entwurfs"),
    ("mail.stage.remove_draft", "Entfernen des alten Entwurfs"),
    ("mail.stage.save_draft", "Speichern des Entwurfs"),
    ("mail.stage.save_sent", "Speichern der gesendeten Kopie"),
    ("mail.stage.send", "Senden"),
    (
        "mail.stage.accept",
        "Warten auf die Annahme durch den Server",
    ),
    ("mail.stage.list", "Auflisten der Nachrichten"),
    ("mail.stage.fetch_one", "Abrufen der Nachricht"),
    ("mail.stage.delete_one", "Löschen der Nachricht"),
    (
        "mail.error.trust",
        "Die Bildeinstellung des Absenders wurde nicht gespeichert: {error}",
    ),
    ("mail.error.connect", "keine Verbindung möglich ({detail})"),
    (
        "mail.error.tls_failed",
        "die sichere Verbindung ist fehlgeschlagen ({detail})",
    ),
    (
        "mail.error.rejected",
        "der Server hat die Anmeldung abgelehnt: {detail}",
    ),
    (
        "mail.error.outlook_held",
        "Outlook hat die Anmeldung angenommen, das Postfach aber nicht geöffnet ({detail}). Öffnen Sie auf outlook.live.com „Einstellungen“, „E-Mail“, „Weiterleitung und IMAP“ und schalten Sie „Geräten und Apps die Verwendung von IMAP gestatten“ ein. Ist es eingeschaltet, öffnen Sie account.live.com/activity, suchen Sie diese Anmeldung unter „Letzte Aktivität“, wählen Sie „Das war ich“ und versuchen Sie es erneut. Schlägt es weiter fehl, fragen Sie den Microsoft-Support",
    ),
    (
        "mail.error.outlook_smtp_disabled",
        "Microsoft hat die SMTP-Anmeldung für dieses Postfach abgeschaltet ({detail}). Ein privates Outlook.com-Konto hat keinen Schalter, um sie wieder einzuschalten, daher kann ElyMail darüber nicht senden",
    ),
    ("mail.error.server", "der Server hat abgelehnt: {detail}"),
    (
        "mail.error.protocol",
        "die Antwort des Servers ist nicht lesbar: {detail}",
    ),
    ("mail.error.timeout", "keine Antwort beim {detail}"),
    (
        "mail.error.vault",
        "der Anmeldedatenspeicher des Systems ist fehlgeschlagen: {detail}",
    ),
    (
        "mail.error.no_secret",
        "kein gespeichertes Passwort oder Token für dieses Konto; bitte in den Kontoeinstellungen erneut eingeben oder anmelden",
    ),
    (
        "mail.error.local",
        "die auf diesem Computer gespeicherte Post ließ sich nicht lesen oder schreiben: {detail}",
    ),
    (
        "mail.error.sign_in",
        "die Anmeldung wurde nicht abgeschlossen: {detail}",
    ),
    (
        "mail.error.sign_in_again",
        "die Anmeldung ist abgelaufen; bitte erneut anmelden: {detail}",
    ),
    (
        "mail.error.token.status",
        "der Anmeldedienst hat {status} zurückgegeben, und die Antwort ist nicht lesbar",
    ),
    (
        "mail.error.token.unreachable",
        "keine Verbindung zum Anmeldedienst ({detail})",
    ),
    (
        "mail.error.token.unreadable",
        "die Antwort des Anmeldedienstes ist nicht lesbar ({detail})",
    ),
    (
        "mail.error.token.stopped",
        "die Anmeldeanfrage ist unerwartet abgebrochen ({detail})",
    ),
    (
        "mail.error.token.id_token",
        "die Identität vom Anmeldedienst ist nicht lesbar",
    ),
    (
        "mail.error.proxy.not_text",
        "{from} ist kein Text und kann nicht gelesen werden",
    ),
    (
        "mail.error.proxy.port",
        "der Port von {address} in {from} liegt außerhalb des Bereichs",
    ),
    (
        "mail.error.proxy.unparsed",
        "{address} in {from} konnte nicht gelesen werden: {detail}",
    ),
    (
        "mail.error.proxy.escaped",
        "{address} in {from} hat einen maskierten Namen oder ein Passwort; ohne Maskierung angeben",
    ),
    (
        "mail.error.proxy.no_proxy",
        "{from} ist an, nennt aber keinen Proxy-Host oder Port",
    ),
    (
        "mail.error.proxy.unread",
        "die Proxy-Einstellung {from} konnte nicht gelesen werden: {detail}",
    ),
    (
        "mail.error.proxy.host",
        "{host} ist kein gültiger Hostname, daher ist unklar, ob er den Proxy umgeht: {detail}",
    ),
    (
        "mail.error.proxy.unsupported",
        "{kind}-Proxys nicht unterstützt; nur HTTP, HTTPS, SOCKS4, SOCKS4A, SOCKS5 und SOCKS5h",
    ),
    (
        "mail.error.proxy.no_address",
        "{host} hat keine Adresse, die ein {kind}-Proxy tragen kann",
    ),
    (
        "mail.error.proxy.refused",
        "der Proxy hat den Mailserver abgelehnt: {said}",
    ),
    (
        "mail.error.proxy.password",
        "der Proxy hat Benutzername oder Passwort abgelehnt",
    ),
    (
        "mail.error.proxy.garbled",
        "die Antwort des Proxys konnte nicht gelesen werden",
    ),
    (
        "mail.error.proxy.too_long",
        "der Server- oder Proxy-Anmeldename ist länger als 255 Bytes; SOCKS nimmt ihn nicht an",
    ),
    (
        "mail.error.too_large",
        "die Nachricht ist {size}; der Server nimmt höchstens {limit} an",
    ),
    (
        "mail.error.no_8bit",
        "der Nachrichtentext enthält Bytes, die der Server nicht annimmt",
    ),
    (
        "mail.error.no_utf8",
        "eine Adresse oder Kopfzeile enthält Zeichen, die der Server nicht annimmt",
    ),
    (
        "mail.error.no_xoauth2",
        "der Server bietet die Anmeldung dieses Kontos nicht an",
    ),
    (
        "mail.error.no_login",
        "keine Anmeldung des Servers akzeptiert dieses Konto",
    ),
    (
        "mail.error.unsupported",
        "der Server unterstützt {name} nicht",
    ),
    (
        "mail.error.not_address",
        "keine gültige E-Mail-Adresse ({address})",
    ),
    (
        "mail.error.unavailable.microsoft",
        "die Microsoft-Anmeldung ist in diesem Build nicht enthalten: ohne Client-ID gebaut",
    ),
    (
        "mail.error.account_gone",
        "das sendende Konto wurde aus ElyMail entfernt",
    ),
    (
        "mail.error.task_broke",
        "die Sendeaufgabe ist unerwartet abgebrochen; die Nachricht kann gesendet worden sein oder nicht: {detail}",
    ),
    (
        "mail.error.internal",
        "ein interner ElyMail-Fehler, nicht der Server; bitte melden: {detail}",
    ),
    (
        "mail.error.earlier",
        "ein älterer Eintrag, nur im ursprünglichen Wortlaut: {detail}",
    ),
    (
        "mail.error.tls",
        "Sichere Verbindungen sind nicht verfügbar: {error}",
    ),
    (
        "mail.error.store",
        "Der E-Mail-Speicher ist nicht geöffnet: {error}",
    ),
];
