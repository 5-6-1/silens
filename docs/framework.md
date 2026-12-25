# 本项目的框架

一句话：**配置就是一个 trait 实现**。外壳不认识任何具体配置，只按 trait 问能力；一个画面里每个区域的显示，都能追到「谁画、数据从哪来」。

## 一、属性模型

只有两种属性，没有第三种：

| 属性 | 能力 | 例子 |
|---|---|---|
| 只读（`Aspect::Render`） | 只有 `Render`：能画，不能改 | 图片、SVG、JSON、十六进制 |
| 编辑（`Aspect::Edit`） | `Render` + `Edit`：能画，也能改 | 默认文本、只读文本、Markdown、CSV 表格 |

推论：**能编辑的一定能画，能画的不一定能编辑**。所以 `RenderConfigure` 是所有配置的基座，
`Configure::editable()` 才是额外的那条 Edit 能力；`Aspect` 只回答「这个配置是不是也能编辑」，
标签只有 `只读` / `编辑`。`Configure::read_only()` 是由 `aspect().edits() && !editable()`
算出来的，不允许再单独声明一个第三布尔值。

`Mode`（View / Edit）与属性不是一回事：`Mode` 说的是**这一次**在哪一面，
`opens_editing()` / `opens_rendered()` 决定一个标签默认从哪一面打开：Markdown 和 CSV 是
`Aspect::Edit`，但 Markdown 默认打开渲染页、CSV 默认打开表格。身体由配置决定，与 `Mode`
无关；`Mode` 只往 `View::editable` / `Host::Frame::editable` 里传。

## 二、契约

全部在 `src/configure/`，共六个 trait：

| 契约 | 关键方法 | 谁实现 |
|---|---|---|
| `Identity` | `name()` / `aspect()` / `suit()` / `admits()` | 八个配置 |
| `RenderConfigure: Identity` | `render(&Document) -> Option<Box<dyn Render>>`、`text()`、`loads_text()`、`is_page()`、`reads_source()`、`renders_binary()`、`opens_rendered()`、`pixel_size()`、`parameters()`、`search()`、`act()`、`any_suffix()` | 八个配置 |
| `Configure: RenderConfigure` | `editable()`、`read_only()`（派生）、`opens_editing()`、`key_mode()`、`syntax_field()`、`overlays(ctx, host)`、`document_tools(ui)` | 按需覆盖；`editable` 默认 false，其余有默认值 |
| `Render` | `draw(ui, &mut View)`、`body(ui, &mut dyn Host) -> bool`、`switch_mode()`、`goto_line()`、`current_line()`、`refreshed()`、`typed(span, len)`、`wants_repaint()`、`byte_at(pos)` | 每个身体；只读页只实现 `draw` |
| `Host` | `tab()` / `index()` / `frame()` / `apply()` / `open()` / `next_tab()` / `previous_tab()` / `notice()` / `set_parameter()` / `format_link()` / `format_picture()` / `space_action()` / `activate_tab()` / `tab_count()` / `fold()` / `plain_text_body()` | 只有 `App`（`src/app/view/layout/host.rs`） |
| `OverlayScope` | `id()` / `card()` / `modal()` | 供配置自造浮层；当前只有类型与测试，页面卡片仍由各自页面绘制 |

`CONFIGURES` 是 `[&dyn Configure; 8]` 的共享引用表（顺序：Markdown、表格、JSON、SVG、图片、
只读、默认、十六进制）。所有钩子只能取 `&self`；要跨帧保存的状态放进 `Render` 自己
（`App::render` 里缓存一份，每帧复用）。

## 三、身体的两条通道

- **只画** → `Render::draw(ui, &mut View)`。`View` 递上文档、宽度、滚动、参数、缓存、调色板、命令通道。适合需要跨帧状态的画者（缓存、语法主题）。
- **要动手** → `Render::body(ui, &mut dyn Host)`，返回 `true` 表示「我画完了」。每帧新建，所以不存跨帧状态；一切需要通过 `Host` 回到外壳（应用动作、开文件、切标签、通知、调参数、交给默认文本身体）。外壳的 `body()` 先问配置；配置不接（`false`）时才走只画分支。

写反了不是编译错误，而是丢状态或和借用检查器打架。

## 四、一个画面里各块归谁

| 区域 | 画者 | 数据 |
|---|---|---|
| 窗口边框带、Mica 遮罩 | 外壳 `app/ui/chrome/frame.rs` + `theme::band()` | 主题包 |
| 标签条 | 外壳 `app/ui/tabs/tabs.rs` | `App::tabs` / `active` |
| 菜单条（目录/文件/编辑/视图） | 外壳 `app/ui/menu*.rs` | `Action` |
| 快捷工具槽 | 外壳 `app/ui/chrome/toolbar.rs` | 设置 `tools` |
| 文档命令槽（如 Markdown 的 `H1 ≡ B I S \` 链接 ▦`） | **配置**：`app/ui/menus/menu_strip.rs` 调 `CONFIGURES[cfg].document_tools(ui)` | 配置自己 |
| 配置胶囊（`Markdown 编辑`）、`?` | 外壳 | `resolved_config()` + `aspect().label()` |
| 侧栏大纲 | 外壳画框；条目**由配置的渲染器填充** | `state.view.outline` |
| 正文 | **配置**的身体 | `Doc` 字节 + `Host::frame()` |
| 滚动条 | 外壳 | `state.view` |
| 底部条（位置/编码/EOL/字节/字符数/配置名/模式） | 默认文本身体 `configure/plain/strip.rs` | 位置 ← 文档/Helix 状态；配置名与换行/编码胶囊可点 |
| 底部提示/输入行（`/` `:` `"`、pending） | `configure/plain/hints.rs` + `configure/plain/keys/core/helix_gate.rs` | 默认文本配置 |
| 浮层：Space / `g` / `:` / picker / 寄存器 / match | 默认文本配置 `configure/plain/overlay/overlays.rs`（由 `plain/body.rs` 调用） | `Host::space_action` |
| 浮层：链接/图片对话框 | `MarkdownConfigure::overlays()`，内容在 `configure/markdown/inline/side.rs` 与 `picture.rs` | `Host::format_link` / `format_picture` |
| 未保存确认、快捷键总览、查找卡片 | 外壳 | 外壳（永不外移） |
| 通知条、忙状态 | 外壳 | 外壳 |

## 五、事件顺位

`src/app/ui/chrome/frame.rs::frame_body`：**配置浮层 → 配置身体 → 外壳浮层**。
`configuration_overlays` 调活动配置的 `overlays()`；它返回 `true` 表示有 modal，身体这一帧不画。
外壳自己的层（查找卡片、通知、未保存确认等）在身体之后画。

## 六、守卫（违约即红）

主要在 `src/configure/dispatch/aspect_tests.rs` 与各配置模块的测试里：

1. `the_shell_never_comparates_a_configuration_name`：`src/app/**.rs` 不许出现 `== "Markdown"` / `!= "Markdown"`。
2. `the_shell_names_no_configuration_module`：`src/app/` 的非测试代码不许提 `"Markdown"` 或 `markdown_`。
3. `the_formatting_strip_lives_with_the_markdown_configuration`：`configure/markdown/document/toolbar.rs` 必须存在，`app/ui/markdown_toolbar.rs` 不许存在。
4. `the_link_dialog_lives_with_the_markdown_configuration`：`configure/markdown/inline/side.rs` 必须存在，`app/view/markdown_side.rs` 不许存在。
5. `the_plain_configuration_offers_its_own_body`：默认配置必须从 `render()` 交出身体。
6. `the_strip_lives_with_the_plain_configuration`：底部条在 `configure/plain/strip.rs`，`app/ui/status_strip.rs` 不许存在。
7. `the_renderer_path_has_no_buffer_knowledge`：渲染路径里不许出现 `ensure_buffer`。
8. `the_input_gate_lives_with_the_plain_configuration`：输入门在 `configure/plain/input.rs` + `apply.rs`，`app/view/viewer_input.rs` 与 `viewer_apply.rs` 不许存在。
9. `the_shell_has_one_body_path`、`the_text_body_does_not_know_any_configuration_by_name`、`the_menu_bar_asks_the_configuration_for_its_commands`：身体分发与文档命令槽只问 trait。

## 七、目录

```
src/configure/          契约与配置
  mod.rs                CONFIGURES 注册表、Identity/RenderConfigure/Render
  edit.rs               Configure（仅编辑配置多出来的钩子）
  aspect.rs             只读 / 编辑
  host.rs               Host、TabRef、Frame
  overlay.rs            OverlayScope
  runtime/command.rs            Command、Align
  traits.rs             契约本体
  plain/                默认配置：body/apply/input/pointer/render/strip/hints/keys/overlays
  markdown/             Markdown 配置（map/page/flow/table/toolbar/side/picture…）
  csv.rs csv_cells.rs json.rs svg.rs image.rs image_size.rs text.rs hex.rs hex_select.rs
src/app/                App 状态与文本绘制库
  view/                 render.rs（选身体）、host.rs（唯一 Host）、viewer_* 绘制、links、places
  ui/                   chrome、菜单、状态、浮层调用、查找条
  edit/ find/ control/
src/text/               字体、语法、数据图片、渲染后端
src/theme/              调色板、主题包
src/i18n/               本地化目录
```

## 八、加一个配置要做的四件事

1. 实现 `Identity` + `RenderConfigure`（交出身体）。
2. 若要可编辑，再 `impl Configure` 并覆盖 `editable() -> true`、需要时 `opens_editing()` / `key_mode()`。
3. 需要工具条/键位/浮层时，覆盖 `document_tools` / `key_mode` / `overlays`。
4. 注册进 `CONFIGURES`，并给它写一条「外壳不认名字」的用例。
