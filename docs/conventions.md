# 工程约定

## 语言

- 代码、注释、doc comment、标识符、提交信息、脚本输出：英文。
- 设计文档与工程文档：中文。
- README：英文与简体中文两个镜像版本；改功能、安装或检查方式时同时更新两者。

## 工具链与格式

- Edition 2024，stable 工具链，组件见 `rust-toolchain.toml`。
- 换行一律 LF（`.gitattributes` + `.editorconfig` 保证）；不要引入 CRLF 文件。
- 缩进、行宽、`rustfmt` 行为由 `rustfmt.toml` 决定。改它等于全库重排，单独一次提交。

## 质量门

提交前跑：

```powershell
.\scripts\check.ps1
```

它依次执行并汇总：

1. `cargo fmt --check`
2. `cargo clippy --all-targets --locked -- -D warnings`
3. `cargo test --locked`

要求零警告。**例外**：确实无法避免的 lint 用带原因的 `#[expect(...)]`，不要用裸
`#[allow(...)]` 压掉。

两条硬约束：

- **测试数只增不减**：删测试或让它变绿之前先问清楚为什么。
- **每个自有 `.rs` ≤ 350 行**（`vendor/` 除外）：超了按职责拆文件，不要靠注释挤。

## 窗口尺寸

- 首次打开的推荐窗口为 575×695 逻辑点（200% 缩放下为 1150×1390 物理像素）：约占
  1560×1040 逻辑屏幕的 37% 宽、67% 高，高度占比对齐参考记事本截图。
- 有横向需求时可以加宽，纵向保持约 695 逻辑点（200% 下约 1390 物理像素）。
- agent 做真实 GUI 验证时使用该尺寸（或等价缩放），不要用过大或极端的窗口。

## 渲染器

- `auto` 当前解析为 wgpu/D3D12。`software`（CPU 自绘）与 `glow`（OpenGL）是可选路径，可在
  设置页、`--software`、`SILENS_RENDERER=…` 显式选择；`software` 也可以成为默认值
  （2027-01-02 用户解除“默认渲染器不得设为 software”的约束）。
- 调整默认渲染器时同时评估内存与交互手感（software 有整屏重绘代价），并用实测数据说明
  取舍，不以单一内存指标替代对手感的评估。

## 提交

- Conventional Commits：`<type>: <subject>`，祈使句英文，subject 不超过 50 字符。
- `type` 只用：`feat` `fix` `refactor` `perf` `docs` `test` `build` `chore`。
- 一次提交只做一件事；格式化、重命名、逻辑改动不要混在一起。
- body 用英文，按 72 列折行；说明"为什么"，不复述 diff。
- **上传必须由用户直接授权**：未得到用户在当前对话中的直接、明确表达，不得向 GitHub、Gitee
  或任何远端推送分支、tag、release、PR 或任何内容。历史授权、默认同意和沉默都不算新的授权；
  本地提交不受此限。
- 只有获得上述授权后才推送。公开仓库以 GitHub（`origin`）为主，Gitee（`gitee`）是同步镜像；
  获批推送代码或文档时，要同时更新二者并确认分支指向同一个提交，只推一个不算完成。tag 与
  release 资源不会因 push 自动同步，需要时单独核对两个站点。

## 依赖

- std 优先；能自己写清楚的小逻辑不要引 crate。
- 新增依赖必须先写进 [dependencies.md](dependencies.md)：用途、替代方案、体积/编译代价。
- 优先 `default-features = false`，只开用到的 feature。
- 自有代码按 `MIT OR Apache-2.0` 提供；分发二进制因 vendored Zed 文本模型而整体按
  `GPL-3.0-or-later` 发布（见 README 的 License）。新依赖必须与本次分发的 GPL 义务相容；
  不确定就查 crate 的 `Cargo.toml`，并在 `dependencies.md` 记下许可证。
- 依赖升级单独提交，别混在功能改动里。

## 测试

- 单元测试和被测模块同文件，放 `#[cfg(test)] mod tests`。
- 需要真实文件的测试用 `tests/fixtures/`；大文件用 `scripts/make-fixtures.py` 生成到
  `tests/fixtures/generated/`（已 gitignore）。
- 测试不要依赖网络、系统时间、当前用户目录。

## 文档

- 产品行为变化：先写清约定（README 或对应文档），再改代码。
- 不可逆或会反复争论的取舍：写一条 ADR，放 `docs/decisions/`。
- 文档里的数字（体积、耗时）必须注明测量日期与测量方式。

## 不提交

`target/`、`dist/`、`tests/fixtures/generated/`、`.idea/`、`.agents/` 草稿、本地临时文件。
见 `.gitignore`。
