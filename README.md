# silens

[English](./README.md) | [简体中文](./README.zh-CN.md)

Source: [GitHub](https://github.com/5-6-1/silens) (primary) · [Gitee mirror](https://gitee.com/e5-6-1/silens)

A lightweight native viewer and editor for text and files. Written in Rust with egui/eframe; no
WebView.

silens is built for plain-text work: code, configuration, logs and Markdown. Markdown opens as a
rendered page with in-place source editing, and CSV/TSV open as editable tables. JSON, SVG and images
have read-only views; other binary files have a hex view; folders and archives such as zip open as
member lists. Office documents are not parsed or previewed.

> **Status:** early 0.x preview, currently the 0.2 line. The editor is usable for everyday work, but
> formats, configuration and behaviour can still change between minor releases. Keep another copy of
> important files. The viewer/editor, tabs, Helix key mode, folds, wrapping, search, sessions, crash
> snapshots, `--cmd` and `--mcp` are implemented. A file with no extension or with any supported
> suffix can be assigned a configuration explicitly; settings is a normal configuration for `.conf`.

## Install

The distribution is a zip: unzip it and run `silens.exe`. There is no installer, service or bundled
runtime. It needs Windows 10/11 x64 and, on a machine that has never run a C/C++ program, the
Microsoft Visual C++ 2015–2022 redistributable (`VCRUNTIME140.dll`). Settings, backups and the
control file live in `%APPDATA%\silens\`; legacy recovery snapshots live in
`%LOCALAPPDATA%\silens\recovery\`. Multiple windows are allowed, but `--cmd`/`--mcp` drive only the
most recently started one. See [`docs/install.md`](./docs/install.md) for installation, data
locations and uninstall steps.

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
stdio and maps each tool to one of those commands, so there is one API.

A second window is allowed, but only one instance can be driven: whichever started last owns
`control.txt`; see [`docs/install.md`](./docs/install.md).

## Layout and conventions

```
src/                  application code
scripts/              developer scripts and fixture generators
docs/                 engineering documentation; start at docs/README.md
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
