# egui_commonmark（打过补丁）

来源：crates.io `egui_commonmark` **0.26.0**，上游仓库 <https://github.com/rerun-io/egui_commonmark>，
许可证 MIT OR Apache-2.0（两份 LICENSE 在本目录）。

## 为什么收进来

列表项的内容用 `ui.horizontal_wrapped` 从**列表的左边距**开始排版，于是折行后的第二行回到左边距、
落在圆点或序号的下方，而不是落在**文字列**下方。用户原话是"刀。直接跳到最左边"，
Quick Look / Zed 都是悬挂缩进。这个函数在本 crate 里，所以按 `vendor/zed` 的方式收进来。

## 改了什么

只改 `src/parsers/pulldown.rs` 的 `item_list_wrapping`，一处，以 `PATCH(just-open)` 注释标出：

把条目内容从一个 `ui.horizontal_wrapped(..)` 改成
`ui.horizontal_top(|ui| ui.horizontal_wrapped(..))`。外层容器从**当前光标**（也就是 `start_item`
画完标记之后的位置，即文字列）开始，内层折行流因此以文字列为左边缘 —— 折行落在文字下方。
行内排版仍然是 `horizontal_wrapped`，所以「文本 **加粗** 文本」这种混排不受影响。

## 配套改动

标记本身的几何在 `vendor/egui_commonmark_backend/PATCH.md` 里（圆点与序号右对齐、序号与文字同基线）。

## 上游如果修了

把同一处改动提给上游。合并后删掉本目录与 `Cargo.toml` 的 `[patch.crates-io]` 即可。
