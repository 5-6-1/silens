# silens

<p align="center">
  <a href="https://github.com/5-6-1/silens"><img alt="GitHub source" src="https://img.shields.io/badge/source-GitHub-181717?style=flat-square&amp;logo=github&amp;logoColor=white"></a>
  <a href="https://gitee.com/e5-6-1/silens"><img alt="Gitee mirror" src="https://img.shields.io/badge/mirror-Gitee-C71D23?style=flat-square"></a>
  <a href="#install"><img alt="Windows 10 and 11" src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D4?style=flat-square"></a>
  <img alt="Rust stable" src="https://img.shields.io/badge/Rust-stable-EA6C13?style=flat-square&amp;logo=rust&amp;logoColor=white">
  <a href="LICENSE-GPL"><img alt="GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-2E8B57?style=flat-square"></a>
  <img alt="Preview 0.2" src="https://img.shields.io/badge/preview-0.2-orange?style=flat-square">
</p>

<p align="center"><strong>A native, lightweight editor and viewer for text, code, configuration and logs.</strong><br>
Written in Rust with egui/eframe. No WebView, no bundled runtime, no background service.</p>

<p align="center">
  <img src="docs/screenshots/markdown.webp" alt="silens rendering a Markdown page with a document outline, formatted table, code block and task list" width="920">
</p>
<p align="center"><sub>Rendered Markdown with a generated outline — edit the source in place without leaving the page.</sub></p>

<p align="center"><b>English</b> · <a href="./README.zh-CN.md">简体中文</a></p>

> **Status:** early 0.x preview, currently the 0.2 line. The editor is usable for everyday work, but
> formats, configuration and behaviour can still change between minor releases. Keep another copy of
> important files. The viewer/editor, tabs, Helix key mode, folds, wrapping, search, sessions, crash
> snapshots, `--cmd` and `--mcp` are implemented. Settings is a normal configuration that any `.conf`
> file can select.

## What it handles

| Workload | What silens gives you |
|---|---|
| **Markdown** | Rendered reading view with a generated outline, tables, task lists and in-place source editing. |
| **Code, configs, logs** | Syntax highlighting, line numbers, folds, wrapping, find/replace and an optional Helix normal mode. |
| **Language servers** | Optional external LSP, off by default. Per-project approval, diagnostics, hover, completion with snippets, signature help, navigation, formatting, live multi-cursor rename and code actions; see [`docs/lsp.md`](./docs/lsp.md). |
| **CSV / TSV** | Editable tables with keyboard navigation, inline cell editing and clipboard support. |
| **Other files** | Read-only views for JSON, SVG and images; a hex view for arbitrary binaries; folder and ZIP member browsing. |
| **Large files** | A read-only memory-mapped view opens immediately; with the default settings, editors load in the background after a short idle pause. |
| **Automation** | One loopback command channel, also exposed as MCP tools over JSON-RPC; useful for editors, scripts and agents. |

Office documents are not parsed or previewed. Files with no extension, or with any supported suffix,
can be assigned a configuration explicitly.

## A closer look

| Code and configuration | Native settings |
|:---:|:---:|
| ![Rust source in silens with syntax highlighting, line numbers and fold markers](docs/screenshots/code.webp) | ![silens settings page with a navigable outline and native-looking cards](docs/screenshots/settings.webp) |
| Syntax highlighting, line numbers, folding and Helix mode. | Searchable settings, editable configuration and inline shortcut recording. |

Both portraits were taken in a narrow, tall window. silens is happy as a long vertical notepad — the
outline, counts and scroll region keep their place while the text simply gets more room.

<p align="center">
  <img src="docs/screenshots/inventory.png" alt="silens showing an editable CSV table with modules, owners, status and coverage" width="820">
</p>
<p align="center"><sub>CSV opens as a real editable table — move with the keyboard, select a cell, edit in place.</sub></p>

All screenshots show the application running its own release-facing UI. The small example documents
used for the captures live in [`docs/showcase/`](./docs/showcase/).

## Install

The distribution is a zip: unzip it and run `silens.exe`. There is no installer, service or bundled
runtime. It needs Windows 10/11 x64 and, on a machine that has never run a C/C++ program, the
Microsoft Visual C++ 2015–2022 redistributable (`VCRUNTIME140.dll`).

```powershell
Expand-Archive .\silens-0.2.1-windows-x64.zip -DestinationPath .\silens
.\silens\silens.exe .\README.md
```

Settings, backups and the control file live in `%APPDATA%\silens\`; legacy recovery snapshots live
in `%LOCALAPPDATA%\silens\recovery\`. Multiple windows are allowed, but `--cmd` and `--mcp` drive
only the most recently started one. See [`docs/install.md`](./docs/install.md) for installation,
data locations and uninstall steps.

## Large files

Files at or above 32 MiB first open through a read-only memory map. With the default
`settings.auto_load_large = true`, silens loads the whole file after a short idle pause (about 350
ms without input) and then opens it as an editable document, subject to the memory guard. Set
`auto_load_large = false` to keep large files read-only through the mapped view; choosing a
read-only configuration has the same effect. Large-file mode is about responsiveness, not a promise
that arbitrarily large files fit in memory.

## Build and run

Requires the stable Rust toolchain pinned in `rust-toolchain.toml`.

```powershell
.\scripts\run.ps1        # debug build and run
.\scripts\release.ps1    # optimized build; prints binary size against the 30 MB budget
cargo run                # plain cargo also works
cargo build --release
```

## Checks

Run the repository gate before sending a change:

```powershell
.\scripts\check.ps1
```

It checks formatting, runs Clippy with warnings denied, and runs the tests. `-Fix` formats instead
of checking; `-SkipTests` skips tests. The underlying commands are:

```powershell
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

GitHub Actions runs the same gate on `windows-latest` for pushes to `main` and pull requests.
The suite includes model/unit tests, headless frame tests and the Helix tutorial. Two benchmark tests
are ignored by default. `src/runtime/limits_tests.rs` also enforces the source-size budget and
checks that pixel-to-row geometry stays in the geometry module. Tests passing is a regression signal,
not a substitute for checking the visible result in the app; [`docs/README.md`](./docs/README.md)
lists the engineering rules and their current reference points.

## Control channel and MCP

A running window answers commands on a loopback channel, so scripts and tests can drive it without
the mouse:

```powershell
silens --cmd status          # e.g. status<TAB>1:1<TAB>3 lines<TAB>LF<TAB>24 B<TAB>4 chars
silens --cmd open <path>     # opens a tab
silens --cmd read            # prints the buffer
```

`status` is a tab-separated record of the active tab, not a translated sentence. Exact commands and
reply formats are in [`docs/control.md`](./docs/control.md). `silens --mcp` serves JSON-RPC over
stdio and maps each tool to one of those commands, so there is one API. MCP resource URIs use the
`silens://` scheme (`silens://tabs`, `silens://active`, `silens://text`, `silens://matches`).

A second window is allowed, but only one instance can be driven: whichever started last owns
`control.txt`; see [`docs/install.md`](./docs/install.md).

## Layout and conventions

```
src/                  application code
scripts/              developer scripts and fixture generators
docs/                 engineering documentation; start at docs/README.md
  screenshots/        real application captures used in the READMEs
  showcase/           small example files used for those captures
tests/fixtures/       samples used by decoder, renderer and archive tests
vendor/               patched upstream crates and the text model
```

- Edition 2024, stable Rust, LF in the repository.
- Code, comments, identifiers and commit messages are English; design documents are Chinese.
- Conventional Commits: `<type>: <subject>`, imperative, at most 50 characters.
- Prefer std; new dependencies and their costs are recorded in
  [`docs/dependencies.md`](./docs/dependencies.md).

The full contributor rules are in [`docs/conventions.md`](./docs/conventions.md).

## Helix mode

The Helix key mode follows `hx 25.07.1`. What matches, where silens deliberately differs, and what
is not implemented are listed in [`docs/helix-parity.md`](./docs/helix-parity.md); the reference
notes on hx itself are in [`docs/helix-model.md`](./docs/helix-model.md).

## License

GPL-3.0-or-later. See [`LICENSE-GPL`](./LICENSE-GPL).

The text model (`vendor/zed/text`, `rope`, `clock`) is GPL-3.0-or-later, so distributed builds are
GPL works. Our own source remains additionally available under MIT OR Apache-2.0
([`LICENSE-MIT`](./LICENSE-MIT), [`LICENSE-APACHE`](./LICENSE-APACHE)).
