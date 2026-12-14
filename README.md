# silens

A lightweight, native file viewer and editor. Pure Rust (egui / eframe), no webview.

Primary targets are plain-text formats (code, config, logs, Markdown); Office files are
supported as "good enough to read" structured previews, not as pixel-faithful reproductions.

> **Status:** the viewer and editor are implemented. One window, tabs, and a text file or a
> folder as the only two entry kinds. A file opens on the edit side; the render side follows the
> configured format (Markdown, CSV, JSON, SVG, image, zip). Helix key mode, folds, wrapping,
> search, sessions and crash snapshots are in place, along with a `--cmd` control channel and a
> `--mcp` server over the same commands. The Helix port follows `hx 25.07.1`; what it matches and
> what it deliberately leaves out is in [`docs/helix-parity.md`](./docs/helix-parity.md).

Scope, non-goals and acceptance criteria live in [`本项目.md`](./本项目.md) (Chinese).

## Install

The distribution is a zip: unzip it and run `silens.exe`. No installer, no service, no
runtime. It needs Windows 10/11 x64 and, on a machine that never ran a C/C++ program, the
Microsoft Visual C++ 2015–2022 redistributable (`VCRUNTIME140.dll`); settings, backups and the
control file live in `%APPDATA%\silens\`. Two windows may run at once, but `--cmd`/`--mcp`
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
`src/limits_tests.rs` is part of the suite, so the 350-line budget and the "only `geometry.rs`
turns pixels into rows" rule fail a test the moment a change crosses them.

`src/gui_caret_tests.rs` checks the caret against the frame it was painted in, not against the
model: fifty key sequences, each asserting that the block's left edge is the left edge of the glyph
it covers. `--cmd view` cannot answer that question — it reports the model, which is exactly what
was right while the pixels were wrong.

`cargo test --locked gui_tutor` runs hx's own tutorial as a checklist: one case per exercise,
fixed keys with the effect the real `hx 25.07.1` produces (see `src/gui_tutor_tests.rs`). Both
chapter suites pass, so the checklist is part of the gate rather than an ignored list.

## Control channel and MCP

A running window answers commands on a loopback channel, so scripts and tests can drive it
without touching the mouse:

```powershell
silens --cmd status          # "1:1  ·  3 行\tUTF-8  ·  LF  ·  24 B"
silens --cmd open <path>     # opens a tab
silens --cmd read            # prints the buffer
```

The whole list is in [`docs/control.md`](./docs/control.md). `silens --mcp` speaks JSON-RPC
over stdio and formats every tool into one of those commands, so there is only one API.

A second window is allowed, but only one instance can be driven: whichever started last owns
`control.txt`, and the earlier one takes it back only after the later one is gone. See
[`docs/install.md`](./docs/install.md#单实例语义不阻止但只有一个能被驱动).

## Layout

```
src/                  application code
scripts/              developer scripts (PowerShell) and the fixture generator
docs/                 engineering docs; start at docs/README.md
tests/fixtures/       sample files for decoding / rendering / container traversal
本项目.md              product specification (Chinese, author-owned)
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





