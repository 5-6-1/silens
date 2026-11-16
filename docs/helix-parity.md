# Helix keys in just-open

`key.mode = helix` (or `视图 → 键位 → Helix`) makes the editor read keys the way
[Helix](https://helix-editor.com) does. This file says what matches `hx 25.07.1`, what is
simplified, and what is deliberately absent, section by section against `hx --tutor`.

The rule used throughout: the cursor in normal mode **is** a one-character selection, `w`/`b`/`e`
extend that selection, and `d`/`c`/`y` act on it. A key that only moves a bare caret would be
wrong here even if it looks familiar from vim.

## Matches hx

| tutor | keys | notes |
|---|---|---|
| 1.1 | `h` `j` `k` `l` | moving collapses the selection back to one character |
| 1.2–1.4 | `x` `d` | `x` takes the whole line, `d` deletes the selection |
| 1.5 | `i` `a` `I` `A` `o` `O` `Esc` | `Esc` returns to normal mode |
| 2.1 | `w` `b` `e` | word motions extend; `W` `B` `E` use WORDs (whitespace only) |
| 3.x | digits, `;`, `X`, `v` | counts, collapse to one character, extend up a line, select mode |
| 4.1 | `u` `U` | undo / redo |
| 4.2 | `y` `p` `P` | yank keeps the selection; `p` pastes after it |
| 6.x | `f` `F` `t` `T` | in-line find, `t` stops before the character |
| 7.x | `J` `>` `<` | join lines, indent / dedent |
| 8.1 | `"` | opens the register card (the registers themselves are not implemented yet) |
| 9.x | `gg` `G` `gh` `gl` `gs` | file start / end, line start / end, first non-blank |
| 10.x | `%` | whole file |
| — | `Space` | opens the command card (open file, save, undo, redo) |

## Simplified

- Registers: one paste buffer plus the system clipboard. `"` shows a card, but only the default
  register and the clipboard are wired.
- Search: the find bar is still `Ctrl+F`; `/` `?` `n` `N` are not bound.
- Macros (`q`, `Q`), multi-cursor (`C`, `s`, `,`), match mode (`m`), surround and the pickers that
  need an index of the workspace are not there.

## Deliberately absent

`gd` `gD` `gr` `gi` (goto definition, references, rename), diagnostics, code actions and the
languageserver-backed pickers need a language server. They stay out of the cards rather than
pretending to work. If LSP arrives it will be a plugin that only answers questions and never takes
over editing.

## Tests

- `src/app/helix_tests.rs` — the translator and the edit it produces, key by key.
- `src/gui_helix_tests.rs` — the same keys through `viewer_body`, which is where a key can silently
  stop reaching the translator.
- `src/gui_helix_menu_tests.rs` — the cards.
