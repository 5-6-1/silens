# Vendored from Zed

These crates are taken from [zed-industries/zed](https://github.com/zed-industries/zed) at
commit `db43f05e398036f08e544c03cbc068216c7a0aaa`, so that `just-open` can use a proven text
model (rope, anchors, transactions, undo, patches) instead of maintaining its own.

## What was changed

Only the manifests. Zed's crates inherit edition, licence, lints and every dependency from its
workspace, so they cannot build outside that repository. For each crate:

- `edition.workspace` became `edition = "2024"`;
- every `dep.workspace = true` became an explicit version or a `path` to the crate next door;
- `[lints] workspace = true`, `publish.workspace` and every `[dev-dependencies]` entry were
  removed (the test helpers pull in `gpui`, which is not vendored);
- feature lists were emptied, because the features only add test support.

**No source file was modified.** `src/*.rs` is byte-identical to upstream.

## Licences

| crate | licence |
|---|---|
| `text`, `rope`, `clock` | GPL-3.0-or-later |
| `sum_tree`, `collections`, `gpui_util`, `ztracing`, `ztracing_macro`, `zlog` | Apache-2.0 |

The full texts are in `LICENSE-GPL` and `LICENSE-APACHE` (copied from the same commit).

Because `text`, `rope` and `clock` are GPL-3.0-or-later, distributing a build of `just-open`
means the whole work must be GPL-3.0-or-later. Personal use carries no such obligation, but any
public release does.

## Why these crates

`text::Buffer` gives the parts that are genuinely hard and genuinely easy to get wrong: a rope
with anchors, transactions with Lamport clocks, undo/redo, and change notifications. What is
*not* included is Zed's editor widget (`crates/editor`), which depends on `gpui` — so input
handling, layout and painting remain this project's own code.
