//! German document shell messages.

pub(super) const DE: &[(&str, &str)] = &[
    (
        "office.move.busy",
        "Dieser Tab erledigt noch den letzten Schritt. Versuchen Sie es gleich noch einmal.",
    ),
    ("office.tab.new_window", "In neuem Fenster öffnen"),
    (
        "office.move.loading",
        "Dieser Tab lädt noch. Verschieben Sie ihn, sobald er offen ist.",
    ),
    (
        "office.move.saving",
        "Dieser Tab wird gespeichert. Verschieben Sie ihn nach dem Speichern.",
    ),
    (
        "office.move.dialog",
        "Dieser Tab wartet auf eine Antwort. Antworten Sie, dann verschieben Sie ihn.",
    ),
    (
        "office.move.failed",
        "Kein neues Fenster ging auf; der Tab bleibt hier: {error}",
    ),
    ("office.cancel", "Abbrechen"),
    ("office.conflict.copy", "Kopie speichern…"),
    (
        "office.conflict.detail",
        "Wählen Sie, welche Version erhalten bleibt.",
    ),
    ("office.conflict.keep", "Meine behalten"),
    ("office.conflict.reload", "Vom Datenträger neu laden"),
    (
        "office.conflict.title",
        "{name} wurde auf dem Datenträger geändert",
    ),
    (
        "office.error.conflict",
        "{name} wurde auf dem Datenträger geändert; das Speichern wurde angehalten",
    ),
    (
        "office.error.convert",
        "Eine Konvertierung schreibt eine neue Datei; wählen Sie einen anderen Namen",
    ),
    (
        "office.error.changed",
        "Das Dokument hat sich inzwischen geändert; versuchen Sie es erneut",
    ),
    ("office.print.failed", "Drucken fehlgeschlagen: {error}"),
    ("office.print.preview", "Druckvorschau"),
    (
        "office.link.refused",
        "Ely öffnet diese Art von Link nicht.",
    ),
    (
        "office.link.malformed",
        "Die Adresse dieses Links ist fehlerhaft, daher kann Ely ihn nicht öffnen.",
    ),
    ("office.link.open.title", "„{name}“ öffnen?"),
    (
        "office.link.open.detail",
        "Diese Datei wird in der Standard-App Ihres Systems geöffnet. Öffnen Sie nur Dateien, denen Sie vertrauen.",
    ),
    ("office.link.open.open", "Öffnen"),
    (
        "office.link.missing",
        "„{name}“ befindet sich nicht auf diesem Computer. Die Datei wurde möglicherweise verschoben oder nicht mit dem Dokument gesendet.",
    ),
    (
        "office.link.program",
        "Ely öffnet keine Programme, Skripte oder Verknüpfungen über Links in Dokumenten.",
    ),
    (
        "office.link.elsewhere",
        "Dieser Link verweist auf einen anderen Computer oder eine Netzwerkfreigabe; Ely öffnet nur Dateien auf diesem Computer.",
    ),
    (
        "office.link.unreadable",
        "Ely kann „{name}“ nicht lesen. Prüfen Sie die Berechtigungen oder den Dateinamen.",
    ),
    (
        "office.link.failed",
        "Das System konnte „{name}“ nicht öffnen. Möglicherweise ist keine App für diesen Dateityp festgelegt.",
    ),
    (
        "office.error.dialog",
        "Die Engine hat einen Dialog geöffnet, den Ely geschlossen hat: {title}",
    ),
    (
        "office.error.dialog_said",
        "Die Engine hat einen Dialog geöffnet, den Ely geschlossen hat: {title}. Er lautete: {body}",
    ),
    (
        "office.recovery.failed",
        "Eine Wiederherstellungskopie wurde nicht geschrieben: {error}",
    ),
    (
        "office.recovery.too_big",
        "{name} ist größer als sein Wiederherstellungsspeicher von {limit} MB und erhält daher keine neuen Wiederherstellungspunkte. Speichern Sie es kleiner oder vergrößern Sie den Speicher unter Einstellungen › Speicher. Letzter Wiederherstellungspunkt: {at}.",
    ),
    (
        "office.recovery.off",
        "Wiederherstellungskopien sind in dieser Sitzung aus: {error}",
    ),
    (
        "office.recovery.lost",
        "{name} konnte nicht wiederhergestellt werden: {error}",
    ),
    (
        "office.recovery.back",
        "{name}: Der nicht gespeicherte Inhalt von {at} ist zurück; Cursor und Rückgängig-Verlauf nicht",
    ),
    (
        "office.recovery.index",
        "Die Wiederherstellungspunkte lassen sich nicht auflisten, ein Absturz kann sie daher verlieren: {error}",
    ),
    (
        "office.stopped",
        "Die Dokument-Engine wurde beendet ({why}). Letzter Wiederherstellungspunkt: {at}.",
    ),
    (
        "office.stopped.held",
        "ein geschlossenes Dokument hielt sie besetzt",
    ),
    ("office.stopped.never", "noch keiner"),
    ("office.stopped.reopen", "Dokumente wieder öffnen"),
    ("office.stopped.title", "Die Dokument-Engine wurde beendet"),
    (
        "office.risk.title",
        "Überschreiben von {name} kann Inhalte verlieren",
    ),
    ("office.risk.copy", "Kopie speichern…"),
    (
        "office.risk.show",
        "Was beim Speichern verloren gehen kann…",
    ),
    (
        "office.risk.none",
        "Beim Speichern über {name} geht nichts verloren.",
    ),
    (
        "office.stopped.lost",
        "Nicht wieder geöffnet: {names}. Für ihre nicht gespeicherten Änderungen gab es keinen Wiederherstellungspunkt.",
    ),
    ("office.error.engine", "{error}"),
    ("office.find.replaced", "{n} Treffer ersetzt"),
    ("office.find.replaced.one", "1 Treffer ersetzt"),
    ("office.find.replaced_none", "Nichts zu ersetzen"),
    ("office.error.format", "Speichern unter schreibt .{formats}"),
    ("office.error.open", "{name} wurde nicht geöffnet: {error}"),
    (
        "office.error.not_package",
        "es ist keine echte .{ext}-Datei; ihr Inhalt hat ein anderes Format, etwa reinen Text",
    ),
    (
        "office.error.damaged",
        "die Datei ist beschädigt; holen Sie eine neue Kopie beim Absender oder speichern Sie sie erneut in dem Programm, das sie erstellt hat",
    ),
    (
        "office.error.password_unkept",
        "dieses Kennwort enthält Zeichenfolgen, mit denen Ely nicht speichern kann (etwa „,Password=“); ändern Sie das Kennwort in dem Programm, das es gesetzt hat, und öffnen Sie die Datei erneut",
    ),
    (
        "office.error.panel",
        "Die Dateiauswahl ist fehlgeschlagen: {error}",
    ),
    (
        "office.error.save",
        "{name} wurde nicht gespeichert: {error}",
    ),
    (
        "office.save.folder",
        "in den Ordner {folder} kann nicht geschrieben werden; mit „Speichern unter…“ woanders speichern",
    ),
    (
        "office.save.root",
        "in den obersten Ordner des Laufwerks kann nicht geschrieben werden; mit „Speichern unter…“ woanders speichern",
    ),
    (
        "office.save.denied",
        "die Datei kann nicht geschrieben werden (sie ist vielleicht schreibgeschützt oder in einem anderen Programm geöffnet); mit „Speichern unter…“ woanders speichern",
    ),
    (
        "office.save.full",
        "der Datenträger ist voll; Platz schaffen oder mit „Speichern unter…“ woanders speichern",
    ),
    (
        "office.save.other",
        "das System hat das Schreiben verweigert; mit „Speichern unter…“ woanders speichern",
    ),
    (
        "office.save.engine",
        "das Dokumentmodul konnte es nicht schreiben; mit „Speichern unter…“ woanders speichern",
    ),
    (
        "office.gone",
        "{name} wurde verschoben oder gelöscht; wählen Sie, wo es gespeichert werden soll",
    ),
    (
        "office.error.taken",
        "{name} ist in einem anderen Tab geöffnet",
    ),
    ("office.loading", "{name} wird geöffnet…"),
    ("office.locked.empty", "Geben Sie das Passwort ein."),
    ("office.locked.label", "Passwort"),
    ("office.locked.open", "Öffnen"),
    ("office.locked.title", "{name} ist gesperrt"),
    (
        "office.locked.wrong",
        "Dieses Passwort hat es nicht geöffnet. Passwort",
    ),
    (
        "office.risk",
        "{name} enthält Makros. Ely führt keine aus; Speichern unter schreibt eine {formats}-Kopie.",
    ),
    ("office.state.dirty", "Bearbeitet"),
    ("office.state.external", "Auf dem Datenträger geändert"),
    ("office.state.failed", "Speichern fehlgeschlagen"),
    ("office.state.risk", "Risikomodus"),
    ("office.state.signed", "Signiert"),
    ("office.state.repaired", "Reparierte Kopie"),
    ("office.state.sections", "Hat Abschnitte"),
    ("office.state.sealed", "Abschnitte ungeprüft"),
    (
        "office.sealed",
        "{name} ist verschlüsselt, daher kann Ely nicht sehen, ob es Folienabschnitte enthält, die Ely nicht erhalten kann. Speichern unter schreibt eine {formats}-Kopie; das Original bleibt unverändert.",
    ),
    (
        "office.sections",
        "{name} hat Folienabschnitte, die Ely nicht erhalten kann. Speichern unter schreibt eine {formats}-Kopie ohne sie; das Original behält seine Abschnitte.",
    ),
    (
        "office.links.saved",
        "{name} ist mit anderen Dateien verknüpft. Es zeigt deren Inhalt zu dem Zeitpunkt, als {name} gespeichert wurde.",
    ),
    (
        "office.links.missing",
        "{name} ist mit anderen Dateien verknüpft. Es zeigt deren Inhalt zu dem Zeitpunkt, als {name} gespeichert wurde. Nicht gefunden: {sources}",
    ),
    (
        "office.links.failed",
        "Einige Verknüpfungen in {name} wurden nicht aktualisiert: {sources}",
    ),
    (
        "office.links.changed",
        "Eine verknüpfte Datei wurde nach der letzten Aktualisierung geändert: {sources}",
    ),
    ("office.links.update", "Verknüpfungen aktualisieren"),
    ("office.state.unlinked", "Verknüpfungen nicht erhalten"),
    (
        "office.unlinked",
        "{name} verknüpft Objekte, die Ely nur als Bilder erhalten kann. Speichern unter schreibt eine {formats}-Kopie mit Bildern an ihrer Stelle; das Original behält seine Verknüpfungen.",
    ),
    ("office.state.unkept", "Verknüpfter Bereich nicht erhalten"),
    ("office.state.unchecked", "Datei ungeprüft"),
    (
        "office.unkept",
        "{name} hat am Rand einer Tabellenzelle einen verknüpften Bereich, den eine Word-Datei nur als Text erhalten kann. Speichern unter schreibt eine {formats}-Kopie; das Original behält seine Verknüpfung.",
    ),
    (
        "office.unchecked",
        "Ely konnte das Paket von {name} nicht prüfen und kann daher nicht feststellen, ob es Makros oder Folienabschnitte enthält, die Ely nicht erhalten kann. Speichern unter schreibt eine {formats}-Kopie; das Original bleibt unverändert.",
    ),
    (
        "office.links.unwatched",
        "Ely kann die mit {name} verknüpften Dateien nicht überwachen und meldet daher keine Änderungen: {why}",
    ),
    (
        "office.repaired",
        "{name} ist beschädigt. Ely hat eine reparierte Kopie geöffnet; Speichern unter schreibt sie in eine neue Datei, und das beschädigte Original bleibt unverändert.",
    ),
    (
        "office.signed",
        "{name} ist signiert. Eine Bearbeitung macht die Signaturen ungültig, daher schreibt Speichern unter eine unsignierte Kopie; die signierte Datei bleibt unverändert.",
    ),
    ("office.state.saved", "Gespeichert"),
    ("office.state.saving", "Wird gespeichert…"),
    (
        "office.unsaved.detail",
        "Wenn Sie ohne Speichern schließen, gehen die Änderungen verloren.",
    ),
    ("office.unsaved.discard", "Nicht speichern"),
    ("office.unsaved.save", "Speichern"),
    ("office.unsaved.title", "Änderungen an {name} speichern?"),
    ("office.untitled", "Unbenannt {n}"),
    ("office.props.automatic", "Automatisch"),
    ("office.props.mixed", "Gemischt"),
    ("office.props.custom", "Eigene Farbe"),
    ("office.props.apply", "Übernehmen"),
    ("office.props.disabled_named", "{action}: {why}"),
    ("office.view.text", "Dokument"),
    ("office.view.sheet", "Tabellendokument"),
    ("office.view.deck", "Präsentation"),
    ("office.chart.insert_title", "Diagramm einfügen"),
    ("office.chart.edit_title", "Diagramm bearbeiten"),
    ("office.chart.kind", "Typ"),
    ("office.chart.column", "Säulendiagramm"),
    ("office.chart.bar", "Balkendiagramm"),
    ("office.chart.line", "Liniendiagramm"),
    ("office.chart.scatter", "XY (Streudiagramm)"),
    ("office.chart.pie", "Kreisdiagramm"),
    ("office.chart.other", "Andere"),
    ("office.chart.heading", "Titel"),
    ("office.chart.legend", "Legende"),
    ("office.chart.x", "Titel der X-Achse"),
    ("office.chart.y", "Titel der Y-Achse"),
    ("office.chart.go", "Einfügen"),
    ("office.chart.apply", "Übernehmen"),
    ("office.undo", "Rückgängig"),
    ("office.redo", "Wiederherstellen"),
    ("office.why.undo", "Nichts rückgängig zu machen"),
    ("office.why.redo", "Nichts wiederherzustellen"),
    ("office.zoom.in", "Vergrößern"),
    ("office.zoom.out", "Verkleinern"),
    ("office.zoom.actual", "Tatsächliche Größe"),
    ("office.zoom.fit", "An Folie anpassen"),
    (
        "office.error.utf32",
        "das Paket enthält UTF-32-XML, das nicht gelesen wird",
    ),
    (
        "office.error.zip_method",
        "{name} im Paket verwendet die ZIP-Methode {method}, die nicht gelesen wird",
    ),
    ("office.start.home", "Start"),
    ("office.start.new", "Neu"),
    ("office.start.open", "Öffnen…"),
    ("office.start.failed.dismiss", "Schließen"),
    ("office.start.recent", "Zuletzt verwendet"),
    ("office.start.recent.none", "Noch nichts geöffnet"),
    ("office.start.recent.clear", "Kürzliche Dateien löschen"),
    (
        "office.start.recent.remove",
        "Aus „Zuletzt verwendet“ entfernen",
    ),
    ("office.start.more_templates", "Weitere Vorlagen…"),
    ("office.error.recent", "Zuletzt verwendete Dateien: {error}"),
    (
        "office.error.recent_gone",
        "{name} konnte nicht geöffnet werden und wurde aus „Zuletzt verwendet“ entfernt: {error}",
    ),
];
