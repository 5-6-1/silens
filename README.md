# silens

[English](./README.md) | [简体中文](./README.zh-CN.md)

A lightweight, native viewer and editor for text and files. Pure Rust (egui / eframe), no webview.

It is built for plain-text work: code, configuration, logs and Markdown. Markdown files open as
a rendered page with in-place source editing, and CSV/TSV files open as an editable table. JSON,
SVG and images have their own read-only views; other binary files can be inspected as a hex
dump, and directories and archive files such as zip can be browsed as a member list. Office
documents are not parsed or previewed.

> **Status:** the viewer and editor are implemented. One window, tabs, and a text file or a
> folder as the only two entry kinds. A tab opens on the side its configuration presents: plain
> text, Markdown and CSV are editable, while JSON, SVG, images and the hex view are read-only.
> Files at or above the large-file threshold open read-only through a memory map instead of
> being loaded whole. Helix key mode, folds, wrapping, search, sessions and crash snapshots are
> in place, along with a `--cmd` control channel and a `--mcp` server over the same commands.
> The Helix port follows `hx 25.07.1`; what it matches and what it deliberately leaves out is in
> [`docs/helix-parity.md`](./docs/helix-parity.md).

## Install

The distribution is a zip: unzip it and run `silens.exe`. No installer, no service, no
bundled runtime. It needs Windows 10/11 x64 and, on a machine that never ran a C/C++ program, the
Microsoft Visual C++ 2015–2022 redistributable (`VCRUNTIME140.dll`); settings, backups and the
control file live in `%APPDATA%\silens\`, and legacy recovery snapshots in
`%LOCALAPPDATA%\silens\recovery\`. Two windows may run at once, but `--cmd`/`--mcp`
drive only the last one started. All of this, plus how to uninstall, is in
[`docs/install.md`](./docs/install.md).

## Build and run

Requires the stable Rust toolchain (pinned in `rust-toolchain.toml`).

```powershell
.\scripts\run.ps1        # debug build and run
.\scripts\release.ps1    # optimized build, prints binary size against the 30 MB budget
```

Plain cargo works too:

```powershell
cargo run
cargo build --release
```

## Quality gate

One command, zero warnings:

```powershell
.\scripts\check.ps1
```

It runs `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and
`cargo test --locked`. Use `-Fix` to format instead of checking, `-SkipTests` for a quick pass.

Equivalent raw commands:

```powershell
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

GitHub Actions runs that same gate on `windows-latest` for every push to `main` and every
pull request (`.github/workflows/ci.yml`). The gate is green; keep it that way before each
commit. The suite is about 1,500 cases
across the library and binary targets; the only ignored cases are the two benchmarks.
`src/runtime/limits_tests.rs` is part of the suite, so the 350-line budget and the "only `geometry.rs`
turns pixels into rows" rule fail a test the moment a change crosses them.

`src/gui/editing/gui_caret_tests.rs` checks the caret against the frame it was painted in, not against the
model: fifty key sequences, each asserting that the block's left edge is the left edge of the glyph
it covers. `--cmd view` cannot answer that question — it reports the model, which is exactly what
was right while the pixels were wrong.

`cargo test --locked gui_tutor` runs hx's own tutorial as a checklist: one case per exercise,
fixed keys with the effect the real `hx 25.07.1` produces (see `src/gui/commands/gui_tutor_tests.rs`). Both
chapter suites pass, so the checklist is part of the gate rather than an ignored list.

## Control channel and MCP

A running window answers commands on a loopback channel, so scripts and tests can drive it
without touching the mouse:

```powershell
silens --cmd status          # e.g. "status<TAB>1:1<TAB>3 lines<TAB>LF<TAB>24 B<TAB>4 chars"
silens --cmd open <path>     # opens a tab
silens --cmd read            # prints the buffer
```

`status` is a tab-separated record of the active tab, not a translated sentence: its fields are
the left-side position and line count, the line ending, the size and character count, and
optionally the bytes on disk. The full list and the exact reply formats are in
[`docs/control.md`](./docs/control.md). `silens --mcp` speaks JSON-RPC over stdio and formats
every tool into one of those commands, so there is only one API.

A second window is allowed, but only one instance can be driven: whichever started last owns
`control.txt`, and the earlier one takes it back only after the later one is gone. See
[`docs/install.md`](./docs/install.md#单实例语义不阻止但只有一个能被驱动).

## Layout

```
src/                  application code
scripts/              developer scripts (PowerShell) and the fixture generator
docs/                 engineering docs; start at docs/README.md
tests/fixtures/       sample files for decoding / rendering / container traversal
```

## Conventions

- Edition 2024, stable toolchain, LF in the repository and the working tree.
- Code, comments, identifiers and commit messages are English; design docs are Chinese.
- Conventional Commits, `<type>: <subject>`, imperative, at most 50 characters.
- Dependencies: std first; anything new is recorded in [`docs/dependencies.md`](./docs/dependencies.md).

The full set lives in [`docs/conventions.md`](./docs/conventions.md).

## License

GPL-3.0-or-later. See [`LICENSE-GPL`](./LICENSE-GPL).

The text model (`vendor/zed/text`, `rope`, `clock`) is GPL-3.0-or-later, so a distributed build
is a GPL work; this program says so instead of claiming otherwise. Our own source stays
additionally available under MIT OR Apache-2.0 ([`LICENSE-MIT`](./LICENSE-MIT),
[`LICENSE-APACHE`](./LICENSE-APACHE)) for anyone taking a piece of it out of the tree.
