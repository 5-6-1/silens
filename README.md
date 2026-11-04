# just-open

A lightweight, native file viewer and editor. Pure Rust (egui / eframe), no webview.

Primary targets are plain-text formats (code, config, logs, Markdown); Office files are
supported as "good enough to read" structured previews, not as pixel-faithful reproductions.

> **Status:** early scaffolding. The file classifier, project tooling and test corpus
> exist; the viewer itself is not implemented yet.

Scope, non-goals and acceptance criteria live in [`本项目.md`](./本项目.md) (Chinese).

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

No CI is configured yet; `scripts/check.ps1` is the single entry point a future CI would
call. The gate is green; keep it that way before each commit.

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

MIT OR Apache-2.0, at your option. See [`LICENSE-MIT`](./LICENSE-MIT) and
[`LICENSE-APACHE`](./LICENSE-APACHE).
