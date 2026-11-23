# 本项目的框架

一句话：**配置就是一个 trait 实现**。外壳不认识任何具体配置，只按 trait 问能力；一个画面里每个区域的显示，都能追到「谁画、数据从哪来」。

## 一、属性模型

只有两种属性，没有第三种：

| 属性 | 能力 | 例子 |
|---|---|---|
| 只读 | 只有 `Render`：能画，不能改 | 图片、SVG、JSON、CSV |
| 编辑 | `Render` + `Edit`：能画，也能改 | 默认文本、Markdown |

推论：**能编辑的一定能画，能画的不一定能编辑**。所以 `RenderConfigure` 是所有配置的基座，`Configure::editable()` 才是额外的那条 Edit 能力；`Aspect` 只回答「这个配置是不是也能编辑」，标签只有 `只读` / `编辑`。

`Mode`（只读 / 可改）与属性不是一回事：`Mode` 说的是**这一次**允许不允许改，属性说的是这个配置**有没有**改的能力。身体由配置决定，与 `Mode` 无关；`Mode` 只往 `View::editable` / `Host::Frame::editable` 里传。

## 二、六个契约

全部在 `src/configure/`。

| 契约 | 关键方法 | 谁实现 |
|---|---|---|
| `Identity` | `name()` / `aspect()` / `read_only()` / `suit()` / `admits()` | 七个配置 |
| `RenderConfigure: Identity` | `render(&Document) -> Option<Box<dyn Render>>` | 七个配置 |
| `Configure: RenderConfigure` | `editable()` / `tools()` / `strip()` / `key_mode()` / `overlays()` / `document_tools(ui)` | 按需覆盖，默认空 |
| `Render` | `draw(ui, &mut View)`、`body(ui, &mut dyn Host) -> bool`、`byte_at(pos)`、`pos_of(byte)` | 每个身体 |
| `Host` | `tab()` / `frame()` / `apply()` / `open()` / `next_tab()` / `previous_tab()` / `notice()` / `set_parameter()` / `plain_text_body()` | 只有 `App`（`src/app/view/host.rs`） |
| `OverlayScope` | `id()` / `card()` / `modal()` | 供配置自造浮层 |

`CONFIGURES` 是 `[&dyn Configure; 7]` 的共享引用表，所以所有钩子只能取 `&self`；要跨帧保存的状态放进 `Render` 自己（`App::render` 里缓存一份，每帧复用）。

## 三、身体的两条通道

- **只画** → `Render::draw(ui, &mut View)`。`View` 递上文档、宽度、滚动、参数、缓存、调色板、命令通道。适合需要跨帧状态的画者（缓存、语法主题）。
- **要动手** → `Render::body(ui, &mut dyn Host)`，返回 `true` 表示「我画完了」。每帧新建，所以不存跨帧状态；一切需要通过 `Host` 回到外壳（应用动作、开文件、切标签、通知、调参数、交给默认文本身体）。

写反了不是编译错误，而是丢状态或和借用检查器打架。

## 四、一个画面里各块归谁

| 区域 | 画者 | 数据 |
|---|---|---|
| 窗口边框带、Mica 遮罩 | 外壳 `app/ui/frame.rs` + `theme::band()` | 主题包 |
| 标签条 | 外壳 `app/ui/tabs.rs` | `App::tabs` / `active` |
| 菜单条（目录/文件/编辑/视图） | 外壳 `app/ui/menu*.rs` | `Action` |
| 快捷工具槽 | 外壳 `app/ui/toolbar.rs`；配置可用 `tools()` 接管自己的 | 设置 `tools` |
| 文档命令槽（如 Markdown 的 `H1 ≡ B I S \` 链接 ▦`） | **配置**：`menu.rs` 调 `CONFIGURES[cfg].document_tools(ui)` | 配置自己 |
| 配置胶囊（`Markdown 编辑`）、`?` | 外壳 | `resolved_config()` + `aspect().label()` |
| 侧栏大纲 | 外壳画框；条目**由配置的渲染器填充** | `state.view.outline` |
| 正文 | **配置**的身体 | `Doc` 字节 + `Host::frame()` |
| 滚动条 | 外壳 | `state.view` |
| 底部条（位置/选区/编码/EOL/字节/配置名/模式） | 外壳 `app/ui/status_strip.rs` | 位置与选区 ← `helix_state`；模式字 ← `helix_run::enabled`（生效模式） |
| 底部提示/输入行（`/` `:` `"`、pending） | 现为外壳 `status_hints.rs` + `helix_gate.rs` | 归 `configure/plain/strip.rs`（Phase 2 待搬） |
| 浮层：Space / `g` / `:` / picker / 寄存器 / match | 现为外壳 `app/helix/*` | 归 `configure/plain/overlays.rs`（待搬，经 `scope.card`） |
| 浮层：链接对话框 | 内容 `configure/markdown/side.rs`；调用与关闭现由 `app/ui/overlays.rs` | 归 `MarkdownConfigure::overlays()` 的 `scope.modal`（待搬） |
| 未保存确认、快捷键总览 | 外壳 | 外壳（永不外移） |
| 通知条、忙状态 | 外壳 | 外壳 |

## 五、事件顺位

`src/app/ui/frame.rs::frame_body`：**配置浮层 → 配置身体 → 外壳浮层**。配置浮层报出「有 modal」时身体不画（`configuration_overlays` 返回 `true`）。

## 六、守卫（违约即红）

1. `the_shell_never_comparates_a_configuration_name`：`src/app/**.rs`（除 `*_tests.rs`）不许出现 `== "Markdown"` / `!= "Markdown"`。
2. `the_formatting_strip_lives_with_the_markdown_configuration`：`configure/markdown/toolbar.rs` 必须存在，`app/ui/markdown_toolbar.rs` 不许存在。
3. `the_link_dialog_lives_with_the_markdown_configuration`：`configure/markdown/side.rs` 必须存在，`app/view/markdown_side.rs` 不许存在。
4. `the_plain_configuration_offers_its_own_body`：默认配置必须从 `render()` 交出身体。
5. `the_renderer_path_has_no_buffer_knowledge`：渲染路径里不许出现 `ensure_buffer`。
6. `the_input_gate_lives_with_the_plain_configuration`：输入门在 `configure/plain/`，`app/view/viewer_input.rs` 不许存在。
7. 待补：`body()` 单路径；配置浮层三段式的帧级用例。

## 七、目录

```
src/configure/          契约与配置
  mod.rs                CONFIGURES 注册表、Identity/RenderConfigure/Render
  edit.rs               Configure、Tool、StripPiece
  aspect.rs             只读 / 编辑
  host.rs               Host、TabRef、Frame
  overlay.rs            OverlayScope
  command.rs            Command、Align
  plain/                默认配置：render/body/input/apply
  markdown/             Markdown 配置：mod(map,format,table,task,toolbar,side)
  text.rs csv.rs json.rs image.rs svg.rs
src/app/                App 状态与文本绘制库
  view/                 render.rs（选身体）、host.rs（唯一 Host）、viewer_* 绘制
  ui/                   chrome、菜单、底部条、浮层调用
  edit/ helix/ find/ control/
```

## 八、加一个配置要做的四件事

1. 实现 `Identity` + `RenderConfigure`（交出身体）。
2. 若是编辑配置，加 `impl Configure` 并覆盖 `editable() -> true`。
3. 需要工具条/键位/浮层时，覆盖 `document_tools` / `key_mode` / `overlays`。
4. 注册进 `CONFIGURES`，并给它写一条「外壳不认名字」的用例。
