# 规划：把 Markdown 收进框架（Phase 0–2），以及之后

## 零、属性模型

只读配置 = `Render`；编辑配置 = `Render` + `Edit`。`editable` 只表示源文件可被改，**不表示身体是文本**。Markdown 是编辑配置，身体是页面；`Mode` 只决定这一次能不能改。

## 一、已完成（HEAD `90b1b52`，gate 7 lib + 937 bin）

- 阶段 0：残留删除、release 视觉基线（`%TEMP%\baseline\page-top.png` 是唯一视觉基准）、gate 记数。
- 阶段 1：`Render::byte_at/pos_of`、`Configure` 六个能力钩子、`View::editable`、`OverlayScope`、三段式顺位、`viewer_body` 字段清点（决定扩 `View`，不脱离 `App`）。
- 阶段 2 已搬：`configure/plain/{render,body,input,apply}`；`configure/markdown/{map,format,table,task,toolbar,side}`；`Host` 端口（`tab/frame/apply/open/next_tab/previous_tab/notice/set_parameter/plain_text_body`）；键位来源由配置 `key_mode()` 决定；底部条模式字样改问生效模式；右键 bug 修复并有三条用例（PR #b7f7a9a）。
- 守卫 6 条已立（见 `docs/framework.md` 第六节）。

## 二、Phase 2 剩余（按落地顺序，整块做，不再切片）

> 2026-11-28 现状：**本节 1–8 全部已落地**，逐条对照过代码：`Aspect::Both` 与 `presents/edits/renders`
> 已删；`body()` 里没有 `editor_body` 这一岔；`src/app/helix/` 目录已不存在（键表在
> `configure/plain/keys/`）；底部条与输入行在 `configure/plain/strip.rs`；卡片在
> `configure/plain/overlays.rs`；链接对话框由 `MarkdownConfigure::overlays` 画（`markdown/side.rs`）；
> `src/app/` 下已无 `markdown_*` 模块。下文保留为当时的落地说明，勿当待办。

### 1. 属性两值化

- 删 `Aspect::Both` 与 `presents/edits/renders`；`Aspect` 只剩 `只读`（`Render`）/ `编辑`（`Edit`）+ 标签。
- `MarkdownConfigure::aspect()` → 编辑；`editable()` → `true`（已有）。
- 删 `MarkdownRender::body` 里「`frame.editable` 就 `plain_text_body`」的错误分支：Markdown 只有页面一个身体。
- `view_config` / `edit_config` 双份与 `resolved_config_for(index, mode)` 的按侧解析一起删：一个标签一个配置，`mode` 只表示只读/可改。
- **验收**：`.md` 选 Markdown → 一个面、是页面，`Mode::View` 时只读；默认配置 → 文本视图。`aspect_tests` 里钉旧法的三条改写。
- **回滚**：单 commit，`git revert` 即回到本段之前。

### 2. `body()` 单路径

- `body()` 只剩：`tabs.is_empty()` → 空态；目录 → 目录；否则 `CONFIGURES[cfg].render(doc)` 的身体（`body` 或 `draw`）。
- 删 `editor_body` 这一岔（`text_body` / `draws_text_in_place` 已在 `ddbe6a0` 删除）。
- **验收**：结构测试断言 `render.rs` 的 `fn body` 体内不再出现 `editor_body`；帧级用例覆盖「默认 → 文本」「Markdown → 页面」「图片 → 图片」。

### 3. 渲染路径去 Markdown 知识

- `render_body` 去掉 `View.source`（缓冲文本通道）；缓冲只由 `body()` 在 `cfg.editable()` 时建立。
- **验收**：`render/renderer.rs` 里 grep 不到 `source`/`ensure_buffer`。

### 4. 底部条与提示行归位

- 底部条 + `/` `:` `"` 输入行 + pending 行 → `configure/plain/strip.rs`，经 `Configure::strip()` 交出片段；外壳只画框。
- **验收**：`app/ui/status_strip.rs` 不再含模式/提示行知识；帧级用例对比基线截图逐像素一致。

### 5. 66 个 `app/helix/*` 迁入 `configure/plain/keys/`

- 键表、卡片状态、命令解析随之迁移；`App` 只保留 `Host` 与文件生命周期。
- **验收**：`app/` 下无 `helix_` 模块；tutor 套件（`gui_tutor_*`）全绿；`--cmd keys` 复核。

### 6. Helix 卡片归位

- Space / `g` / `:` / picker / 寄存器 / match 卡片改由 `plain/overlays.rs` 用 `OverlayScope::card` 画。
- **验收**：卡片测试（`gui_card_tests`）全绿；卡片位置与外观与基线一致。

### 7. 链接对话框改配置浮层

- `MarkdownConfigure::overlays()` 用 `scope.modal` 画，外壳只负责「有 modal 就不画身体」。
- **验收**：`ctrl_k` 用例仍绿，且 `app/ui/overlays.rs` 不再出现链接对话框的字样。

### 8. 守卫补齐

- `body()` 单路径；
- 三段式顺位的帧级用例（配置 modal 抬头时身体不画）；
- `app/` 下无 `markdown_` 模块名（含目录扫描）。

## 三、Phase 3 边界（不在当前 goal）

- 块会话：点击任意块 → 该块换成 raw `TextEdit`（`BlockId = (tab, source_epoch, start_line)`，不用内容哈希）→ 提交进 `doc.session(true/false)` 一步 undo。
- 表格单元格编辑 + 表下克制的工具条（`+行/+列/删行/删列/对齐`）。
- 任务框点击翻转（`markdown_task::toggle` 已有实现，等挂回命中区）。
- 代码栏着色（复用 `syntect` 的 `theme_for(palette)` + `Palette::syntax`，这是本阶段唯一登记的视觉变化）。

## 四、每次提交的流程

`cargo fmt --check` → `cargo clippy --all-targets --locked -- -D warnings` → `cargo test --locked` 全绿 → 自有 `.rs` ≤350 行 → `git commit -F`（消息文件放 `%TEMP%`，首行 Conventional Commits ≤50 字）→ release 构建 + `--cmd`/真鼠标复核并留截图 → 还原 `%APPDATA%\just-open\settings.conf`、删崩溃备份与 `未命名`。

失败即红的用例随每个改动一起进；没有「测试先绿、实现随后」。
