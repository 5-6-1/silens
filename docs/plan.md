# 规划：把 Markdown 收进框架

Phase 0–2 已全部落地，这里是收口记录；未做的只剩下一节「待做」。

## 一、属性模型（已定）

只读配置 = `Render`；编辑配置 = `Render` + `Edit`。`editable` 只表示源文件可被改，**不表示身体是文本**。
Markdown 是编辑配置，身体是页面；`Mode` 只决定这一次能不能改。契约细节见 [framework.md](framework.md)。

## 二、已落地

| 阶段 | 内容 |
|---|---|
| 0 | 残留删除、release 视觉基线、gate 记数 |
| 1 | `Render::byte_at/pos_of`、`Configure` 六个能力钩子、`View::editable`、`OverlayScope`、三段式顺位 |
| 2 | `configure/plain/{render,body,input,apply}` 与 `configure/markdown/{map,format,table,task,toolbar,side}`；`Host` 端口；键位由配置 `key_mode()` 决定；底部条模式字样问生效模式 |

Phase 2 那八条（属性两值化、`body()` 单路径、渲染路径去 Markdown 知识、底部条归位、
`app/helix/*` 迁入 `configure/plain/keys/`、卡片归位、链接对话框改配置浮层、守卫补齐）逐条对照过代码：
`Aspect::Both` 与 `presents/edits/renders` 已删，`body()` 里没有 `editor_body` 这一岔，
`src/app/helix/` 已不存在，`src/app/` 下已无 `markdown_*` 模块。守卫 6 条见 framework.md 第六节。

## 三、待做

Markdown 页面自身的功能不再是本文件的范围——它在 [markdown-edit.md](markdown-edit.md) 里逐项记录。
这一节只记跨配置的边界，以及**本文件曾经列过、现在可以划掉**的条目，免得后来人把它当待办：

- 块会话（点块 → raw `TextEdit`）：**已被页面投影编辑器取代**，不再做。
- 表格单元格编辑（原地、不浮层）：**已可用，无需新代码**——光标落在格子上，打字就是替换那段字节。
- 任务框点击翻转：**已可用**（`Command::Task` → `markdown::task::toggle`）。
- 代码栏着色：**已可用**（`flow_code.rs` 走 `text::highlight::highlighter().job(...)`，主题取自 `Palette::syntax`）。

真正还没做的只有三项，都在页面里，见 markdown-edit.md 的「下一步」：拖选到视口边缘时自动滚动、
表格对齐（`TableAlign` 有命令与 `table::align`，**没有界面入口**）、代码块语言行与正文之间的空隙再对一次基线。

## 四、每次提交的流程

`cargo fmt --check` → `cargo clippy --all-targets --locked -- -D warnings` → `cargo test --locked` 全绿 →
自有 `.rs` ≤350 行 → `git commit -F`（消息文件放 `%TEMP%`，首行 Conventional Commits ≤50 字）→
release 构建 + `--cmd`/真鼠标复核并留截图 → 还原 `%APPDATA%\just-open\settings.conf`、删崩溃备份与 `未命名`。

失败即红的用例随每个改动一起进；没有「测试先绿、实现随后」。
