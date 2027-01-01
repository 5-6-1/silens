# The menu bar. Keys are `area-thing`; a trailing `_hint` is hover text, not a label.

menu-outline = Outline
menu-sidebar_hint = Sidebar ({ $shortcut })
menu-file = File
menu-file-new = New
menu-file-rename = Rename tab…
menu-file-open = Open file…
menu-file-open_folder = Open folder…
menu-file-open_settings = Open settings file…
menu-file-recent = Recent
menu-file-save = Save
menu-file-save_as = Save as…
menu-file-close_tab = Close tab
menu-file-quit = Quit
menu-edit = Edit
menu-edit-undo = Undo
menu-edit-redo = Redo
menu-edit-select_all = Select all
menu-edit-find = Find
menu-edit-goto = Go to line
menu-view = View
menu-help_hint = Shortcuts (F1)

view-language = Interface language
view-language-auto = Follow the system

notices-title = { $count ->
    [one] Message log · { $count } message
   *[other] Message log · { $count } messages
}

status-ready = Ready
status-rows =
    { $total ->
        [one] { $total } line
       *[other] { $total } lines
    }
status-items =
    { $count ->
        [one] { $count } item
       *[other] { $count } items
    }
status-wrap-index = Wrap index { $percent }%
status-search = Searching { $percent }%
status-index = Indexing { $percent }%
status-unsaved = Unsaved
status-read-only = Read-only
status-large-file = Large file
status-tabs =
    { $count ->
        [one] Tab { $count }
       *[other] Tabs { $count }
    }
status-rtl = RTL
status-disk = On disk { $disk } B
status-load = Loading the whole { $mb } MB · { $pct }%
status-needs-crlf = Line endings: CRLF (saved when you save)
status-needs-lf = Line endings: LF (saved when you save)
status-read-only-window = Read-only view: only the loaded window is kept
status-config = Configuration: { $name }
page-archive = Archive
page-binary = Binary
page-text = Text
empty-title = Open a file or a folder
empty-subtitle = Plain-text workspace · render or edit, switch any time
empty-open-file = Open file…
empty-open-folder = Open folder…
empty-pick-left = Pick a file on the left

# The family sheet and the font picker.
font-sheet-title = Font
font-none = (none chosen)
font-choose = Choose a font…
font-sheet-count = Choose a font · { $count } available
font-search = Search font names
font-none-available = No fonts available
font-not-installed = { $name } is not installed here
font-picked-none = none chosen
font-sample = Aa 0123 sample

# The go-to-line card and the disk-conflict bar.
goto-title = Go to line
goto-line = Line
goto-go = Go
goto-bad = Type a line number above 0
goto-jumped = Jumped to line { $line }
goto-jumped-renderer = Jumped to line { $line } (handled by the renderer)
goto-jumped-unsupported = Line { $line }: this renderer cannot find lines
conflict-title = { $name } changed on disk; this tab has unsaved changes
conflict-keep = Keep mine
conflict-reload = Reload from disk
conflict-reloaded = Reloaded the version on disk

# The find bar.
find-browser = Find in browser
find-count = { $at }/{ $total } · { $percent }%
find-collapse = Hide replace
find-expand = Show replace
find-what = Find
find-with = Replace with
find-replace = Replace
find-replace-all = Replace all
find-previous = Previous
find-next = Next
find-close = Close
find-regex = Regular expression
find-regex-hint = Read what you typed as a .* pattern
find-whole-word = Whole word only
find-case = Match case

# The shortcut sheet. Keys in the table are catalogue keys, so the sheet cannot drift.
shortcut-sec-file = File
shortcut-sec-edit = Edit
shortcut-sec-view = View
shortcut-sec-helix = Keys (Helix layout)
shortcut-open-file = Open a file
shortcut-open-by-name = Open by name
shortcut-new-untitled = New untitled tab
shortcut-save = Save
shortcut-close-tab = Close tab
shortcut-next-tab = Next tab
shortcut-rename-tab = Rename this tab
shortcut-undo = Undo
shortcut-redo = Redo
shortcut-select-all = Select all
shortcut-indent = Indent / outdent
shortcut-find = Find
shortcut-find-replace = Find and replace
shortcut-goto = Go to line
shortcut-toggle-mode = Render / edit
shortcut-sidebar = Sidebar
shortcut-zoom = Zoom in / out
shortcut-zoom-reset = Actual size
shortcut-this-sheet = This sheet
shortcut-hjkl = left down up right (each step grows the selection)
shortcut-word-motion = to the next / previous word start, or the word end
shortcut-line-ends = start of line / end of line / first non-blank
shortcut-file-ends = top of file / end of file / line 12
shortcut-find-char = find a character in the line; repeat / backwards
shortcut-select-line = select the whole line (then d deletes it)
shortcut-delete-yank = delete / change / copy the selection
shortcut-visual-mode = select mode: motions only extend
shortcut-paste = paste after / before the selection
shortcut-insert = insert before / after, at line start / line end
shortcut-open-line = insert a new line below / above
shortcut-undo-redo = undo / redo
shortcut-select-all-keys = select everything
shortcut-escape = back to normal mode (one-character selection)
shortcut-counts = a number is a repeat count or a line number

# The View popup.
view-font = Font
view-size = Size
view-brightness = Page brightness
view-outline = Symbols
view-settings-outline = Settings outline
view-history = Message log
view-language-services = Language services
view-wrap = Wrap lines
view-fold = Fold/unfold this block
view-unfold-all = Unfold all
view-large-file = Load large files whole
view-theme = Theme
view-theme-system = Follow the system
view-keymode = Keys
view-keymode-normal = Ordinary
view-keymode-helix-hint = Keys: Helix (i inserts, Esc returns)
view-keymode-normal-hint = Keys: ordinary
view-on-top = Always on top

# The message log.
notice-clear = Clear
notice-empty = No messages yet
notice-copied = Copied that message
notice-copied-path = File address copied
notice-copy-one = Copy this message
notice-level-error = Error
notice-level-info = Notice
notice-ago-now = just now
notice-ago-seconds = { $count ->
    [one] { $count } second ago
   *[other] { $count } seconds ago
}
notice-ago-minutes = { $count ->
    [one] { $count } minute ago
   *[other] { $count } minutes ago
}
notice-ago-hours = { $count ->
    [one] { $count } hour ago
   *[other] { $count } hours ago
}
status-read-only-size =
    { $readonly } · { $large } ({ $mb } MB)

# Replace across the folder.
replace-with = Replace with
replace-all = Replace all
replace-all-hint = Change every match to the text above; nothing is guessed
replace-bad-query = Bad search pattern: { $error }
replace-nothing = Nothing to replace
replace-nothing-skipped = { $files ->
    [one] One file was skipped; nothing left to replace
   *[other] { $files } files were skipped; nothing left to replace
}
replace-skipped-file = { $name } ({ $reason })
replace-dialog-title = Replace all
replace-summary = { $files ->
    [one] { $places } matches of “{ $query }” in one file become “{ $with }”
   *[other] { $places } matches of “{ $query }” in { $files } files become “{ $with }”
}
replace-per-file = · { $name }: { $count ->
    [one] { $count } match
   *[other] { $count } matches
}
replace-more-files = { $files ->
    [one] …and one more file
   *[other] …and { $files } more files
}
replace-over-limit = More than 200 files matched; only the first 200 change
replace-skipped-line = Skipped { $line }
replace-irreversible = This cannot be undone as a whole; open files with unsaved changes were skipped
replace-go = Replace
replace-cancel = Cancel
replace-done = { $files ->
    [one] Replaced one file
   *[other] Replaced { $files } files
}
replace-failed = { $files ->
    [one] One file could not be written: { $name }: { $reason }
   *[other] { $files } files could not be written; the first is { $name }: { $reason }
}

# Theme and syntax packs.
pack-bad-json = Not valid JSON: { $error }
pack-not-object = The pack’s top level must be an object
pack-needs-name = The pack needs a name
pack-field-object = “{ $field }” must be an object
pack-field-text = “{ $field }.{ $file }” must be text
pack-unreadable = Cannot read the pack: { $error }
pack-no-root = Cannot find where the settings live
pack-shipped = “{ $file }” ships with the program; a pack may not overwrite it
pack-cannot-create = Cannot create “{ $folder }”: { $error }
pack-cannot-write = Cannot write “{ $file }”: { $error }
pack-cannot-record = Cannot record the pack: { $error }
pack-imported = Imported { $name }: { $presets ->
    [one] { $presets } preset
   *[other] { $presets } presets
}, { $syntaxes ->
    [one] { $syntaxes } syntax
   *[other] { $syntaxes } syntaxes
}
pack-missing = No such pack: { $name }
pack-cannot-write-to = Cannot write “{ $path }”: { $error }
pack-cannot-delete = Cannot delete the pack: { $error }

# Markdown editing toolbar.
md-link = Link
md-link-hint = Turn the selection into a link (Ctrl+K)
md-body = Body text
md-heading = Heading { $level }
md-bullets = Bulleted list
md-numbered = Numbered list
md-task-toggle = Toggle task item
md-link-menu = Link…
md-table = Table
md-insert-table = Insert a { $rows } × { $cols } table
md-table-size = { $rows } × { $cols } table
md-row-below = Add a row below
md-row-remove = Delete this row
md-col-left = Add a column on the left
md-col-remove = Delete this column
md-align-left = Align left
md-align-center = Centre
md-align-right = Align right
md-reflow = Lay the page out again from what the file says now

# Right-click menu on the text.
menu-undo = Undo
menu-redo = Redo
menu-copy = Copy
menu-cut = Cut
menu-paste = Paste
menu-select-all = Select all
menu-fold-block = Fold this block
menu-unfold-all = Unfold all
menu-save = Save
menu-close-tab = Close tab

# Helix key hints.
hx-file = Open a file…
hx-buffers = Switch buffer…
hx-yank = Copy to the clipboard
hx-paste = Paste from the clipboard
hx-close-list = Close this list
hx-goto-start = Go to the start of the file
hx-goto-end = Go to the end of the file
hx-line-start = Go to the start of the line
hx-line-end = Go to the end of the line
hx-first-nonspace = Go to the first non-blank character
hx-match = Jump to the matching bracket
hx-surround-add = Surround the selection
hx-surround-remove = Remove the surrounding pair
hx-surround-replace = Replace the surrounding pair
hx-select-inside = Select inside the brackets
hx-select-around = Select the brackets too

# Saving.
save-not-text = This file is not text, so there is nothing to save
save-not-loaded = This file has not finished loading; save it once it is in
save-archive-member = This is a member of an archive and cannot be saved on its own
save-changed-on-disk = The file changed on disk; save again to overwrite that change
save-done = Saved { $path }
save-settings-reloaded = Settings reloaded
save-failed = Save failed: { $error }
save-untitled = Untitled
save-as-failed = Save as failed: { $error }

# Unsaved changes and read-only views.
unsaved-title = Unsaved changes
unsaved-in-archive = in an archive
unsaved-cost-window = { $count ->
    [one] Closing the window loses the change in one file.
   *[other] Closing the window loses the changes in { $count } files.
}
unsaved-cost-tab = Closing this tab loses its changes.
unsaved-save-all = Save all (S)
unsaved-save = Save (S)
unsaved-dont-save = Don’t save (D)
unsaved-cancel = Cancel (Esc)
readonly-refused = { $reason }: to edit, pick an editable configuration on the left
readonly-big = Opened read-only because the file is large
readonly-forced = Large file forced read-only
readonly-view = This view is read-only
readonly-big-chip = Large file ({ $megabytes } MB) opened read-only · click the configuration on the right to edit

# Window buttons and tab menu.
win-close-app = Close the program (every tab closes)
win-maximize = Maximize / restore
win-minimize = Minimize
tab-rename = Rename
tab-copy-path = Copy file address
tab-path-hint = Right-click to copy
tab-close = Close

# JSON, images, the mode strip, links and zoom.
json-bad-at = Line { $line }, column { $column }: { $reason }
json-more-hidden = …and { $hidden ->
    [one] one more item
   *[other] { $hidden } more items
} not expanded
json-copy-path = Copy path
json-copy-value = Copy value
pic-image = Image
pic-caption = Caption
pic-caption-hint = What the image shows
pic-url = Address
pic-url-hint = The image’s path or web address
dialog-replace = Replace
dialog-insert = Insert
dialog-cancel = Cancel
strip-mode-normal = Normal
strip-mode-extend = Extend
strip-mode-insert = Insert
strip-mode-hint = Keys: Helix, { $name } mode. i inserts, Esc returns to normal; see Help → Shortcuts
strip-crlf-hint = Click to switch the line ending
strip-config-hint = Click to choose the configuration
side-link = Link
side-text = Text
side-url = Address
side-url-hint = Link to an existing web page
zoom-hint = Current zoom: 100% is one image pixel per point
zoom-out = Zoom out by a quarter, down to 10%
zoom-in = Zoom in by a quarter, up to 400%
zoom-fit = Actual size
zoom-fit-hint = Back to 100%: one image pixel per point

# Notices about files, backups and sessions.
notice-link-missing = That link points at a file that is not there: { $path }
notice-shortcut-missing = The shortcut points at a place that is not there: { $path }
notice-shortcut-unreadable = Cannot read where this shortcut points: { $path }
notice-folder-opened = Opened the folder
notice-renamed = Renamed to { $name }
notice-rename-failed = Rename failed: { $error }
notice-rename-exists = The destination file already exists; it was not overwritten.
notice-restored-backup = Restored { $path } from the crash backup
notice-restored-buffers = { $count ->
    [one] Restored one unsaved buffer
   *[other] Restored { $count } unsaved buffers
}
tab-untitled = Untitled
tab-restored-buffer = Restored buffer
tab-restored-origin = Restored: { $origin }
skip-dirty = unsaved changes
skip-unreadable = could not read it
skip-not-text = not text
session-over-limit = { $over ->
    [one] one tab over the limit of { $max }
   *[other] { $over } tabs over the limit of { $max }
}
session-missing-files = { $missing ->
    [one] the file of one tab is gone
   *[other] the files of { $missing } tabs are gone
}
session-some-lost = The last session lost { $count ->
    [one] one tab
   *[other] { $count } tabs
}: { $list }
list-sep = { ", " }

# Panels, the find bar, the binary page and the software-render notice.
outline-close = Close
outline-contents = Contents
outline-title = Symbols · { $count ->
    [one] one entry
   *[other] { $count } entries
}
outline-empty = This file has no declarations to list
outline-line = line { $line }
find-hint = Search in the folder
find-scanning = { $count -> 
    [one] 1 match
   *[other] { $count } matches
} · searching…
find-none = Nothing in the text or the names matches “{ $query }”
find-done = { $count ->
    [one] 1 match
   *[other] { $count } matches
} · { $files ->
    [one] one file
   *[other] { $files } files
}
binary-title = This looks like a binary file
binary-not-text = Its bytes are not text, so there is nothing here to edit.
binary-hint = You can look at the bytes in hexadecimal, or pick a configuration that renders it.
binary-hex = Hex view
binary-pick = Choose configuration…
notice-no-settings-file = This machine has no settings file to open
notice-software-render = No usable GPU driver; drawing in software with WARP (slow). Use --software or renderer = software

# Tool labels, quick open, drops, replaces and the table shape line.
family-mono = Monospace
family-serif = Serif
family-sans = Sans-serif
family-custom = System font
tool-goto = Go to line
tool-find = Find
tool-wrap = Wrap
quick-title = Quick open
quick-hint = Type a file name…
quick-none = No matching file · Esc closes
quick-keys = ↑↓ choose · Enter opens · Esc closes
drop-one = Drop to open this file
drop-many = Drop to open these { $count } files
drop-opened-one = Opened the dropped file
drop-opened-many = Opened { $count } dropped files
rename-hint = Type a new file name and press Enter (Esc cancels)
notice-read-only-view = Read-only view: switch to a configuration that can edit
notice-no-zoom = This configuration has no zoom to adjust
replace-one-left = Replaced one · { $left } left
replace-count = Replaced { $count ->
    [one] one
   *[other] { $count }
}
replace-all-done = Replaced all { $count ->
    [one] one
   *[other] { $count }
}
find-file-lines = The file has only { $lines ->
    [one] one line
   *[other] { $lines } lines
}
csv-shape = { $rows } rows × { $columns } columns
csv-shape-truncated = { $rows } rows × { $columns } columns (only the first { $max } rows are shown)
csv-editing-cell =   ·  Editing this cell: Enter confirms, Esc cancels
csv-cell-at =   ·  row { $row }, column { $column } · Ctrl+C copies
tool-tip = { $name } ({ $keys })
notice-external-changed = { $count ->
    [one] One tab was changed on disk; saving would overwrite the outside change
   *[other] { $count } tabs were changed on disk; saving would overwrite the outside changes
}
notice-reloaded-external = Reloaded { $count ->
    [one] one file changed outside
   *[other] { $count } files changed outside
}
find-regex-partial = Regex: searched the first { $mb } MB so far; Enter searches the whole file
notice-bad-regex = Invalid regex: { $error }
enc-binary = Binary
enc-lossy = UTF-8 (lossy)
page-zoom = Zoom %
svg-in-archive = SVG inside an archive cannot be shown yet
svg-failed = The SVG could not be rendered: { $error }
image-in-archive = Images inside an archive cannot be shown yet
hex-empty = This file is empty
hex-unreadable = These bytes could not be read: { $error }
md-link-text = link text
md-column-header = Column { $n }
open-missing = { $path } could not be opened: the file does not exist
shell-no-window = Could not open a window: { $error }
shell-no-surface = This window cannot be drawn in software: { $error }
save-failed-unsaved = { $name } was not saved; the window stays open
save-failed-reason = { $name } was not saved: { $reason }; the window stays open
editable-now = Editable now: the whole file is loaded ({ $mb } MB, about { $ms } ms, about { $mem } MB of memory)
fold-marker = ⋯ { $hidden } lines
member-unreadable = Could not read this member: { $error }
busy-reflow = Re-laying out { $done } of { $rows } rows
busy-layout = Adjusting the layout…
busy-loading = Loading { $mb } MB · { $pct }%
complete-symbol = Symbol
complete-word = Word
complete-keyword = Keyword
complete-builtin-title = Word completion
complete-manual = Manual
complete-auto = Automatic
recent-empty = (no file opened yet)
shortcuts = Shortcuts
probe-compile = The query did not compile: { $error }
rename = Rename
rename-enter = Rename (Enter)
cancel-esc = Cancel (Esc)
window-moved = Moved the window to near byte { $byte } (a large file is edited in a window; go-to-line and find move it for you)
frame-skipped = Internal error: this frame was skipped (details in %TEMP%\silens-panic.log)

config-default = Default
config-readonly = Read-only
config-table = Table
config-hex = Hex
config-image = Image
aspect-render = read-only
aspect-edit = edit
json-parse-failed = JSON could not be parsed: { $error }
outline-untitled = Untitled
md-code-language = Language

# The line-ending and character-count parts of the status strip.
strip-eol-hint = Click to choose the line ending
strip-eol-crlf = Windows (CRLF)
strip-eol-lf = Unix (LF)
status-chars = { $count } chars
strip-encoding-hint = Click to choose the encoding
status-encoding-read = Read the file again as { $name }
status-encoding-save-as = Edited, so { $name } applies when saving


# Settings page
settings-title = Settings
settings-switch-on = On
settings-switch-off = Off
settings-group-appearance = Appearance
settings-group-editor = Editor
settings-group-window = Window
settings-group-keys = Keyboard
settings-group-session = Session
settings-group-configuration = Configuration
settings-search = Search settings
settings-reload = Reload settings
settings-restore = Restore defaults
settings-reset-one = Restore default
settings-restore-confirm = Restore all settings to this interface's defaults? The current settings.conf is kept once as settings.conf.bak. Unsaved documents are untouched.
settings-restore-yes = Restore defaults
settings-reloaded = Settings reloaded
settings-reload-failed = Could not reload settings; the previous settings are still in use
settings-save-invalid = Settings were not saved: fix the problems listed below
settings-file-changed = The settings file changed on disk. Click Reload settings to apply it.
settings-restored = Settings restored to defaults
settings-repaired = Settings file repaired and reloaded
settings-repaired-draft = Settings document repaired; save to apply
settings-repair-clean = The settings file is already complete
settings-repair-missing = There is no settings file to repair
settings-repair-failed = Could not repair the settings file
settings-indentation = Indentation
settings-tab-width = Tab width
settings-indent-tabs = Insert tabs instead of spaces
settings-renderer = Renderer
settings-restart-note = The renderer applies after restarting.
view-mica = Mica background
view-theme-name = Theme pack
view-theme-pack = Enable theme pack
view-font-file = Typeface file
view-sidebar-open = Show sidebar
view-sidebar-width = Sidebar width
view-tools = Toolbar buttons
view-theme-light = Light
view-theme-dark = Dark
config-outline = Outline

menu-file-reload_settings = Reload settings
menu-file-repair_settings = Repair settings
menu-file-restore_defaults = Restore defaults

settings-font-file-hint = Font file (.ttf / .otf)
settings-number-range = Enter a number from { $min } to { $max }.
settings-number-whole = Enter a whole number from { $min } to { $max }.
settings-pick-file = Choose file…
settings-pick-folder = Choose folder…
settings-font-file-filter = Fonts (*.ttf;*.otf)
settings-note-appearance = **Changes take effect when you save.** Theme follows the system until you choose `light` or `dark`.
settings-note-editor = **These options affect how documents are shown and edited**, including `indentation`, toolbar buttons, and large files.
settings-note-window = **The sidebar and window appearance** are remembered for the next launch.
settings-note-keys = Shortcuts apply while a document has focus. **Save** after changing them; separate multiple combinations with commas.
settings-guide = Need more help? Read [Getting started](https://github.com/5-6-1/silens/blob/main/README.md), the [documentation](https://github.com/5-6-1/silens/blob/main/docs/README.md), or [report a problem](https://github.com/5-6-1/silens/issues).
settings-line-error = Line { $line }: { $message }
settings-required-missing = Missing required setting: { $name }

settings-hint-key_mode = Key handling mode: normal is the default binding, helix adds Helix-style selection.
settings-hint-lsp-enabled = Global switch for language services; each project is still approved separately.
settings-hint-lsp-inlay_hints = Show inferred types and parameter names from the language server.
settings-hint-lsp-on_type_formatting = Ask the language server to format the document while typing.
settings-hint-lsp-semantic_colors = Colour tokens using the language server's semantic information.
settings-hint-font_size = Font size in pixels (6-96); applies immediately.
settings-hint-font = Preset font family index (0-3); applies immediately.
settings-hint-wrap = Wrap long lines instead of scrolling horizontally; applies immediately.
settings-hint-auto_load_large = Load large files whole automatically; when off they open read-only until confirmed.
settings-hint-mica = Use the Windows Mica translucent background (saved settings only).
settings-hint-tab_width = Width of one tab in spaces (1-16).
settings-hint-indent_tabs = Insert tab characters instead of spaces when pressing Tab.
settings-hint-theme = Follow the system theme, or force light or dark; applies immediately.
settings-hint-lang = Interface language; auto follows the system and changes apply immediately.
settings-hint-theme_name = Theme pack name; used only when Enable theme pack is on.
settings-hint-theme_pack = Apply this theme pack over the light/dark palette when enabled.
settings-hint-brightness = Page brightness offset (-20 to 20); 0 leaves it unchanged.
settings-hint-renderer = Rendering backend, effective next launch: auto, glow, wgpu or software.
settings-hint-font_file = Custom font file (.ttf/.otf) path; empty uses built-in fonts.
settings-hint-sidebar_open = Show the sidebar when the window opens.
settings-hint-sidebar_width = Sidebar width in pixels (140-480).
settings-hint-tools = Toolbar button names separated by commas; empty uses the default buttons.

# Shortcut recorder
settings-shortcut-record = Record
settings-shortcut-clear = Clear
settings-shortcut-listening = Press a key combination… Esc cancels
settings-shortcut-conflict = Also bound to { $name }.
settings-shortcut-replace = Replace
settings-shortcut-cancel = Cancel

# Language services
lsp-status-on = on
lsp-status-could-not-start = could not start
lsp-status-stopped = stopped
lsp-status-starting = starting
lsp-status-needs-approval = needs approval
lsp-status-indexing = indexing
lsp-status-ready = ready
lsp-status-failed = failed
lsp-failure-unexpected = The language server exited unexpectedly.
lsp-failure-timeout = The language server did not respond in time.
lsp-status-counts = Errors: { $errors } · Warnings: { $warnings }
lsp-panel-intro = External language servers are optional and off by default.
lsp-panel-trust = Servers may execute code from the project. Only enable projects you trust.
lsp-panel-enable = Enable language services
lsp-panel-open-editable = Open an editable source file in a supported language.
lsp-panel-target = Language: { $language } · Project: { $project }
lsp-panel-command = Command: { $command }
lsp-panel-approve = Enable for this project
lsp-panel-retry = Retry server
lsp-panel-stop = Stop server
lsp-panel-start = Start server
lsp-panel-start-failed = Could not start: { $message }
lsp-panel-status = Status: { $status }
lsp-panel-status-message = Status: { $status } — { $message }
lsp-panel-log = Server log
lsp-panel-diagnostics = Diagnostics: { $count }
lsp-panel-shortcuts-1 = F12 definition · Ctrl+K hover · Ctrl+Space completion · Shift+F12 references
lsp-panel-shortcuts-2 = Ctrl+Shift+I format · F2 rename · Ctrl+. code actions
lsp-popup-hover = Hover information
lsp-popup-completion = Completion
lsp-popup-locations = Locations
lsp-popup-references = References
lsp-popup-implementations = Implementations
lsp-popup-actions = Code actions
lsp-popup-close = Esc closes
lsp-popup-hint = ↑/↓ choose · Enter apply · Esc close
lsp-rename-title = Rename symbol
lsp-rename-hint = New name
lsp-rename-confirm = Rename
lsp-rename-live-hint = Type a new name · Enter to rename · Esc to cancel
lsp-severity-error = error
lsp-severity-warning = warning
lsp-severity-info = info
lsp-severity-hint = hint
lsp-notice-no-server = No language server is running for this file
lsp-notice-applied = Applied
lsp-notice-request-failed = request failed
lsp-notice-no-hover = No hover information here
lsp-notice-no-definition = No definition found
lsp-notice-no-references = No references found
lsp-notice-already-formatted = Already formatted
lsp-notice-tab-closed = The tab to be formatted was closed
lsp-notice-formatted = Formatted
lsp-notice-renamed = Renamed
lsp-notice-nothing-to-rename = Nothing to rename
lsp-notice-no-completions = No completions
lsp-notice-no-actions = No applicable code actions
lsp-notice-no-changes = No changes
lsp-notice-action-made-no-edit = This action made no edit
lsp-notice-command-no-name = This command has no name
lsp-notice-new-name-first = Type a new name first
lsp-notice-timeout = { $name } did not answer { $method }
lsp-notice-stopped = { $name } stopped: { $reason }
lsp-notice-exit-code = (exit { $code })
lsp-panel-inlay-hints = Inlay hints
lsp-panel-inlay-hints-hint = Show inferred types and parameter names beside the code.
lsp-panel-semantic-colors = Semantic colors
lsp-panel-semantic-colors-hint = Use Rust semantic tokens to distinguish parameters, fields, methods and types.
lsp-panel-on-type-formatting = Format while typing
lsp-panel-on-type-formatting-hint = Ask the language server to format on supported trigger characters.
lsp-panel-quick-fix = Quick Fix
lsp-popup-signature = Signature help
lsp-signature-hint = Current parameter is highlighted · Esc closes
lsp-rename-preview-title = Rename preview
lsp-codeaction-preview-title = Code action preview
lsp-notice-stale = The file changed after these edits were prepared. Nothing was applied.
lsp-notice-no-implementations = No implementations found
lsp-notice-no-type-definition = No type definition found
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
