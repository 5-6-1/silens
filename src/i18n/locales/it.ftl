# La barra dei menu. Le chiavi sono `zona-cosa`; un `_hint` in fondo è un suggerimento, non un'etichetta.

menu-outline = Struttura
menu-sidebar_hint = Barra laterale ({ $shortcut })
menu-file = File
menu-file-new = Nuovo
menu-file-rename = Rinomina questa scheda…
menu-file-open = Apri un file…
menu-file-open_folder = Apri una cartella…
menu-file-open_settings = Apri il file delle impostazioni…
menu-file-recent = Recenti
menu-file-save = Salva
menu-file-save_as = Salva con nome…
menu-file-close_tab = Chiudi scheda
menu-file-quit = Esci
menu-edit = Modifica
menu-edit-undo = Annulla
menu-edit-redo = Ripeti
menu-edit-select_all = Seleziona tutto
menu-edit-find = Trova / Sostituisci
menu-edit-goto = Vai alla riga
menu-view = Visualizza
menu-help_hint = Scorciatoie (F1)

view-language = Lingua dell'interfaccia
view-language-auto = Segui il sistema

notices-title = { $count ->
    [one] Registro messaggi · { $count } messaggio
   *[other] Registro messaggi · { $count } messaggi
}

status-ready = Pronto
status-rows =
    { $total ->
        [one] { $total } riga
       *[other] { $total } righe
    }
status-items =
    { $count ->
        [one] { $count } elemento
       *[other] { $count } elementi
    }
status-wrap-index = Indice di ritorno a capo { $percent } %
status-search = Ricerca { $percent } %
status-index = Indicizzazione { $percent } %
status-unsaved = Non salvato
status-read-only = Sola lettura
status-large-file = File grande
status-tabs =
    { $count ->
        [one] { $count } scheda
       *[other] { $count } schede
    }
status-rtl = RTL
status-disk = Sul disco { $disk } B
status-load = Caricamento completo { $mb } MB · { $pct } %
status-needs-crlf = Fine riga: CRLF (applicato al salvataggio)
status-needs-lf = Fine riga: LF (applicato al salvataggio)
status-read-only-window = Sola lettura: si conserva solo la parte caricata
status-config = Configurazione: { $name }
page-archive = Archivio compresso
page-binary = Binario
page-text = Testo
empty-title = Apri un file o una cartella
empty-subtitle = Area di lavoro per testo semplice · vedi o modifica, quando vuoi
empty-open-file = Apri un file…
empty-open-folder = Apri una cartella…
empty-pick-left = Scegli un file a sinistra

# La finestra dei caratteri e il selettore.
font-sheet-title = Carattere
font-none = (nessuno scelto)
font-choose = Scegli un carattere…
font-sheet-count = Scegli un carattere · { $count } disponibili
font-search = Cerca un nome di carattere
font-none-available = Nessun carattere disponibile
font-not-installed = { $name } non è installato qui
font-picked-none = nessuno scelto
font-sample = Aa 0123 esempio

# La finestra «Vai alla riga» e la barra del conflitto con il disco.
goto-title = Vai alla riga
goto-line = Riga
goto-go = Vai
goto-bad = Digita un numero di riga maggiore di 0
goto-jumped = Saltato alla riga { $line }
goto-jumped-renderer = Saltato alla riga { $line } (gestito dal renderer)
goto-jumped-unsupported = Riga { $line }: questo renderer non sa trovare le righe
conflict-title = { $name } è cambiato sul disco; questa scheda ha modifiche non salvate
conflict-keep = Mantieni la mia versione
conflict-reload = Ricarica dal disco
conflict-reloaded = Versione del disco ricaricata

# La barra di ricerca.
find-browser = Trova nel browser
find-count = { $at }/{ $total } · { $percent } %
find-collapse = Nascondi la sostituzione
find-expand = Mostra la sostituzione
find-what = Trova
find-with = Sostituisci con
find-replace = Sostituisci
find-replace-all = Sostituisci tutto
find-previous = Precedente
find-next = Successivo
find-close = Chiudi
find-regex = Espressione regolare
find-regex-hint = Leggi l'input come un modello .*
find-whole-word = Solo parola intera
find-case = Distingui maiuscole

# L'elenco delle scorciatoie. Le chiavi vengono dal catalogo, quindi non può disallinearsi dal codice.
shortcut-sec-file = File
shortcut-sec-edit = Modifica
shortcut-sec-view = Visualizza
shortcut-sec-helix = Tasti (schema Helix)
shortcut-open-file = Apri un file
shortcut-open-by-name = Apri per nome
shortcut-new-untitled = Nuova scheda senza titolo
shortcut-save = Salva
shortcut-close-tab = Chiudi la scheda
shortcut-next-tab = Scheda successiva
shortcut-rename-tab = Rinomina questa scheda
shortcut-undo = Annulla
shortcut-redo = Ripeti
shortcut-select-all = Seleziona tutto
shortcut-indent = Rientra / togli il rientro
shortcut-find = Trova
shortcut-find-replace = Trova e sostituisci
shortcut-goto = Vai alla riga
shortcut-toggle-mode = Vedi / modifica
shortcut-sidebar = Barra laterale
shortcut-zoom = Ingrandisci / riduci
shortcut-zoom-reset = Dimensione reale
shortcut-this-sheet = Questa finestra
shortcut-hjkl = sinistra giù su destra (ogni passo allarga la selezione)
shortcut-word-motion = all'inizio della parola successiva / precedente, o alla fine della parola
shortcut-line-ends = inizio riga / fine riga / primo carattere non bianco
shortcut-file-ends = inizio del file / fine del file / riga 12
shortcut-find-char = cerca un carattere nella riga; ripeti / all'indietro
shortcut-select-line = seleziona la riga intera (poi d la cancella)
shortcut-delete-yank = elimina / cambia / copia la selezione
shortcut-visual-mode = modalità selezione: gli spostamenti allargano soltanto
shortcut-paste = incolla dopo / prima della selezione
shortcut-insert = inserisci prima / dopo, all'inizio / alla fine della riga
shortcut-open-line = inserisci una riga nuova sotto / sopra
shortcut-undo-redo = annulla / ripeti
shortcut-select-all-keys = seleziona tutto
shortcut-escape = torna alla modalità normale (selezione di un carattere)
shortcut-counts = un numero è una ripetizione o un numero di riga

# La finestra Visualizza.
view-font = Carattere
view-size = Dimensione
view-brightness = Luminosità della pagina
view-outline = Struttura
view-settings-outline = Indice impostazioni
view-history = Registro messaggi
view-language-services = Servizi linguistici
view-wrap = A capo automatico
view-fold = Comprimi / espandi questo blocco
view-unfold-all = Espandi tutto
view-large-file = Leggi i file grandi per intero
view-theme = Tema
view-theme-system = Segui il sistema
view-keymode = Tasti
view-keymode-normal = Comune
view-keymode-helix-hint = Tasti: Helix (i inserisce, Esc torna)
view-keymode-normal-hint = Tasti: comune
view-on-top = Sempre in primo piano

# Il registro messaggi.
notice-clear = Cancella
notice-empty = Ancora nessun messaggio
notice-copied = Messaggio copiato
notice-copied-path = Indirizzo del file copiato
notice-copy-one = Copia questo messaggio
notice-level-error = Errore
notice-level-info = Informazione
notice-ago-now = adesso
notice-ago-seconds = { $count ->
    [one] { $count } secondo fa
   *[other] { $count } secondi fa
}
notice-ago-minutes = { $count ->
    [one] { $count } minuto fa
   *[other] { $count } minuti fa
}
notice-ago-hours = { $count ->
    [one] { $count } ora fa
   *[other] { $count } ore fa
}
status-read-only-size =
    { $readonly } · { $large } ({ $mb } MB)

# Sostituisci in tutta la cartella.
replace-with = Sostituisci con
replace-all = Sostituisci tutto
replace-all-hint = Sostituisci ogni occorrenza con il testo qui sopra; non si indovina nulla
replace-bad-query = Modello di ricerca errato: { $error }
replace-nothing = Niente da sostituire
replace-nothing-skipped = { $files ->
    [one] Un file è stato ignorato; non resta più niente da sostituire
   *[other] { $files } file sono stati ignorati; non resta più niente da sostituire
}
replace-skipped-file = { $name } ({ $reason })
replace-dialog-title = Sostituisci tutto
replace-summary = { $files ->
    [one] { $places } occorrenza di «{ $query }» in un file diventa «{ $with }»
   *[other] { $places } occorrenze di «{ $query }» in { $files } file diventano «{ $with }»
}
replace-per-file = · { $name }: { $count ->
    [one] { $count } occorrenza
   *[other] { $count } occorrenze
}
replace-more-files = { $files ->
    [one] …e un altro file
   *[other] …e altri { $files } file
}
replace-over-limit = Più di 200 file corrispondono; cambiano solo i primi 200
replace-skipped-line = { $line } ignorata
replace-irreversible = Non si può annullare in un colpo solo; i file aperti con modifiche non salvate sono stati ignorati
replace-go = Sostituisci
replace-cancel = Annulla
replace-done = { $files ->
    [one] Un file sostituito
   *[other] { $files } file sostituiti
}
replace-failed = { $files ->
    [one] Impossibile scrivere un file: { $name }: { $reason }
   *[other] Impossibile scrivere { $files } file; il primo è { $name }: { $reason }
}

# Temi e pacchetti di sintassi.
pack-bad-json = JSON non valido: { $error }
pack-not-object = Il livello superiore del pacchetto deve essere un oggetto
pack-needs-name = Il pacchetto ha bisogno di un nome
pack-field-object = «{ $field }» deve essere un oggetto
pack-field-text = «{ $field }.{ $file }» deve essere testo
pack-unreadable = Impossibile leggere il pacchetto: { $error }
pack-no-root = Impossibile trovare dove vivono le impostazioni
pack-shipped = «{ $file }» fa parte del programma; un pacchetto non può sovrascriverlo
pack-cannot-create = Impossibile creare «{ $folder }»: { $error }
pack-cannot-write = Impossibile scrivere «{ $file }»: { $error }
pack-cannot-record = Impossibile registrare il pacchetto: { $error }
pack-imported = { $name } importato: { $presets ->
    [one] { $presets } preimpostazione
   *[other] { $presets } preimpostazioni
}, { $syntaxes ->
    [one] { $syntaxes } sintassi
   *[other] { $syntaxes } sintassi
}
pack-missing = Nessun pacchetto chiamato { $name }
pack-cannot-write-to = Impossibile scrivere in «{ $path }»: { $error }
pack-cannot-delete = Impossibile eliminare il pacchetto: { $error }

# La barra degli strumenti Markdown.
md-link = Link
md-link-hint = Trasforma la selezione in un link (Ctrl+K)
md-body = Testo del corpo
md-heading = Titolo { $level }
md-bullets = Elenco puntato
md-numbered = Elenco numerato
md-task-toggle = Alterna l'attività
md-link-menu = Link…
md-table = Tabella
md-insert-table = Inserisci una tabella { $rows } × { $cols }
md-table-size = Tabella { $rows } × { $cols }
md-row-below = Aggiungi una riga sotto
md-row-remove = Rimuovi questa riga
md-col-left = Aggiungi una colonna a sinistra
md-col-remove = Rimuovi questa colonna
md-align-left = Allinea a sinistra
md-align-center = Centra
md-align-right = Allinea a destra
md-reflow = Ricomponi la pagina secondo ciò che dice il file

# Il menu contestuale del testo.
menu-undo = Annulla
menu-redo = Ripeti
menu-copy = Copia
menu-cut = Taglia
menu-paste = Incolla
menu-select-all = Seleziona tutto
menu-fold-block = Comprimi questo blocco
menu-unfold-all = Espandi tutto
menu-save = Salva
menu-close-tab = Chiudi scheda

# I suggerimenti dei tasti Helix.
hx-file = Apri un file…
hx-buffers = Cambia buffer…
hx-yank = Copia negli appunti
hx-paste = Incolla dagli appunti
hx-close-list = Chiudi questo elenco
hx-goto-start = Vai all'inizio del file
hx-goto-end = Vai alla fine del file
hx-line-start = Vai all'inizio della riga
hx-line-end = Vai alla fine della riga
hx-first-nonspace = Vai al primo carattere non bianco
hx-match = Salta alla parentesi corrispondente
hx-surround-add = Circonda la selezione
hx-surround-remove = Togli il contorno
hx-surround-replace = Sostituisci il contorno
hx-select-inside = Seleziona l'interno delle parentesi
hx-select-around = Seleziona anche le parentesi

# Salvataggio.
save-not-text = Questo file non è testo; non c'è niente da salvare
save-not-loaded = Questo file non è ancora caricato; salvalo appena arriva
save-archive-member = È un membro di un archivio compresso e non si può salvare da solo
save-changed-on-disk = Il file è cambiato sul disco; salvare di nuovo sovrascriverà quella modifica
save-done = { $path } salvato
save-settings-reloaded = Impostazioni ricaricate
save-failed = Impossibile salvare: { $error }
save-untitled = Senza titolo
save-as-failed = Impossibile salvare con nome: { $error }

# Modifiche non salvate e viste in sola lettura.
unsaved-title = Modifiche non salvate
unsaved-in-archive = dentro un archivio compresso
unsaved-cost-window = { $count ->
    [one] Chiudere la finestra perde la modifica di un file.
   *[other] Chiudere la finestra perde le modifiche di { $count } file.
}
unsaved-cost-tab = Chiudere questa scheda perde le sue modifiche.
unsaved-save-all = Salva tutto (S)
unsaved-save = Salva (S)
unsaved-dont-save = Non salvare (D)
unsaved-cancel = Annulla (Esc)
readonly-refused = { $reason }: per modificare, scegli a sinistra una configurazione modificabile
readonly-big = Aperto in sola lettura perché il file è grande
readonly-forced = File grande in sola lettura forzata
readonly-view = Questa vista è in sola lettura
readonly-big-chip = File grande ({ $megabytes } MB) aperto in sola lettura · fai clic sulla configurazione a destra per modificarlo

# Pulsanti della finestra e menu delle schede.
win-close-app = Chiudi il programma (si chiudono tutte le schede)
win-maximize = Ingrandisci / ripristina
win-minimize = Riduci a icona
tab-rename = Rinomina
tab-copy-path = Copia indirizzo del file
tab-path-hint = Clic destro per copiare
tab-close = Chiudi

# JSON, immagini, la striscia di modalità, i link e lo zoom.
json-bad-at = Riga { $line }, colonna { $column }: { $reason }
json-more-hidden = …e { $hidden ->
    [one] un altro elemento
   *[other] { $hidden } altri elementi
} non espansi
json-copy-path = Copia il percorso
json-copy-value = Copia il valore
pic-image = Immagine
pic-caption = Didascalia
pic-caption-hint = Ciò che mostra l'immagine
pic-url = Indirizzo
pic-url-hint = Percorso o indirizzo web dell'immagine
dialog-replace = Sostituisci
dialog-insert = Inserisci
dialog-cancel = Annulla
strip-mode-normal = Normale
strip-mode-extend = Estendi
strip-mode-insert = Inserisci
strip-mode-hint = Tasti: Helix, modalità { $name }. i inserisce, Esc torna; vedi Aiuto → Scorciatoie
strip-crlf-hint = Fai clic per cambiare la fine riga
strip-config-hint = Fai clic per scegliere la configurazione
side-link = Link
side-text = Testo
side-url = Indirizzo
side-url-hint = Link a una pagina web esistente
zoom-hint = Lo zoom attuale: 100 % equivale a un pixel di immagine per punto
zoom-out = Riduci di un quarto, fino al 10 %
zoom-in = Ingrandisci di un quarto, fino al 400 %
zoom-fit = Dimensione reale
zoom-fit-hint = Torna al 100 %: un pixel di immagine per punto

# Messaggi su file, backup e sessioni.
notice-link-missing = Questo link punta a un file che non esiste: { $path }
notice-shortcut-missing = Il collegamento punta a un posto che non esiste: { $path }
notice-shortcut-unreadable = Impossibile leggere il posto di questo collegamento: { $path }
notice-folder-opened = Cartella aperta
notice-renamed = Rinominato in { $name }
notice-rename-failed = Impossibile rinominare: { $error }
notice-rename-exists = Il file di destinazione esiste già; non è stato sovrascritto.
notice-restored-backup = { $path } ripristinato dal backup dopo l'arresto anomalo
notice-restored-buffers = { $count ->
    [one] Ripristinato un buffer non salvato
   *[other] Ripristinati { $count } buffer non salvati
}
tab-untitled = Senza titolo
tab-restored-buffer = Buffer ripristinato
tab-restored-origin = Ripristinato: { $origin }
skip-dirty = modifiche non salvate
skip-unreadable = impossibile leggerlo
skip-not-text = non è testo
session-over-limit = { $over ->
    [one] una scheda oltre il limite di { $max }
   *[other] { $over } schede oltre il limite di { $max }
}
session-missing-files = { $missing ->
    [one] è sparito il file di una scheda
   *[other] sono spariti i file di { $missing } schede
}
session-some-lost = L'ultima sessione ha perso { $count ->
    [one] una scheda
   *[other] { $count } schede
}: { $list }
list-sep = { ", " }

# Pannelli, la barra di ricerca, la pagina binaria e l'avviso di disegno software.
outline-close = Chiudi
outline-contents = Indice
outline-title = Struttura · { $count ->
    [one] una voce
   *[other] { $count } voci
}
outline-empty = Questo file non ha dichiarazioni da elencare
outline-line = riga { $line }
find-hint = Cerca nella cartella
find-scanning = { $count ->
    [one] una occorrenza
   *[other] { $count } occorrenze
} · ricerca…
find-none = Né il testo né i nomi contengono «{ $query }»
find-done = { $count ->
    [one] una occorrenza
   *[other] { $count } occorrenze
} · { $files ->
    [one] un file
   *[other] { $files } file
}
binary-title = Questo sembra un file binario
binary-not-text = I suoi byte non sono testo; qui non c'è niente da modificare.
binary-hint = Puoi vedere i byte in esadecimale, o scegliere una configurazione che lo rappresenti.
binary-hex = Vista esadecimale
binary-pick = Scegli una configurazione…
notice-no-settings-file = Questa macchina non ha un file di impostazioni da aprire
notice-software-render = Nessun driver grafico utilizzabile; disegno software con WARP (lento). Usa --software o renderer = software

# Nomi di famiglia, apertura rapida, trascinamento, sostituzioni e forma della tabella.
family-mono = Monospazio
family-serif = Serif
family-sans = Senza grazie
family-custom = Carattere di sistema
tool-goto = Vai alla riga
tool-find = Trova
tool-wrap = A capo
quick-title = Apertura rapida
quick-hint = Digita un nome di file…
quick-none = Nessun file corrisponde · Esc chiude
quick-keys = ↑↓ scegli · Invio apre · Esc chiude
drop-one = Rilascia per aprire questo file
drop-many = Rilascia per aprire questi { $count } file
drop-opened-one = File rilasciato aperto
drop-opened-many = { $count } file rilasciati aperti
rename-hint = Digita un nome nuovo e premi Invio (Esc annulla)
notice-read-only-view = Sola lettura: passa a una configurazione che possa modificare
notice-no-zoom = Questa configurazione non ha zoom da regolare
replace-one-left = Uno sostituito · restano { $left }
replace-count = { $count ->
    [one] uno sostituito
   *[other] { $count } sostituiti
}
replace-all-done = Tutti i { $count ->
    [one] uno
   *[other] { $count }
} sostituiti
find-file-lines = Il file ha solo { $lines ->
    [one] una riga
   *[other] { $lines } righe
}
csv-shape = { $rows } righe × { $columns } colonne
csv-shape-truncated = { $rows } righe × { $columns } colonne (solo le prime { $max } righe sono mostrate)
csv-editing-cell =   ·  Cella in modifica: Invio conferma, Esc annulla
csv-cell-at =   ·  riga { $row }, colonna { $column } · Ctrl+C copia
tool-tip = { $name } ({ $keys })
notice-external-changed = { $count ->
    [one] Una scheda è cambiata sul disco; salvare sovrascriverebbe la modifica esterna
   *[other] { $count } schede sono cambiate sul disco; salvare sovrascriverebbe le modifiche esterne
}
notice-reloaded-external = { $count ->
    [one] Ricaricato un file modificato dall'esterno
   *[other] Ricaricati { $count } file modificati dall'esterno
}
find-regex-partial = Regex: percorsi i primi { $mb } MB; Invio percorre tutto il file
notice-bad-regex = Espressione regolare non valida: { $error }
enc-binary = Binario
enc-lossy = UTF-8 (con perdite)
page-zoom = Zoom %
svg-in-archive = Un SVG dentro un archivio compresso non si può ancora mostrare
svg-failed = Impossibile disegnare l'SVG: { $error }
image-in-archive = Un'immagine dentro un archivio compresso non si può ancora mostrare
hex-empty = Questo file è vuoto
hex-unreadable = Impossibile leggere questi byte: { $error }
md-link-text = testo del link
md-column-header = Colonna { $n }
open-missing = Impossibile aprire { $path }: il file non esiste
shell-no-window = Impossibile aprire una finestra: { $error }
shell-no-surface = Questa finestra non si può disegnare in software: { $error }
save-failed-unsaved = { $name } non è stato salvato; la finestra resta aperta
save-failed-reason = { $name } non è stato salvato: { $reason }; la finestra resta aperta
editable-now = Modificabile ora: tutto il file è caricato ({ $mb } MB, circa { $ms } ms, circa { $mem } MB di memoria)
fold-marker = ⋯ { $hidden } righe
member-unreadable = Impossibile leggere questo membro: { $error }
busy-reflow = Ricomponi { $done } di { $rows } righe
busy-layout = Adattamento del layout…
busy-loading = Caricamento { $mb } MB · { $pct } %
complete-symbol = Simbolo
complete-word = Parola
complete-keyword = Parola chiave
complete-builtin-title = Completamento parole
complete-manual = Manuale
complete-auto = Automatico
recent-empty = (ancora nessun file aperto)
shortcuts = Scorciatoie
probe-compile = Impossibile compilare la query: { $error }
rename = Rinomina
rename-enter = Rinomina (Invio)
cancel-esc = Annulla (Esc)
window-moved = Finestra spostata al byte { $byte } circa (un file grande si modifica per finestre; vai alla riga e trova la spostano)
frame-skipped = Errore interno: questo fotogramma è stato saltato (dettagli in %TEMP%\\silens-panic.log)

config-default = Predefinito
config-readonly = Sola lettura
config-table = Tabella
config-hex = Hex
config-image = Immagine
aspect-render = sola lettura
aspect-edit = modifica
json-parse-failed = Impossibile analizzare il JSON: { $error }
outline-untitled = Senza titolo
md-code-language = Lingua

# The line-ending and character-count parts of the status strip.
strip-eol-hint = Fai clic per scegliere la fine riga
strip-eol-crlf = Windows (CRLF)
strip-eol-lf = Unix (LF)
status-chars = { $count } caratteri
strip-encoding-hint = Fai clic per scegliere la codifica
status-encoding-read = File riletto come { $name }
status-encoding-save-as = Modificato, quindi { $name } si applica al salvataggio

# Settings page
settings-title = Impostazioni
settings-switch-on = Attivo
settings-switch-off = Disattivo
settings-group-appearance = Aspetto
settings-group-editor = Editor
settings-group-window = Finestra
settings-group-keys = Tastiera
settings-group-session = Sessione
settings-group-configuration = Configurazione
settings-search = Cerca nelle impostazioni
settings-reload = Ricarica impostazioni
settings-restore = Ripristina impostazioni predefinite
settings-reset-one = Ripristina valore predefinito
settings-restore-confirm = Ripristinare tutte le impostazioni ai valori predefiniti per questa lingua dell’interfaccia? L’attuale settings.conf verrà salvato una volta come settings.conf.bak. I documenti non salvati non vengono toccati.
settings-restore-yes = Ripristina predefiniti
settings-reloaded = Impostazioni ricaricate
settings-reload-failed = Impossibile ricaricare le impostazioni; restano attive quelle precedenti
settings-save-invalid = Le impostazioni non sono state salvate: correggi prima i problemi indicati
settings-file-changed = Il file delle impostazioni è cambiato sul disco. Fai clic su Ricarica impostazioni per applicarlo.
settings-restored = Impostazioni ripristinate ai valori predefiniti
settings-repaired = File delle impostazioni riparato e ricaricato
settings-repaired-draft = Documento delle impostazioni riparato; salva per applicare
settings-repair-clean = Il file delle impostazioni è già completo
settings-repair-missing = Nessun file delle impostazioni da riparare
settings-repair-failed = Impossibile riparare il file delle impostazioni
settings-indentation = Rientro
settings-tab-width = Larghezza tabulazione
settings-indent-tabs = Inserisci tabulazioni invece di spazi
settings-renderer = Renderer
settings-restart-note = Il renderer verrà applicato al prossimo avvio.
view-theme-light = Chiaro
view-theme-dark = Scuro
config-outline = Struttura
menu-file-reload_settings = Ricarica impostazioni
menu-file-repair_settings = Ripara impostazioni
menu-file-restore_defaults = Ripristina impostazioni predefinite
view-mica = Sfondo Mica
view-theme-name = Pacchetto tema
view-theme-pack = Attiva pacchetto tema
view-font-file = File del carattere
view-sidebar-open = Mostra barra laterale
view-sidebar-width = Larghezza barra laterale
view-tools = Pulsanti della barra degli strumenti

settings-font-file-hint = File del carattere (.ttf / .otf)
settings-number-range = Inserisci un numero tra { $min } e { $max }.
settings-number-whole = Inserisci un numero intero tra { $min } e { $max }.
settings-pick-file = Scegli file…
settings-pick-folder = Scegli cartella…
settings-font-file-filter = Caratteri (*.ttf;*.otf)
settings-note-appearance = Le modifiche vengono applicate dopo il salvataggio. Il tema segue il sistema finché non scegli chiaro o scuro.
settings-note-editor = Queste opzioni influenzano la visualizzazione e la modifica dei documenti: a capo, rientro e file di grandi dimensioni.
settings-note-window = Lingua, barra laterale e aspetto della finestra vengono ricordati per il prossimo avvio.
settings-note-keys = Le scorciatoie sono attive quando un documento ha il fuoco. **Salva** dopo averle modificate; separa più combinazioni con le virgole.
settings-guide = Serve altro aiuto? Leggi [Primi passi](https://github.com/5-6-1/silens/blob/main/README.md), la [documentazione](https://github.com/5-6-1/silens/blob/main/docs/README.md) o [segnala un problema](https://github.com/5-6-1/silens/issues).
settings-line-error = Riga { $line }: { $message }
settings-required-missing = Impostazione obbligatoria mancante: { $name }

settings-hint-key_mode = Modalità tastiera: normal usa le associazioni predefinite, helix aggiunge la selezione in stile Helix.
settings-hint-lsp-enabled = Interruttore generale dei servizi linguistici; ogni progetto va approvato a parte.
settings-hint-lsp-inlay_hints = Mostra i tipi e i nomi dei parametri dedotti dal server linguistico.
settings-hint-lsp-on_type_formatting = Chiedi al server linguistico di formattare il documento durante la digitazione.
settings-hint-lsp-semantic_colors = Colora i token con le informazioni semantiche del server linguistico.
settings-hint-font_size = Dimensione del carattere in pixel (6–96); immediata.
settings-hint-font = Indice del carattere predefinito (0–3); immediato.
settings-hint-wrap = Manda a capo le righe lunghe invece di scorrere in orizzontale; immediato.
settings-hint-auto_load_large = Carica interi i file grandi automaticamente; altrimenti si aprono in sola lettura fino alla conferma.
settings-hint-mica = Usa lo sfondo traslucido Mica di Windows (al salvataggio).
settings-hint-tab_width = Larghezza di una tabulazione in spazi (1–16).
settings-hint-indent_tabs = Inserisce tabulazioni invece di spazi premendo Tab.
settings-hint-theme = Segue il tema di sistema o forza chiaro/scuro; immediato.
settings-hint-lang = Lingua dell’interfaccia; auto segue il sistema e i cambi sono immediati.
settings-hint-theme_name = Nome del pacchetto tema; usato quando «Attiva pacchetto tema» è attivo.
settings-hint-theme_pack = Applica questo pacchetto tema sulla tavolozza chiara/scura quando è attivo.
settings-hint-brightness = Scostamento di luminosità (-20 a 20); 0 lascia invariato.
settings-hint-renderer = Backend di rendering, attivo al prossimo avvio: auto, glow, wgpu o software.
settings-hint-font_file = Percorso di un carattere personalizzato (.ttf/.otf); vuoto usa quelli integrati.
settings-hint-sidebar_open = Mostra la barra laterale all’apertura della finestra.
settings-hint-sidebar_width = Larghezza della barra laterale in pixel (140–480).
settings-hint-tools = Nomi dei pulsanti della barra strumenti separati da virgole; vuoto usa quelli predefiniti.

# Shortcut recorder
settings-shortcut-record = Registra
settings-shortcut-clear = Cancella
settings-shortcut-listening = Premi una combinazione… Esc annulla
settings-shortcut-conflict = Anche assegnato a { $name }.
settings-shortcut-replace = Sostituisci
settings-shortcut-cancel = Annulla

# Language services
lsp-status-on = attivo
lsp-status-could-not-start = impossibile avviare
lsp-status-stopped = arrestato
lsp-status-starting = avvio
lsp-status-needs-approval = in attesa di autorizzazione
lsp-status-indexing = creazione indice
lsp-status-ready = pronto
lsp-status-failed = errore
lsp-failure-unexpected = Il server linguistico si è chiuso inaspettatamente.
lsp-failure-timeout = Il server linguistico non ha risposto in tempo.
lsp-status-counts = Errori: { $errors } · Avvisi: { $warnings }
lsp-panel-intro = I server linguistici esterni sono facoltativi e disattivati per impostazione predefinita.
lsp-panel-trust = I server possono eseguire codice del progetto. Attivali solo per progetti affidabili.
lsp-panel-enable = Attiva i servizi linguistici
lsp-panel-open-editable = Apri un file sorgente modificabile in un linguaggio supportato.
lsp-panel-target = Linguaggio: { $language } · Progetto: { $project }
lsp-panel-command = Comando: { $command }
lsp-panel-approve = Attiva per questo progetto
lsp-panel-retry = Riprova il server
lsp-panel-stop = Arresta il server
lsp-panel-start = Avvia il server
lsp-panel-start-failed = Impossibile avviare: { $message }
lsp-panel-status = Stato: { $status }
lsp-panel-status-message = Stato: { $status } — { $message }
lsp-panel-log = Log del server
lsp-panel-diagnostics = Diagnostica: { $count }
lsp-panel-shortcuts-1 = F12 definizione · Ctrl+K suggerimento · Ctrl+Space completamento · Shift+F12 riferimenti
lsp-panel-shortcuts-2 = Ctrl+Shift+I formatta · F2 rinomina · Ctrl+. azioni di codice
lsp-popup-hover = Informazioni al passaggio del mouse
lsp-popup-completion = Completamento
lsp-popup-locations = Posizioni
lsp-popup-references = Riferimenti
lsp-popup-implementations = Implementazioni
lsp-popup-actions = Azioni di codice
lsp-popup-close = Esc chiude
lsp-popup-hint = ↑/↓ scegli · Invio applica · Esc chiude
lsp-rename-title = Rinomina simbolo
lsp-rename-hint = Nuovo nome
lsp-rename-confirm = Rinomina
lsp-rename-live-hint = Scrivi un nuovo nome · Invio conferma · Esc annulla
lsp-severity-error = errore
lsp-severity-warning = avviso
lsp-severity-info = informazione
lsp-severity-hint = suggerimento
lsp-notice-no-server = Nessun server linguistico in esecuzione per questo file
lsp-notice-applied = Applicato
lsp-notice-request-failed = Richiesta non riuscita
lsp-notice-no-hover = Nessuna informazione al passaggio del mouse qui
lsp-notice-no-definition = Nessuna definizione trovata
lsp-notice-no-references = Nessun riferimento trovato
lsp-notice-already-formatted = Già formattato
lsp-notice-tab-closed = La scheda da formattare è stata chiusa
lsp-notice-formatted = Formattato
lsp-notice-renamed = Rinominato
lsp-notice-nothing-to-rename = Niente da rinominare
lsp-notice-no-completions = Nessun suggerimento di completamento
lsp-notice-no-actions = Nessuna azione di codice applicabile
lsp-notice-no-changes = Nessuna modifica
lsp-notice-action-made-no-edit = Questa azione non ha apportato modifiche
lsp-notice-command-no-name = Questo comando non ha un nome
lsp-notice-new-name-first = Inserisci prima un nuovo nome
lsp-notice-timeout = { $name } non ha risposto a { $method }
lsp-notice-stopped = { $name } si è arrestato: { $reason }
lsp-notice-exit-code = (codice di uscita { $code })
lsp-panel-inlay-hints = Suggerimenti inline
lsp-panel-inlay-hints-hint = Mostra i tipi dedotti e i nomi dei parametri accanto al codice.
lsp-panel-semantic-colors = Colori semantici
lsp-panel-semantic-colors-hint = Distingui parametri, campi, metodi e tipi con i token di Rust.
lsp-panel-on-type-formatting = Formatta mentre scrivi
lsp-panel-on-type-formatting-hint = Chiedi al server linguistico di formattare sui caratteri di attivazione supportati.
lsp-panel-quick-fix = Correzione rapida
lsp-popup-signature = Guida alla firma
lsp-signature-hint = Parametro corrente evidenziato · Esc chiude
lsp-rename-preview-title = Anteprima della rinomina
lsp-codeaction-preview-title = Anteprima dell'azione di codice
lsp-notice-stale = Il file è cambiato dopo la preparazione di queste modifiche. Non è stato applicato nulla.
lsp-notice-no-implementations = Nessuna implementazione trovata
lsp-notice-no-type-definition = Nessuna definizione di tipo trovata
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
