# just-open 的代码结构

这份文档只讲"谁负责什么、边界在哪、哪些是刻意的"。判断代码是否放错文件时，先看这里。
数字（行数上限、测试数、体积）会变，规则与边界不轻易变。

## 一句话

**一帧布局（frame）= 一个正文视图（viewer）+ 一个编辑模型（doc，下面是 Zed 的 rope）+ 一组格式配置（configure）+ 每个配置自己的排版（typography）。**

存储只有一种：`vendor/zed` 里的 `text::Buffer`（rope + 锚点 + 事务 + 撤销）。我们自己的
`text_source` / `text_rope` / `doc_lines` / `rope_view` 都已删除；`doc.rs` 只剩一层适配，把模型的
字节偏移换成绘制需要的字符列。

## 模块图

```
main.rs                    入口装配：App 结构、new()、main()
lib.rs                     把 app/ 与 configure/ 暴露成库，供测试与 bench 使用
├── app/
│   ├── frame.rs           一帧的顺序：标题栏 → 菜单 → 查找栏 → 正文 → 状态栏 → 缩放区
│   ├── viewer.rs          唯一的正文入口：可见范围、横向/纵向偏移、底纹、滚动条、绘制调度
│   │   ├── viewer_settings.rs   ViewSettings / ViewOutcome（两侧共用的输入，一帧的输出）
│   │   ├── viewer_apply.rs      唯一的输入门：IME → 键盘 → 指针 → 完成输入法帧
│   │   ├── viewer_input.rs      键盘、剪贴板、IME 的具体事件处理
│   │   ├── viewer_hit.rs        Canvas + 点击反查（视觉行 → 行/段/列）+ 拖拽越界滚动
│   │   ├── viewer_wheel.rs      滚轮解码（纵向与横向）
│   │   ├── viewer_scroll.rs     右侧滚动条（轨道 + 可拖动滑块）
│   │   ├── viewer_xscroll.rs    横向滚动：最宽可见行、跟随光标、底部滚动条
│   │   ├── viewer_rows.rs       画可见行（折行时一段一条），着色按整行 job 切片
│   │   ├── viewer_selection.rs  选区底纹：按字符区间画，不按整行
│   │   ├── viewer_cues.rs       当前行底纹、缩进参考线、括号框、查找命中、光标 x
│   │   ├── viewer_metrics.rs    真实字体度量：前缀宽度、字符列、折行用的字宽
│   │   └── viewer_cache.rs      每行排版缓存（键含文本、字体、颜色、行高）
│   ├── wrap.rs                  折行模型：字符宽度（Measured）+ 行内切分
│   ├── wrap_map.rs              折行索引：视觉行 ↔（行, 第几段），增量建立、编辑修补
│   ├── doc.rs                   编辑模型适配：光标 / 选区 / 输入 / 撤销（字节偏移）
│   │   └── doc_tests.rs         模型测试（字符列、中文、行尾、查找预算）
│   ├── editor_model.rs          直接面向 text::Buffer 的一层（锚点、事务、预编辑）
│   ├── render.rs                渲染侧：选配置、给 View、执行命令；body_size/font/wrap 在这里
│   ├── editor.rs                无编辑器格式的守卫，以及交给 viewer 的交接点
│   ├── files.rs                 打开 / 保存 / 另存 / 重命名
│   ├── documents.rs             标签生命周期、外部变更、重载、持久化
│   ├── session.rs               会话恢复 + 崩溃快照
│   ├── find.rs                  查找/替换（整篇，带预算与缓存）
│   ├── status.rs                状态栏（含折行索引进度）、换行符转换
│   ├── typography.rs            字体族（等宽/衬线/无衬线/系统字体）与 FontId 映射
│   ├── typography_panel.rs      排版面板 + 字体选择器（点击即生效）
│   ├── fonts.rs                 字体栈：四族 + CJK/符号回退 + 系统字体文件
│   ├── font_names.rs            读字体自己的家族名（解析 name 表，无依赖）
│   ├── menu.rs / tabs.rs / sidebar*.rs / overlays.rs / quick.rs / actions.rs
│   ├── bench.rs / probe.rs      测量与启动探针（见"探针"一节）
│   └── window.rs                渲染侧用的窗口视图（整篇在模型里，窗口只服务预览/状态）
├── configure/               一个格式一个文件 + CONFIGURES 注册表
│   ├── image.rs             图片：交给 egui 的图片加载器，缩放与滚动
│   └── typography.rs        每个配置都有的三个参数：size / font / wrap
├── types/                   文档、来源、类型识别
├── theme.rs                 两套调色板 + 派生色（命中色从选区派生）
├── highlight.rs             syntect 封装（整行上色，可按字符区间切片）
└── settings.rs              设置与持久化（含每个配置的排版）
```

## 五条边界（违反了就会出 bug）

### 1. 绘制只有一条路径

`viewer::view` 画一切：行号、正文、选区、光标、命中底色、缩进参考线、括号框、两个滚动条。
**渲染侧与编辑侧的区别只有一个 `editable: bool`**，不是两套画法。`viewer_parity_tests.rs` 用
同一进程里画两遍再比对画笔收到的东西，来守住这一点（截图做不到这件事）。

### 2. 输入只有一个门

`viewer_apply::apply` 是**唯一**让输入碰到文档的地方：先把 IME 事件应用成文档区间，再交给
键盘（含剪贴板），最后 `end_input_frame`。它只在 `current_pass_index() == 0` 时运行，因为 egui
一帧可能跑多趟。**任何"顺手在这里再调一次 X"都会造成重复输入** —— 输入法文字翻倍、粘贴翻倍
都是这么来的。

### 3. 模型就是文件

`window` 里的窗口只服务渲染侧预览与状态栏。**编辑模型始终持有整篇文件**，所以任何**写**操作
都直接写模型文本；`save` 写模型，按文件原本的 CRLF/LF 还原行尾。

| 操作 | 现在的做法 |
|---|---|
| 保存 | 写模型文本，按原文件的行尾还原 |
| 替换全部 / 单条替换 | 在模型上做（`replace_range`） |
| 换行符转换 | 整篇转换后交给模型 |
| 查找 | 整篇（输入时带预算，回车搜全文件） |

### 4. 几何与字宽只有一处出处

- 行高 / 行号宽 / 可见行范围：`text_util`。
- 行在屏幕上的 y：`text_util::row_y`（**f64、相对首个可见行**；用 f32 从文档顶部算，4 百万行处
  步进是 8 点，行距就会"扭曲"）。
- 光标与命中带的 x：`viewer_metrics::width` 量真实字体。
- 折行用的字符宽度：`viewer_metrics::wrap_metrics` 量真实字体，喂给 `wrap::Metrics`。

**折行、绘制、点击反查、选区、查找、横向滚动必须用同一套 `Metrics`**。它们曾经各算各的，
结果是光标偏、底纹偏、命中飘、换字体后溢出右边界。

### 5. 一个配置只属于一侧（渲染或编辑），排版跟着配置走

`Identity::aspect()` 回答"这个配置是渲染还是编辑"，它是**配置自身的属性**，不是窗口的开关：
界面上没有独立的渲染/编辑切换键，配置下拉里每项带属性标签，选配置即选侧。
没有渲染器的类型（`.txt`）只有编辑配置，因此没有渲染侧（`App::ensure_side` 保证标签不会停在不存在的一侧）；
`resolved_config()` 只返回与当前侧 aspect 一致的配置。`Ctrl+E` 在没有另一侧时是空操作。

字号、字体族、折行不是全局设置，而是**每个配置的三个参数**（`configure::typography`）。
`render.rs` 的 `body_size` / `body_font` / `body_wrap` 都从**当前配置**读，两侧共用同一组值 ——
像素一致因此是结构性的，不是靠约定。持久化格式：

```
typography.<配置名> = 字体码,字号,折行     # 例如 typography.纯文本 = 3,15,1
font_file = georgia.ttf                   # "系统字体"族用的那个字体文件
```

字体码：`0` 等宽、`1` 衬线、`2` 无衬线、`3` 系统字体。参数范围必须覆盖全部四个码，
否则选择器的写入会被夹回无衬线（`every_family_fits_the_parameter_range` 守这条）。

## 折行是怎么工作的

折行把"一个逻辑行 = 一个视觉行"扩展成**可变高度的视觉行**，因此下面这些东西都改按视觉行计数：
滚动范围、可见范围、点击反查、命中带、光标、查找命中。

| 部分 | 文件 | 职责 |
|---|---|---|
| 模型 | `wrap.rs` | `Metrics`（窄/宽两档字宽）+ `chunk_starts` 行内切分 |
| 索引 | `wrap_map.rs` | `starts[row]`：每行首视觉行的序号；`resolve` / `first_visual` / `chunk_of` |

渲染器各自的边界（Markdown 是 Quick Look 那一档）：图片按**文档所在目录**解析相对路径、
页内查找用库自己的 `update_search_matches` 匹配可见文本（不会命中 URL 里的数字）、代码围栏
主题跟随深浅色、标题锚点与 alt 悬浮可用。依赖只开一个 feature（`better_syntax_highlighting`），
复用已在树里的 syntect；没有新增 crate。
| 绘制 | `viewer_rows.rs` | 每段取字符窗口，**整行上一次色再切片**（续行才有颜色） |
| 命中 | `viewer_hit.rs` | y → 视觉行 → （行, 段, 段内列） |
| 选区 | `viewer_selection.rs` | 按字符区间画底纹，跨段时各段各算 |

索引的两条性质决定了它在超大文件上的可用性：

1. **增量建立**：`extend_within(doc, 8ms)` 每帧量一点，索引完整前按**不折行**显示（状态栏显示
   `折行索引 n%`）。量一行约 2.3 µs，四百万行约 10 秒后台完成，帧不阻塞。
2. **编辑只修补**：行数不变时只重测光标所在行并把尾部整体位移；行数变化（回车/删行）才重建。

宽度是**量出来的**而不是按字号假定的：换字体时字号可能不变而字宽变化，若用固定 `0.6 em`
就会沿用旧的换行点，宽字体的行直接冲出右边界。

## 大文件只读（≥ 32 MB）

打开一个 40 MB 的日志不该等 200 ms 才看到第一屏。实测（`docs/bench-baseline.md`）：整篇载入
在 32 MB ≈ 49 ms、64 MB ≈ 97 ms、128 MB ≈ 206 ms，而**编辑成本与文件大小无关**（rope 按键
始终 ≈ 0.06 ms）。所以代价全在"整篇读进来"这一步，阈值就取在它开始能被察觉的地方：**32 MB**。

| 大小 | 行为 |
|---|---|
| `< 32 MB` | 与以前一样：整篇载入、可编辑 |
| `>= 32 MB` | 配置自动选 **只读**：只载入窗口、输入不生效、状态栏写"只读 · 大文件（xx MB）" |

**只读是怎么实现的**（四条，都在 `editable()` 这一条判定之下）：

1. `Identity::read_only()`：只有"只读"配置为真；
2. `viewer_body` 不再 `Doc::load(整篇)`，模型由已载入的窗口文本构建 —— 35 MB 的文件常驻 3.68 MB；
3. 滚到窗口末尾时 `maybe_extend` 追加 4 MB 并重建模型，`MAX_LOADED_BYTES = 128 MB` 是内存护栏；
4. `App::editable()` 决定键入/粘贴/剪切/撤销/保存是否生效；**选中与复制不受影响**。

### 只读大文件落地时踩到的两类坑（记录，避免重犯）

**一、探测代码会把测量对象变成瓶颈。** 为了看「为什么慢」，我在每帧日志里写了
`doc.text().chars().count()` —— 它复制整篇文档；在 500 MB 的映射文档上变成约 900 ms/帧，
于是「首帧 1.8 s」其实是**测量本身**制造的。教训：调试日志里不许出现 `doc.text()`、
`slice(0, len)` 这类整体拷贝；测量与实现要能区分开（`JUST_OPEN_TIMING` 关闭时零开销）。

**二、跳行/查找不能读「已载入窗口」。** `jump_to_line` 原本从 `Data::Text::line_starts` 取行
偏移，而窗口只有 64 KB，于是对 500 MB 文件输入第 100 万行会**静默无效**。现在统一走模型：
`line_byte()` 用 `Doc::index_of`（rope 或映射皆可），窗口只作为「没有模型」时的回退。

回归测试：`doc_mapped::a_jump_lands_on_the_requested_row_of_a_mapped_file`；
真机探针：`JUST_OPEN_GOTO=N just-open <file>`。1 GB 实测：跳到第 4 000 000 行 0.064 ms、
跳到最后一行 0.033 ms，索引 1 031 ms 在后台完成。

想编辑也拦不住你：配置菜单里选"纯文本/高亮/Markdown"，`reload_for_config` 会把文件整篇载入
（超过 128 MB 时只载入窗口并提示），状态栏说明"已可编辑（整篇载入 xx MB）"；切回"只读"不重读盘。

选择记在 `TabState.edit_config` 上：`resolved_config()` 会按后缀重新推导，而"只读"按设计
`admits()` 恒 false，不做这一步就会在下一帧退回"纯文本"（这个 bug 真的出现过）。

## Markdown 观感基线（先量，再改）

这些数字来自**对照渲染**：同一份 `tests/fixtures/markdown-features.md` 在 Zed 的预览与
macOS Quick Look 里各截一张，按"字高 / 正文字高"的比例量出来；我们自己的实现再用
`vendor/` 里的补丁对齐到这些比例。

| 项目 | 参考值 | 我们的做法 |
|---|---|---|
| 块高模型 | — | 断行 2 pt + `block_gap` 显式间距：段落 1 em、标题上 1.5 em / 下 0.75 em、列表尾 0.75 em、代码块 1 em |
| 行高 / 字高 | Zed 源码 `relative(1.5)` | 正文 `line_height(1.5 x size)`；标题传 1.25 但被字体自带行距取大（见下）|
| 段间距 | Zed 源码 `paragraph_spacing = px(16.)` = 1 em | 顶层段落块尾补足到 1 em，列表内部项距不动 |
| 链接 | Zed 源码：`text_accent` + 1 px 下划线（透明度 0.5）| accent 色 + 1 px `horizontal` 线 |
| 标题阶（h1/h2/h3/h4/h5/h6） | 1.80 / 1.40 / 1.20 / 1.05 / 0.92 / 0.88 | 同一张表写进 `Style::to_richtext` |
| 标题行高 | Zed 源码 `relative(1.25)` | 标题字形 galley = 28 pt，字号 22.75 → **1.23×**,即 1.25 已生效；
|  |  | 块高 43 来自标题后的空行 run（默认行高），这才是标题"看起来更松"的来源 |
| 标题分隔线 | h1/h2 下方 1 px | 按行分配、紧贴标题行盒底（审计实测：H1 线 y=56，行盒底 57）|
| 列表标记列 | 约 1 个中文字符 | 等于字号；圆点居中、序号右对齐，两者文字列相同 |
| 列表折行 | 悬挂缩进 | `item_list_wrapping` 以文字列为折行起点 |
| 代码块 | 圆角 6、内边距 10×8、标题行 + 1 px 细线 | 全部实现；语言标签在框内 |
| 表格 | 灰底表头、行间 1 px 细线、无外框 | 底纹与行线都取 `grid.response.rect`：底纹一块、行线一行一条，宽度一致；单元格共享 31.5 pt 内容盒并顶端对齐 |
| 大纲侧栏 | Quick Look 的 Contents：标题加粗 + 细线、条目同一字号、逐级缩进、当前章节加粗上色带竖条 | `Contents` + `body + 3` 加粗、1 px 分隔线、每级 +14 pt、条目间距 14 pt、当前项 accent + 3 pt 竖条；条目整行可点、悬停手型与底纹 |
| 引用块 | 3 pt 左竖线、文字淡化 | 竖线用 `bg_stroke` 色，文字 `.weak()` |

两条断言把最容易退化的数字钉住（`configure/markdown_layout_tests.rs`）：文字列必须相同、
标题倍率必须在 ±0.12 内。改观感时先跑它们，再看截图。

## 打过补丁的渲染库

`egui_commonmark_backend` 收在 `vendor/egui_commonmark_backend`，只改 `src/elements.rs` 的两处列表标记：
圆点与序号都右对齐到同一个标记框边缘。上游是圆点居中、序号右对齐，同级两种列表的文字起始 x 差一截，
这是我们自己的代码改不了、又直接影响观感的地方。补丁细节见该目录的 `PATCH.md`。

## 用户映射（`mappings.conf`）

后缀与配置的对应可以写在 `%APPDATA%\just-open\mappings.conf`，格式与 `settings.conf` 相同
（扁平的 `点分键 = 值`）—— 不为它引入 TOML 解析依赖：

```text
# 后缀.engine = 内置配置名（必填）
log.engine = 纯文本
log.size = 17
log.wrap = 1
```

规则（每条都有测试）：

- `engine` 必须是**内置配置的名字**，未知名字整条忽略并在启动时打印一次警告；
- 参数名必须是该配置**自己声明的**参数（`parameters()`），否则报错而不是静默丢弃 ——
  参数键在注册表里是 `&'static str`，映射不能凭空造键；
- 同一后缀写两次 `engine` 取第一次并警告；`#` 之后是注释，空行忽略；
- 映射的优先级高于内置的自动选择：写了映射就用映射，这也正是写它的目的；
- 应用位置：启动时并入 `config_values[engine]`，因此打开该后缀就用这份排版。

## 几个刻意的决定

- **不用 `egui::ScrollArea`**：它回报的偏移曾是 0（视图不动）。偏移由 viewer 自己持有，滚轮 /
  翻页 / 滚动条 / 光标跟随 / 横向滚动都改同一对数。
- **不用 `TextEdit`**：无法虚拟化，也保证不了与自绘像素一致。
- **折行与横向滚动互斥**：折行打开时每行必然放得下，所以横向滚动范围直接为 0，滚动条不出现。
- **光标跟随只在光标动过时发生**（`followed_caret`）：否则手动滚开后下一帧又被拽回光标 ——
  纵横向都遵循这条。
- **命中色从选区派生**：`palette.find_hit()` 是选区色向卡片色混合，`find_current()` 就是选区色，
  两者读起来是一族，而不是两种语言。
- **探针是环境变量，不是命令行参数**：`JUST_OPEN_TIMING`（帧/视图/索引计时）、
  `JUST_OPEN_EDITOR` / `JUST_OPEN_MODEL`（模型自检）、`JUST_OPEN_FIND=<词>`（查找探针）、
  `JUST_OPEN_IME_LOG`（输入法事件日志）、`JUST_OPEN_PANEL=typography|fonts`（直接打开面板，
  用于截图核对）、`JUST_OPEN_SIZE` / `JUST_OPEN_BENCH`。
- **每个文件 ≤ 350 行**：超了就按职责拆（`viewer.rs` 已经拆出 settings/hit/rows/selection/xscroll）。

## 已知未完成

按"会咬人的程度"排列：

1. **手感只在代码层验证过**：触控板横滑、Shift+滚轮、索引建立期间的滚动跟手程度，单元测试
   覆盖了数学（`max_x` / `reveal` / `drag_scroll`），没有真实设备回归。
2. **比例字体的右边缘会参差**：折行模型只有"窄/宽两档"平均宽度，等宽字体精确，比例字体宁可
   早断也不溢出。要真正精确，得对可见行逐字量宽。
3. **索引修补的边界**：只重测光标所在行。行数不变的跨行编辑（少见，如撤销后行数恰好复原）可能
   让某行的高度计数偏差一行。
4. **命中与选区同色**：同一时刻既有选区又有当前命中时，两者分不出来（可给当前命中加描边）。
5. **跨行拖选与双击选词**仍只覆盖单行。
6. **`window.rs` 的注释已过时**：它说"只加载一段"，而模型现在持有整篇。
## 编辑侧只有两个配置：默认、只读

「纯文本」和「高亮」曾经是两个配置，读者要在它们之间选 —— 这是个答案显而易见的问题（没人想让
Rust 不上色），而且两个名字指向同一个视图。现在只剩「默认」：**语法集认识这个后缀就上色，不认识
就按纯文本绘制**（`configure::has_grammar`）。

手动改判由配置菜单里的 `语法` 参数负责，按后缀保存（`syntax.<后缀> = <语言>`）：

| 值 | 含义 |
|---|---|
| 空 | 自动，按后缀查语法集 |
| `text` / `plain` / `none` / `无` / `纯文本` | 强制不上色 |
| 其它（`rust`、`python`…） | 强制用该语言高亮；语法集不认就退回纯文本 |

解析规则集中在 `configure::syntax_hint(chosen, suffix)` 一处并有断言；改动会调用
`App::refresh_highlight()`：递增 generation 并清空已塑形的行缓存，下一帧立即重绘。

旧名字静默迁移：`configure::by_name` 把 `纯文本`/`高亮` 解析到「默认」，`mappings.conf`、
session 行、`config_for.*` 都走它，读者不会看到"配置不存在"。
