# Die Menüleiste. Schlüssel heißen `Bereich-Ding`; ein angehängtes `_hint` ist Hilfetext, keine Beschriftung.

menu-outline = Gliederung
menu-sidebar_hint = Seitenleiste ({ $shortcut })
menu-file = Datei
menu-file-new = Neu
menu-file-rename = Diesen Tab umbenennen…
menu-file-open = Datei öffnen…
menu-file-open_folder = Ordner öffnen…
menu-file-open_settings = Einstellungsdatei öffnen…
menu-file-recent = Zuletzt geöffnet
menu-file-save = Speichern
menu-file-save_as = Speichern unter…
menu-file-close_tab = Tab schließen
menu-file-quit = Beenden
menu-edit = Bearbeiten
menu-edit-undo = Rückgängig
menu-edit-redo = Wiederholen
menu-edit-select_all = Alles auswählen
menu-edit-find = Suchen / Ersetzen
menu-edit-goto = Gehe zu Zeile
menu-view = Ansicht
menu-help_hint = Tastenkürzel (F1)

view-language = Anzeigesprache
view-language-auto = Systemeinstellung folgen

notices-title = { $count ->
    [one] Meldungsverlauf · { $count } Meldung
   *[other] Meldungsverlauf · { $count } Meldungen
}

status-ready = Bereit
status-rows =
    { $total ->
        [one] { $total } Zeile
       *[other] { $total } Zeilen
    }
status-items =
    { $count ->
        [one] { $count } Eintrag
       *[other] { $count } Einträge
    }
status-wrap-index = Umbruchindex { $percent }%
status-search = Suche { $percent }%
status-index = Indexiere { $percent }%
status-unsaved = Nicht gespeichert
status-read-only = Schreibgeschützt
status-large-file = Große Datei
status-tabs =
    { $count ->
        [one] { $count } Tab
       *[other] { $count } Tabs
    }
status-rtl = RTL
status-disk = Auf Datenträger { $disk } B
status-load = Ganzes laden { $mb } MB · { $pct }%
status-needs-crlf = Zeilenenden: CRLF (beim Speichern übernommen)
status-needs-lf = Zeilenenden: LF (beim Speichern übernommen)
status-read-only-window = Schreibgeschützte Ansicht: nur das Geladene bleibt erhalten
status-config = Konfiguration: { $name }
page-archive = Archiv
page-binary = Binär
page-text = Text
empty-title = Eine Datei oder einen Ordner öffnen
empty-subtitle = Arbeitsplatz für reinen Text · Ansicht oder Bearbeitung, jederzeit wechselbar
empty-open-file = Datei öffnen…
empty-open-folder = Ordner öffnen…
empty-pick-left = Links eine Datei wählen

# Das Schriftfenster und die Schriftauswahl.
font-sheet-title = Schriftart
font-none = (keine gewählt)
font-choose = Schriftart wählen…
font-sheet-count = Schriftart wählen · { $count } verfügbar
font-search = Schriftnamen suchen
font-none-available = Keine Schriftarten verfügbar
font-not-installed = { $name } ist hier nicht installiert
font-picked-none = keine gewählt
font-sample = Aa 0123 Muster

# Die Karte „Gehe zu Zeile“ und die Zeile bei Konflikt mit dem Datenträger.
goto-title = Gehe zu Zeile
goto-line = Zeile
goto-go = Gehe zu
goto-bad = Eine Zeilennummer über 0 eingeben
goto-jumped = Zu Zeile { $line } gesprungen
goto-jumped-renderer = Zu Zeile { $line } gesprungen (vom Renderer erledigt)
goto-jumped-unsupported = Zeile { $line }: dieser Renderer findet keine Zeilen
conflict-title = { $name } wurde auf dem Datenträger geändert; dieser Tab hat ungespeicherte Änderungen
conflict-keep = Meine Fassung behalten
conflict-reload = Vom Datenträger neu laden
conflict-reloaded = Die Fassung auf dem Datenträger neu geladen

# Die Suchleiste.
find-browser = Im Browser suchen
find-count = { $at }/{ $total } · { $percent }%
find-collapse = Ersetzen ausblenden
find-expand = Ersetzen einblenden
find-what = Suchen nach
find-with = Ersetzen durch
find-replace = Ersetzen
find-replace-all = Alle ersetzen
find-previous = Zurück
find-next = Weiter
find-close = Schließen
find-regex = Regulärer Ausdruck
find-regex-hint = Das Eingetippte als .* -Muster lesen
find-whole-word = Nur ganzes Wort
find-case = Groß-/Kleinschreibung beachten

# Die Übersicht der Tastenkürzel. Die Schlüssel darin sind Katalogschlüssel, die Tabelle kann nicht abdriften.
shortcut-sec-file = Datei
shortcut-sec-edit = Bearbeiten
shortcut-sec-view = Ansicht
shortcut-sec-helix = Tasten (Belegung: Helix)
shortcut-open-file = Eine Datei öffnen
shortcut-open-by-name = Nach Namen öffnen
shortcut-new-untitled = Neuen unbenannten Tab anlegen
shortcut-save = Speichern
shortcut-close-tab = Tab schließen
shortcut-next-tab = Nächster Tab
shortcut-rename-tab = Diesen Tab umbenennen
shortcut-undo = Rückgängig
shortcut-redo = Wiederholen
shortcut-select-all = Alles auswählen
shortcut-indent = Einrücken / ausrücken
shortcut-find = Suchen
shortcut-find-replace = Suchen und ersetzen
shortcut-goto = Gehe zu Zeile
shortcut-toggle-mode = Ansicht / Bearbeitung
shortcut-sidebar = Seitenleiste
shortcut-zoom = Vergrößern / verkleinern
shortcut-zoom-reset = Tatsächliche Größe
shortcut-this-sheet = Dieses Fenster
# Schlüssel wie in der englischen Tabelle: `shortcut-escape`, `shortcut-counts` stehen unten
shortcut-hjkl = links runter hoch rechts (jeder Schritt erweitert die Auswahl)
shortcut-word-motion = zum nächsten / vorigen Wortanfang oder ans Wortende
shortcut-line-ends = Zeilenanfang / Zeilenende / erstes Nicht-Leerzeichen
shortcut-file-ends = Dateianfang / Dateiende / Zeile 12
shortcut-find-char = ein Zeichen in der Zeile suchen; wiederholen / rückwärts
shortcut-select-line = die ganze Zeile auswählen (dann löscht d sie)
shortcut-delete-yank = Auswahl löschen / ändern / kopieren
shortcut-visual-mode = Auswahlmodus: Bewegungen erweitern nur
shortcut-paste = hinter / vor der Auswahl einfügen
shortcut-insert = vor / hinter der Auswahl, am Zeilenanfang / -ende einfügen
shortcut-open-line = eine neue Zeile darunter / darüber einfügen
shortcut-undo-redo = rückgängig / wiederholen
shortcut-select-all-keys = alles auswählen
shortcut-escape = zurück in den normalen Modus (Auswahl von einem Zeichen)
shortcut-counts = eine Zahl ist eine Wiederholung oder eine Zeilennummer

# Das Ansichtsfenster.
view-font = Schriftart
view-size = Größe
view-brightness = Seitenhelligkeit
view-outline = Symbole
view-settings-outline = Einstellungsübersicht
view-history = Meldungsverlauf
view-language-services = Sprachdienste
view-wrap = Zeilenumbruch
view-fold = Diesen Block falten / entfalten
view-unfold-all = Alles entfalten
view-large-file = Große Dateien ganz laden
view-theme = Design
view-theme-system = Systemeinstellung folgen
view-keymode = Tastenbelegung
view-keymode-normal = Gewöhnlich
view-keymode-helix-hint = Tasten: Helix (i fügt ein, Esc führt zurück)
view-keymode-normal-hint = Tasten: gewöhnlich
view-on-top = Immer im Vordergrund

# Der Meldungsverlauf.
notice-clear = Leeren
notice-empty = Noch keine Meldungen
notice-copied = Meldung kopiert
notice-copied-path = Dateiadresse kopiert
notice-copy-one = Diese Meldung kopieren
notice-level-error = Fehler
notice-level-info = Hinweis
notice-ago-now = gerade eben
notice-ago-seconds = { $count ->
    [one] vor { $count } Sekunde
   *[other] vor { $count } Sekunden
}
notice-ago-minutes = { $count ->
    [one] vor { $count } Minute
   *[other] vor { $count } Minuten
}
notice-ago-hours = { $count ->
    [one] vor { $count } Stunde
   *[other] vor { $count } Stunden
}
status-read-only-size =
    { $readonly } · { $large } ({ $mb } MB)

# Im ganzen Ordner ersetzen.
replace-with = Ersetzen durch
replace-all = Alle ersetzen
replace-all-hint = Jeden Treffer durch den Text oben ersetzen; es wird nichts geraten
replace-bad-query = Fehlerhaftes Suchmuster: { $error }
replace-nothing = Nichts zu ersetzen
replace-nothing-skipped = { $files ->
    [one] Eine Datei wurde übersprungen; nichts mehr zu ersetzen
   *[other] { $files } Dateien wurden übersprungen; nichts mehr zu ersetzen
}
replace-skipped-file = { $name } ({ $reason })
replace-dialog-title = Alle ersetzen
replace-summary = { $files ->
    [one] { $places } Treffer von „{ $query }“ in einer Datei werden zu „{ $with }“
   *[other] { $places } Treffer von „{ $query }“ in { $files } Dateien werden zu „{ $with }“
}
replace-per-file = · { $name }: { $count ->
    [one] { $count } Treffer
   *[other] { $count } Treffer
}
replace-more-files = { $files ->
    [one] …und eine weitere Datei
   *[other] …und { $files } weitere Dateien
}
replace-over-limit = Mehr als 200 Dateien passen; nur die ersten 200 werden geändert
replace-skipped-line = { $line } übersprungen
replace-irreversible = Das lässt sich nicht als Ganzes zurücknehmen; geöffnete Dateien mit ungespeicherten Änderungen wurden übersprungen
replace-go = Ersetzen
replace-cancel = Abbrechen
replace-done = { $files ->
    [one] Eine Datei ersetzt
   *[other] { $files } Dateien ersetzt
}
replace-failed = { $files ->
    [one] Eine Datei ließ sich nicht schreiben: { $name }: { $reason }
   *[other] { $files } Dateien ließen sich nicht schreiben; die erste ist { $name }: { $reason }
}

# Designs und Syntaxpakete.
pack-bad-json = Kein gültiges JSON: { $error }
pack-not-object = Die oberste Ebene des Pakets muss ein Objekt sein
pack-needs-name = Das Paket braucht einen Namen
pack-field-object = „{ $field }“ muss ein Objekt sein
pack-field-text = „{ $field }.{ $file }“ muss Text sein
pack-unreadable = Das Paket lässt sich nicht lesen: { $error }
pack-no-root = Der Ort der Einstellungen ist nicht zu finden
pack-shipped = „{ $file }“ gehört zum Programm; ein Paket darf sie nicht überschreiben
pack-cannot-create = „{ $folder }“ lässt sich nicht anlegen: { $error }
pack-cannot-write = „{ $file }“ lässt sich nicht schreiben: { $error }
pack-cannot-record = Das Paket lässt sich nicht erfassen: { $error }
pack-imported = { $name } eingelesen: { $presets ->
    [one] { $presets } Voreinstellung
   *[other] { $presets } Voreinstellungen
}, { $syntaxes ->
    [one] { $syntaxes } Syntax
   *[other] { $syntaxes } Syntaxen
}
pack-missing = Kein solches Paket: { $name }
pack-cannot-write-to = „{ $path }“ lässt sich nicht schreiben: { $error }
pack-cannot-delete = Das Paket lässt sich nicht löschen: { $error }

# Werkzeugleiste für Markdown.
md-link = Link
md-link-hint = Die Auswahl zu einem Link machen (Strg+K)
md-body = Fließtext
md-heading = Überschrift { $level }
md-bullets = Aufzählung
md-numbered = Nummerierte Liste
md-task-toggle = Aufgabe umschalten
md-link-menu = Link…
md-table = Tabelle
md-insert-table = Eine Tabelle { $rows } × { $cols } einfügen
md-table-size = Tabelle { $rows } × { $cols }
md-row-below = Darunter eine Zeile einfügen
md-row-remove = Diese Zeile löschen
md-col-left = Links eine Spalte einfügen
md-col-remove = Diese Spalte löschen
md-align-left = Linksbündig
md-align-center = Zentriert
md-align-right = Rechtsbündig
md-reflow = Die Seite neu aus dem setzen, was in der Datei steht

# Kontextmenü im Text.
menu-undo = Rückgängig
menu-redo = Wiederholen
menu-copy = Kopieren
menu-cut = Ausschneiden
menu-paste = Einfügen
menu-select-all = Alles auswählen
menu-fold-block = Diesen Block falten
menu-unfold-all = Alles entfalten
menu-save = Speichern
menu-close-tab = Tab schließen

# Helix-Tastenhinweise.
hx-file = Eine Datei öffnen…
hx-buffers = Puffer wechseln…
hx-yank = In die Zwischenablage kopieren
hx-paste = Aus der Zwischenablage einfügen
hx-close-list = Diese Liste schließen
hx-goto-start = An den Dateianfang
hx-goto-end = Ans Dateiende
hx-line-start = An den Zeilenanfang
hx-line-end = Ans Zeilenende
hx-first-nonspace = Zum ersten Nicht-Leerzeichen
hx-match = Zur passenden Klammer springen
hx-surround-add = Die Auswahl umschließen
hx-surround-remove = Das Umschließende entfernen
hx-surround-replace = Das Umschließende ersetzen
hx-select-inside = Innerhalb der Klammern auswählen
hx-select-around = Die Klammern mit auswählen

# Speichern.
save-not-text = Diese Datei ist kein Text; es gibt nichts zu speichern
save-not-loaded = Diese Datei ist noch nicht fertig geladen; speichern, sobald sie da ist
save-archive-member = Das ist ein Eintrag in einem Archiv und lässt sich nicht einzeln speichern
save-changed-on-disk = Die Datei wurde auf dem Datenträger geändert; erneut speichern überschreibt diese Änderung
save-done = { $path } gespeichert
save-settings-reloaded = Einstellungen neu geladen
save-failed = Speichern fehlgeschlagen: { $error }
save-untitled = Unbenannt
save-as-failed = Speichern unter fehlgeschlagen: { $error }

# Ungespeicherte Änderungen und schreibgeschützte Ansichten.
unsaved-title = Ungespeicherte Änderungen
unsaved-in-archive = in einem Archiv
unsaved-cost-window = { $count ->
    [one] Beim Schließen des Fensters geht die Änderung in einer Datei verloren.
   *[other] Beim Schließen des Fensters gehen die Änderungen in { $count } Dateien verloren.
}
unsaved-cost-tab = Beim Schließen dieses Tabs gehen seine Änderungen verloren.
unsaved-save-all = Alle speichern (S)
unsaved-save = Speichern (S)
unsaved-dont-save = Nicht speichern (D)
unsaved-cancel = Abbrechen (Esc)
readonly-refused = { $reason }: zum Bearbeiten links eine bearbeitbare Konfiguration wählen
readonly-big = Schreibgeschützt geöffnet, weil die Datei groß ist
readonly-forced = Große Datei zwangsweise schreibgeschützt
readonly-view = Diese Ansicht ist schreibgeschützt
readonly-big-chip = Große Datei ({ $megabytes } MB) schreibgeschützt geöffnet · rechts auf die Konfiguration klicken zum Bearbeiten

# Fenstertasten und Tabmenü.
win-close-app = Das Programm schließen (alle Tabs schließen)
win-maximize = Maximieren / wiederherstellen
win-minimize = Minimieren
tab-rename = Umbenennen
tab-copy-path = Dateiadresse kopieren
tab-path-hint = Rechtsklick zum Kopieren
tab-close = Schließen

# JSON, Bilder, die Moduszeile, Links und Zoom.
json-bad-at = Zeile { $line }, Spalte { $column }: { $reason }
json-more-hidden = …und { $hidden ->
    [one] ein weiterer Eintrag
   *[other] { $hidden } weitere Einträge
} nicht aufgeklappt
json-copy-path = Pfad kopieren
json-copy-value = Wert kopieren
pic-image = Bild
pic-caption = Beschriftung
pic-caption-hint = Was das Bild zeigt
pic-url = Adresse
pic-url-hint = Pfad oder Internetadresse des Bildes
dialog-replace = Ersetzen
dialog-insert = Einfügen
dialog-cancel = Abbrechen
strip-mode-normal = Normal
strip-mode-extend = Erweitern
strip-mode-insert = Einfügen
strip-mode-hint = Tasten: Helix, Modus { $name }. i fügt ein, Esc führt zurück; siehe Hilfe → Tastenkürzel
strip-crlf-hint = Klicken schaltet das Zeilenende um
strip-config-hint = Klicken, um die Konfiguration zu wählen
side-link = Link
side-text = Text
side-url = Adresse
side-url-hint = Link auf eine vorhandene Webseite
zoom-hint = Aktueller Zoom: 100 % heißt ein Bildpunkt je Punkt
zoom-out = Um ein Viertel verkleinern, bis auf 10 %
zoom-in = Um ein Viertel vergrößern, bis auf 400 %
zoom-fit = Tatsächliche Größe
zoom-fit-hint = Zurück auf 100 %: ein Bildpunkt je Punkt

# Hinweise zu Dateien, Sicherungen und Sitzungen.
notice-link-missing = Dieser Link zeigt auf eine Datei, die es nicht gibt: { $path }
notice-shortcut-missing = Die Verknüpfung zeigt auf einen Ort, den es nicht gibt: { $path }
notice-shortcut-unreadable = Der Ort dieser Verknüpfung lässt sich nicht lesen: { $path }
notice-folder-opened = Ordner geöffnet
notice-renamed = In { $name } umbenannt
notice-rename-failed = Umbenennen fehlgeschlagen: { $error }
notice-rename-exists = Die Zieldatei existiert bereits und wurde nicht überschrieben.
notice-restored-backup = { $path } aus der Absturzsicherung wiederhergestellt
notice-restored-buffers = { $count ->
    [one] Einen ungespeicherten Puffer wiederhergestellt
   *[other] { $count } ungespeicherte Puffer wiederhergestellt
}
tab-untitled = Unbenannt
tab-restored-buffer = Wiederhergestellter Puffer
tab-restored-origin = Wiederhergestellt: { $origin }
skip-dirty = ungespeicherte Änderungen
skip-unreadable = ließ sich nicht lesen
skip-not-text = kein Text
session-over-limit = { $over ->
    [one] ein Tab über dem Höchstwert von { $max }
   *[other] { $over } Tabs über dem Höchstwert von { $max }
}
session-missing-files = { $missing ->
    [one] die Datei eines Tabs ist fort
   *[other] die Dateien von { $missing } Tabs sind fort
}
session-some-lost = In der letzten Sitzung gingen { $count ->
    [one] ein Tab
   *[other] { $count } Tabs
} verloren: { $list }
list-sep = { ", " }

# Leisten, Suchleiste, Binärseite und der Hinweis auf Softwarezeichnung.
outline-close = Schließen
outline-contents = Inhalt
outline-title = Symbole · { $count ->
    [one] ein Eintrag
   *[other] { $count } Einträge
}
outline-empty = Diese Datei hat keine Deklarationen zum Auflisten
outline-line = Zeile { $line }
find-hint = Im Ordner suchen
find-scanning = { $count ->
    [one] 1 Treffer
   *[other] { $count } Treffer
} · suche…
find-none = Weder im Text noch in den Namen passt „{ $query }“
find-done = { $count ->
    [one] 1 Treffer
   *[other] { $count } Treffer
} · { $files ->
    [one] eine Datei
   *[other] { $files } Dateien
}
binary-title = Das sieht nach einer Binärdatei aus
binary-not-text = Die Bytes sind kein Text; hier gibt es nichts zu bearbeiten.
binary-hint = Die Bytes lassen sich hexadezimal ansehen, oder eine Konfiguration wählen, die sie darstellt.
binary-hex = Hex-Ansicht
binary-pick = Konfiguration wählen…
notice-no-settings-file = Dieser Rechner hat keine Einstellungsdatei zum Öffnen
notice-software-render = Kein brauchbarer Grafiktreiber; Zeichnen in Software mit WARP (langsam). --software oder renderer = software wählen

# Werkzeugbeschriftungen, Schnellöffnen, Ablegen, Ersetzen und die Zeile zur Tabellenform.
family-mono = Gleichbreit
family-serif = Serif
family-sans = Sans-Serif
family-custom = Systemschrift
tool-goto = Gehe zu Zeile
tool-find = Suchen
tool-wrap = Umbruch
quick-title = Schnell öffnen
quick-hint = Dateinamen tippen…
quick-none = Keine passende Datei · Esc schließt
quick-keys = ↑↓ wählen · Eingabe öffnet · Esc schließt
drop-one = Ablegen, um diese Datei zu öffnen
drop-many = Ablegen, um diese { $count } Dateien zu öffnen
drop-opened-one = Die abgelegte Datei geöffnet
drop-opened-many = { $count } abgelegte Dateien geöffnet
rename-hint = Neuen Dateinamen tippen und Eingabe drücken (Esc bricht ab)
notice-read-only-view = Schreibgeschützte Ansicht: zu einer Konfiguration wechseln, die bearbeiten kann
notice-no-zoom = Diese Konfiguration hat keinen Zoom zum Einstellen
replace-one-left = Eins ersetzt · { $left } übrig
replace-count = { $count ->
    [one] eins
   *[other] { $count }
} ersetzt
replace-all-done = Alle { $count ->
    [one] eins
   *[other] { $count }
} ersetzt
find-file-lines = Die Datei hat nur { $lines ->
    [one] eine Zeile
   *[other] { $lines } Zeilen
}
csv-shape = { $rows } Zeilen × { $columns } Spalten
csv-shape-truncated = { $rows } Zeilen × { $columns } Spalten (nur die ersten { $max } Zeilen zu sehen)
csv-editing-cell =   ·  Diese Zelle wird bearbeitet: Eingabe bestätigt, Esc bricht ab
csv-cell-at =   ·  Zeile { $row }, Spalte { $column } · Strg+C kopiert
tool-tip = { $name } ({ $keys })
notice-external-changed = { $count ->
    [one] Ein Tab wurde auf dem Datenträger geändert; Speichern würde die Änderung draußen überschreiben
   *[other] { $count } Tabs wurden auf dem Datenträger geändert; Speichern würde die Änderungen draußen überschreiben
}
notice-reloaded-external = { $count ->
    [one] Eine außerhalb geänderte Datei neu geladen
   *[other] { $count } außerhalb geänderte Dateien neu geladen
}
find-regex-partial = Regex: bisher die ersten { $mb } MB durchsucht; Eingabe durchsucht die ganze Datei
notice-bad-regex = Ungültiger regulärer Ausdruck: { $error }
enc-binary = Binär
enc-lossy = UTF-8 (mit Verlust)
page-zoom = Zoom %
svg-in-archive = SVG in einem Archiv lässt sich noch nicht zeigen
svg-failed = Das SVG ließ sich nicht darstellen: { $error }
image-in-archive = Bilder in einem Archiv lassen sich noch nicht zeigen
hex-empty = Diese Datei ist leer
hex-unreadable = Diese Bytes ließen sich nicht lesen: { $error }
md-link-text = Linktext
md-column-header = Spalte { $n }
open-missing = { $path } ließ sich nicht öffnen: die Datei gibt es nicht
shell-no-window = Kein Fenster zu öffnen: { $error }
shell-no-surface = Dieses Fenster lässt sich nicht in Software zeichnen: { $error }
save-failed-unsaved = { $name } wurde nicht gespeichert; das Fenster bleibt offen
save-failed-reason = { $name } wurde nicht gespeichert: { $reason }; das Fenster bleibt offen
editable-now = Jetzt bearbeitbar: die ganze Datei ist geladen ({ $mb } MB, etwa { $ms } ms, etwa { $mem } MB Speicher)
fold-marker = ⋯ { $hidden } Zeilen
member-unreadable = Dieser Eintrag ließ sich nicht lesen: { $error }
busy-reflow = Umbrechen { $done } von { $rows } Zeilen
busy-layout = Layout wird angepasst…
busy-loading = Laden { $mb } MB · { $pct }%
complete-symbol = Symbol
complete-word = Wort
complete-keyword = Schlüsselwort
complete-builtin-title = Wortvervollständigung
complete-manual = Manuell
complete-auto = Automatisch
recent-empty = (noch keine Datei geöffnet)
shortcuts = Tastenkürzel
probe-compile = Die Abfrage ließ sich nicht übersetzen: { $error }
rename = Umbenennen
rename-enter = Umbenennen (Eingabe)
cancel-esc = Abbrechen (Esc)
window-moved = Fenster in die Nähe von Byte { $byte } verschoben (eine große Datei wird in einem Fenster bearbeitet; Gehe zu Zeile und Suchen schieben es)
frame-skipped = Interner Fehler: Dieses Bild wurde übersprungen (Einzelheiten in %TEMP%\\silens-panic.log)

config-default = Standard
config-readonly = Schreibgeschützt
config-table = Tabelle
config-hex = Hex
config-image = Bild
aspect-render = schreibgeschützt
aspect-edit = bearbeiten
json-parse-failed = JSON ließ sich nicht auswerten: { $error }
outline-untitled = Unbenannt
md-code-language = Sprache

# The line-ending and character-count parts of the status strip.
strip-eol-hint = Klicken, um das Zeilenende zu wählen
strip-eol-crlf = Windows (CRLF)
strip-eol-lf = Unix (LF)
status-chars = { $count } Zeichen
strip-encoding-hint = Klicken, um die Kodierung zu wählen
status-encoding-read = Die Datei neu als { $name } gelesen
status-encoding-save-as = Bearbeitet, daher gilt { $name } beim Speichern

# Settings page
settings-title = Einstellungen
settings-switch-on = Ein
settings-switch-off = Aus
settings-group-appearance = Darstellung
settings-group-editor = Editor
settings-group-window = Fenster
settings-group-keys = Tastatur
settings-group-session = Sitzung
settings-group-configuration = Konfiguration
settings-search = Einstellungen durchsuchen
settings-reload = Einstellungen neu laden
settings-restore = Standardeinstellungen wiederherstellen
settings-reset-one = Standard wiederherstellen
settings-restore-confirm = Alle Einstellungen auf die Standardwerte dieser Oberflächensprache zurücksetzen? Die aktuelle settings.conf wird einmal als settings.conf.bak gesichert. Ungespeicherte Dokumente bleiben unverändert.
settings-restore-yes = Standard wiederherstellen
settings-reloaded = Einstellungen neu geladen
settings-reload-failed = Einstellungen konnten nicht neu geladen werden; die vorherigen Einstellungen bleiben aktiv
settings-save-invalid = Einstellungen wurden nicht gespeichert: Bitte die aufgeführten Fehler beheben
settings-file-changed = Die Einstellungsdatei wurde auf dem Datenträger geändert. Klicken Sie auf Einstellungen neu laden, um sie anzuwenden.
settings-restored = Einstellungen auf Standard zurückgesetzt
settings-repaired = Einstellungsdatei repariert und neu geladen
settings-repaired-draft = Einstellungsdokument repariert; zum Anwenden speichern
settings-repair-clean = Die Einstellungsdatei ist bereits vollständig
settings-repair-missing = Keine Einstellungsdatei zum Reparieren vorhanden
settings-repair-failed = Einstellungsdatei konnte nicht repariert werden
settings-indentation = Einrückung
settings-tab-width = Tab-Breite
settings-indent-tabs = Tabulatoren statt Leerzeichen einfügen
settings-renderer = Renderer
settings-restart-note = Der Renderer wird erst nach einem Neustart wirksam.
view-theme-light = Hell
view-theme-dark = Dunkel
config-outline = Gliederung
menu-file-reload_settings = Einstellungen neu laden
menu-file-repair_settings = Einstellungen reparieren
menu-file-restore_defaults = Standardeinstellungen wiederherstellen
view-mica = Mica-Hintergrund
view-theme-name = Designpaket
view-theme-pack = Theme-Paket aktivieren
view-font-file = Schriftdatei
view-sidebar-open = Seitenleiste anzeigen
view-sidebar-width = Breite der Seitenleiste
view-tools = Werkzeugleisten-Schaltflächen

settings-font-file-hint = Schriftdatei (.ttf / .otf)
settings-number-range = Gib eine Zahl von { $min } bis { $max } ein.
settings-number-whole = Gib eine ganze Zahl von { $min } bis { $max } ein.
settings-pick-file = Datei auswählen…
settings-pick-folder = Ordner auswählen…
settings-font-file-filter = Schriftarten (*.ttf;*.otf)
settings-note-appearance = Änderungen hier gelten nach dem Speichern. Das Design folgt dem System, bis Sie Hell oder Dunkel wählen.
settings-note-editor = Diese Optionen bestimmen, wie Dokumente angezeigt und bearbeitet werden – einschließlich Zeilenumbruch, Einrückung und großer Dateien.
settings-note-window = Sprache, Seitenleiste und Fensterdarstellung werden für den nächsten Start gemerkt.
settings-note-keys = Tastenkürzel gelten, während ein Dokument den Fokus hat. Nach dem Ändern **speichern**; mehrere Kombinationen mit Kommas trennen.
settings-guide = Mehr Hilfe? [Erste Schritte](https://github.com/5-6-1/silens/blob/main/README.md), [Dokumentation](https://github.com/5-6-1/silens/blob/main/docs/README.md) oder [ein Problem melden](https://github.com/5-6-1/silens/issues).
settings-line-error = Zeile { $line }: { $message }
settings-required-missing = Erforderliche Einstellung fehlt: { $name }

settings-hint-key_mode = Tastenmodus: normal ist die Standardbelegung, helix ergänzt Helix-artige Auswahl.
settings-hint-lsp-enabled = Hauptschalter für Sprachdienste; jedes Projekt wird weiterhin einzeln freigegeben.
settings-hint-lsp-inlay_hints = Vom Sprachdienst abgeleitete Typen und Parameternamen anzeigen.
settings-hint-lsp-on_type_formatting = Den Sprachdienst bitten, das Dokument beim Tippen zu formatieren.
settings-hint-lsp-semantic_colors = Tokens anhand der semantischen Angaben des Sprachdienstes einfärben.
settings-hint-font_size = Schriftgröße in Pixeln (6–96); wirkt sofort.
settings-hint-font = Index der Vorgabeschriftfamilie (0–3); wirkt sofort.
settings-hint-wrap = Lange Zeilen umbrechen statt waagerecht zu scrollen; wirkt sofort.
settings-hint-auto_load_large = Große Dateien automatisch ganz laden; sonst öffnen sie schreibgeschützt bis zur Bestätigung.
settings-hint-mica = Durchscheinenden Windows-Mica-Hintergrund verwenden (wirkt beim Speichern).
settings-hint-tab_width = Breite einer Tabulatorstufe in Leerzeichen (1–16).
settings-hint-indent_tabs = Beim Drücken von Tab Tabulatorzeichen statt Leerzeichen einfügen.
settings-hint-theme = Systemdesign folgen oder hell/dunkel erzwingen; wirkt sofort.
settings-hint-lang = Anzeigesprache; auto folgt dem System, Änderungen wirken sofort.
settings-hint-theme_name = Name des Theme-Pakets; wird nur verwendet, wenn Theme-Paket aktivieren eingeschaltet ist.
settings-hint-theme_pack = Legt dieses Theme-Paket über die helle/dunkle Palette, wenn es aktiviert ist.
settings-hint-brightness = Helligkeitsversatz der Seite (-20 bis 20); 0 lässt sie unverändert.
settings-hint-renderer = Render-Backend, wirksam beim nächsten Start: auto, glow, wgpu oder software.
settings-hint-font_file = Pfad einer eigenen Schriftdatei (.ttf/.otf); leer nutzt eingebaute Schriften.
settings-hint-sidebar_open = Seitenleiste beim Öffnen des Fensters anzeigen.
settings-hint-sidebar_width = Breite der Seitenleiste in Pixeln (140–480).
settings-hint-tools = Namen der Werkzeugleisten-Schaltflächen, durch Kommas getrennt; leer nutzt die Standardeinstellung.

# Shortcut recorder
settings-shortcut-record = Aufzeichnen
settings-shortcut-clear = Löschen
settings-shortcut-listening = Tastenkombination drücken… Esc bricht ab
settings-shortcut-conflict = Auch { $name } zugewiesen.
settings-shortcut-replace = Ersetzen
settings-shortcut-cancel = Abbrechen

# Language services
lsp-status-on = an
lsp-status-could-not-start = Start fehlgeschlagen
lsp-status-stopped = gestoppt
lsp-status-starting = wird gestartet
lsp-status-needs-approval = wartet auf Freigabe
lsp-status-indexing = Index wird erstellt
lsp-status-ready = bereit
lsp-status-failed = fehlgeschlagen
lsp-failure-unexpected = Der Sprachserver wurde unerwartet beendet.
lsp-failure-timeout = Der Sprachserver hat nicht rechtzeitig geantwortet.
lsp-status-counts = Fehler: { $errors } · Warnungen: { $warnings }
lsp-panel-intro = Externe Sprachserver sind optional und standardmäßig deaktiviert.
lsp-panel-trust = Server können Code aus dem Projekt ausführen. Aktiviere sie nur für Projekte, denen du vertraust.
lsp-panel-enable = Sprachdienste aktivieren
lsp-panel-open-editable = Öffne eine bearbeitbare Quelldatei in einer unterstützten Sprache.
lsp-panel-target = Sprache: { $language } · Projekt: { $project }
lsp-panel-command = Befehl: { $command }
lsp-panel-approve = Für dieses Projekt aktivieren
lsp-panel-retry = Server erneut versuchen
lsp-panel-stop = Server stoppen
lsp-panel-start = Server starten
lsp-panel-start-failed = Start fehlgeschlagen: { $message }
lsp-panel-status = Status: { $status }
lsp-panel-status-message = Status: { $status } — { $message }
lsp-panel-log = Serverprotokoll
lsp-panel-diagnostics = Diagnosen: { $count }
lsp-panel-shortcuts-1 = F12 Definition · Ctrl+K Hover · Ctrl+Space Vervollständigung · Shift+F12 Referenzen
lsp-panel-shortcuts-2 = Ctrl+Shift+I formatieren · F2 umbenennen · Ctrl+. Codeaktionen
lsp-popup-hover = Hover-Informationen
lsp-popup-completion = Vervollständigung
lsp-popup-locations = Positionen
lsp-popup-references = Referenzen
lsp-popup-implementations = Implementierungen
lsp-popup-actions = Codeaktionen
lsp-popup-close = Esc schließt
lsp-popup-hint = ↑/↓ wählen · Enter anwenden · Esc schließen
lsp-rename-title = Symbol umbenennen
lsp-rename-hint = Neuer Name
lsp-rename-confirm = Umbenennen
lsp-rename-live-hint = Neuen Namen tippen · Enter bestätigt · Esc bricht ab
lsp-severity-error = Fehler
lsp-severity-warning = Warnung
lsp-severity-info = Information
lsp-severity-hint = Hinweis
lsp-notice-no-server = Für diese Datei läuft kein Sprachserver
lsp-notice-applied = Angewendet
lsp-notice-request-failed = Anfrage fehlgeschlagen
lsp-notice-no-hover = Hier gibt es keine Hover-Informationen
lsp-notice-no-definition = Keine Definition gefunden
lsp-notice-no-references = Keine Referenzen gefunden
lsp-notice-already-formatted = Bereits formatiert
lsp-notice-tab-closed = Der zu formatierende Tab wurde geschlossen
lsp-notice-formatted = Formatiert
lsp-notice-renamed = Umbenannt
lsp-notice-nothing-to-rename = Nichts umzubenennen
lsp-notice-no-completions = Keine Vervollständigungen
lsp-notice-no-actions = Keine anwendbaren Codeaktionen
lsp-notice-no-changes = Keine Änderungen
lsp-notice-action-made-no-edit = Diese Aktion hat nichts bearbeitet
lsp-notice-command-no-name = Dieser Befehl hat keinen Namen
lsp-notice-new-name-first = Gib zuerst einen neuen Namen ein
lsp-notice-timeout = { $name } hat nicht auf { $method } geantwortet
lsp-notice-stopped = { $name } wurde beendet: { $reason }
lsp-notice-exit-code = (Exit-Code { $code })
lsp-panel-inlay-hints = Inlay-Hinweise
lsp-panel-inlay-hints-hint = Abgeleitete Typen und Parameternamen neben dem Code anzeigen.
lsp-panel-semantic-colors = Semantische Farben
lsp-panel-semantic-colors-hint = Parameter, Felder, Methoden und Typen mit Rust-Tokens hervorheben.
lsp-panel-on-type-formatting = Formatieren beim Tippen
lsp-panel-on-type-formatting-hint = Den Sprachserver bei unterstützten Auslösezeichen formatieren lassen.
lsp-panel-quick-fix = Schnellkorrektur
lsp-popup-signature = Signaturhilfe
lsp-signature-hint = Aktueller Parameter hervorgehoben · Esc schließt
lsp-rename-preview-title = Umbenennungsvorschau
lsp-codeaction-preview-title = Codeaktionsvorschau
lsp-notice-stale = Die Datei wurde geändert, nachdem diese Änderungen vorbereitet wurden. Es wurde nichts angewendet.
lsp-notice-no-implementations = Keine Implementierungen gefunden
lsp-notice-no-type-definition = Keine Typdefinition gefunden
menu-lsp-definition = Go to Definition
menu-lsp-declaration = Go to Declaration
menu-lsp-type-definition = Go to Type Definition
menu-lsp-implementation = Go to Implementations
menu-lsp-references = Find References
menu-lsp-rename = Rename Symbol
menu-lsp-code-actions = Code Actions…
menu-lsp-format-selection = Format Selection
menu-lsp-format-document = Format Document
lsp-config-source = LSP source
lsp-config-option-auto = Auto-detect
lsp-config-option-custom = Custom command
lsp-config-command = Command
lsp-config-apply = Apply
lsp-config-running = Started
lsp-config-stopped = Not started
config-instance-fallback = The “{ $name }” configuration failed to start; using the default configuration instead.
