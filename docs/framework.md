# 配置框架

**配置就是一个 trait 实现。** 外壳按能力询问配置，不按配置名字分支；每个区域的显示、输入和
保存都能追到唯一的负责者。本页描述契约；文件位置以仓库现状为准。

## 属性

只有两种属性：

| 属性 | 能力 | 例子 |
|---|---|---|
| `Aspect::Render` | 能画，不能改 | 图片、SVG、JSON、十六进制、只读 |
| `Aspect::Edit` | 能画，也能改 | 默认文本、Markdown、CSV/TSV、设置 |

`Configure::editable()` 表示额外具有编辑能力；`read_only()` 由 `aspect().edits() && !editable()`
派生，不另存第三个布尔。`Mode` 是「这一帧在哪一面」，不是第三种属性：Markdown 和 CSV 属于
`Edit`，但默认分别开在渲染页和表格；`opens_editing()` / `opens_rendered()` 决定默认面。

## 契约

契约在 `src/configure/dispatch/`，共五个 trait：

| 契约 | 职责 |
|---|---|
| `Identity` | `name()`、`aspect()`、`suit()`、`admits()`：名字、属性与接受的后缀 |
| `RenderConfigure: Identity` | `render(&Document)`、`text()`、`loads_text()`、`is_page()`、`reads_source()`、`renders_binary()`、`parameters()`、`search()`、`act()` 等呈现与参数声明 |
| `Configure: RenderConfigure` | `editable()`、`opens_editing()`、`key_mode()`、`syntax_field()` 等编辑声明；编辑能力由 `Render` 的同名实现回答壳层询问 |
| `Render` | `draw(ui, &mut View)`、`wants_text_body` / `wants_conf_form`、`overlays()`、`document_tools()`、切换面、刷新、光标/输入衔接等身体操作 |
| `Host` | 外壳交给身体的受限接口：应用命令、打开文件、切标签、通知、调参数、焦点等 |

`OverlayScope` 是 `configure/rendering/overlay.rs` 里的内部浮层辅助类型，不是公开契约。
`CONFIGURES` 是 `[&dyn Configure; 8]` 的共享引用表，顺序为 Markdown、CSV 表格、JSON、SVG、
图片、设置、默认、十六进制；常量 `SETTINGS_CONFIG = 5`、`PLAIN_CONFIG = 6`。只读不是独立配置，
它是默认配置的 `readonly` 参数与标签页只读守卫的组合。第一个承认后缀的配置胜出，手动选择或
后缀映射可覆盖自动结果。声明类钩子取 `&self`，绘制与交互钩子取 `&mut self`；跨帧缓存放在
`App::render` 持有的 `Render` 对象里。

## 身体的两条通道

- **只画**：`Render::draw(ui, &mut View)`。`View` 提供文档、宽度、滚动、参数、缓存、调色板
  与命令通道；可保存跨帧渲染状态。设置表单是其中一个特例：`wants_conf_form()` 让外壳先把
  设置表单状态准备好，再交给它绘制。
- **借外壳动手**：`wants_text_body()` 回答这一帧的正文是不是默认文本身体；是则由外壳从
  标签状态中取出文档与编辑状态交给 `configure::plain::show` 绘制。其余副作用只能通过
  `Host` 或 `Command` 回到外壳，不得直接改别的标签或写盘。

写反了通常不是编译错误，而是丢状态、借用冲突或一帧里重复应用输入。

## 一个画面归谁

| 区域 | 负责者 |
|---|---|
| 窗口边框带、Mica 遮罩 | 外壳 `app/ui/chrome/` 与 `theme::band()` |
| 标签条、主菜单（目录/文件/编辑/视图）、配置胶囊、`?` | 外壳 `app/ui/` |
| 快捷工具槽、文档命令槽 | 外壳给位置，配置通过 `document_tools()` 自报命令 |
| 侧栏大纲 | 外壳画框与拖拽；条目录由配置的渲染器填充 |
| 正文、正文滚动 | 选中配置的身体；滚动状态归外壳 |
| 底部条与提示/输入行 | 默认文本配置 `configure/plain/`（包括配置、换行、编码胶囊） |
| Space / `g` / `:` / 选择器 / 寄存器等浮层 | 各自配置；默认文本的在 `configure/plain/overlay/` |
| 设置卡片、目录、草稿保存 | 设置配置 `configure/conf/` 与 `app/ui/settings_*.rs`，使用通用文档与表单控件 |
| 未保存确认、通知、查找卡片、模态外壳 | 外壳 |

设置不是独立页面：任意 `.conf` 都能选用设置配置，其缓冲、草稿、保存路径与其他文档共用同一套
文档模型。`is_settings_tab` 只用于「这是不是程序自己的设置文件」的语义（例如全局设置重载），
不得用它决定是否读取编辑器缓冲、是否转卡片或保存到哪。

## 事件顺序

`app/ui/chrome/frame.rs::frame_body` 每帧按 **配置浮层 → 配置身体 → 外壳浮层** 执行。
配置的 `overlays()` 返回 `true` 表示有模态，身体本帧不画；查找、通知、未保存确认等外壳浮层
总在身体之后。打开的文档缓冲区是普通编辑、设置卡片、切配置与保存的唯一来源；不得从磁盘重读
旧文本覆盖未保存内容，也不得把 `Doc::dirty` 写回成磁盘状态。
`app/view/render/render.rs` 将每帧的 `Command` 队列排空并交回外壳，需要重绘时主动请求。

## 守卫

契约测试在 `src/configure/dispatch/aspect_tests.rs`、`handlers_tests.rs` 与各配置测试中：

1. 外壳不比较配置名字，不点名具体配置模块。
2. 工具栏、链接对话框等留在家配置目录，不搬到 `app/ui/`。
3. 默认文本配置给出自己的身体，输入门与底部条住在 `configure/plain/`。
4. 渲染路径不持有或重建文档缓冲区。
5. 身体分发与命令槽只问 trait；八项注册配置能力齐全。
6. 设置配置与普通文档遵守同一条缓冲/草稿/保存路径；按字段名或文件名写死控件的回归由设置测试阻止。

## 加一个配置

1. 实现 `Identity` 与 `RenderConfigure`，声明接受的后缀、是否可编辑、参数与呈现方式。
2. 需要编辑时实现 `Configure`，覆盖 `editable() -> true` 以及需要的 `opens_editing()`、`key_mode()`。
3. 工具条或浮层通过 `document_tools()`、`overlays()` 返回；资源与解析归属该配置。
4. 注册到 `CONFIGURES`（同步常量索引与文档的配置清单），补「普通文件可选它」、外壳不认名字、
   渲染/编辑/保存往返的测试。不要为某一个文件名或语言写特判。
