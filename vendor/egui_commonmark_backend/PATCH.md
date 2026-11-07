# egui_commonmark_backend（打过补丁）

来源：crates.io `egui_commonmark_backend` **0.26.0**，上游仓库
<https://github.com/rerun-io/egui_commonmark>，许可证 MIT OR Apache-2.0（两份 LICENSE 在本目录）。

## 为什么收进来

列表标记的几何在上游不一致：`number_point` 把序号**右对齐**画在 4 个空格宽的标记框里，
`bullet_point` 却把圆点**居中**画在同一个框里。结果同级的无序列表与有序列表，文字起始 x
差出一截，看起来像没对齐。这两处都在本 crate 内，我们自己的代码改不了，所以按 `vendor/zed`
的方式收进来，只改这两处。

## 改了什么

只改 `src/elements.rs`，两处，每处都以 `PATCH(just-open)` 注释标出：

- `bullet_point`：圆点画在标记框右边缘（`rect.right() - radius`），与序号右对齐一致；
- `bullet_point_hollow`：同上（嵌套层级用的空心点）。

除此之外，文件与上游 0.26.0 一致。升级上游版本时请重新对照这两个函数。

## 上游如果修了

把同一处改动提给上游。合并后删掉本目录与 `Cargo.toml` 的 `[patch.crates-io]` 即可。
