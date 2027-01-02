# silens 的代码结构

这份文档只讲「谁负责什么、边界在哪、哪些是刻意的」。判断代码是否放错文件时，先看这里。
行数、测试数、体积会变；性能数字见 [bench-baseline.md](bench-baseline.md)，依赖见
[dependencies.md](dependencies.md)。

## 一句话

**一帧画面 = 外壳（窗口、标签、菜单、浮层）+ 一个配置选出的身体 + 一份文档模型。**
文本身体是 `app/view/glide/viewer.rs` 的统一视图；页面身体（Markdown、CSV、JSON、SVG、图片等）
由各自的配置实现。输入、绘制、保存都只有各自的入口。

编辑模型只有一种：`vendor/zed` 里的 `text::Buffer`（rope + 锚点 + 事务 + 撤销）。`app/edit/document/doc.rs`
是它的一层适配，把字节偏移换成绘制需要的字符列。大文件（≥ 32 MiB）先以 `mmap` 只读映射打开；
默认 `auto_load_large = true` 时在约 350 ms 的空闲输入后整篇读入编辑器，但只对 32–64 MiB 的文件自动
发生（`load_guard::AUTO_LOAD_BYTES`）；更大的文件保持只读映射，手动切到可编辑配置才整篇载入。
设为 `false` 或选择只读配置时，文件保持在映射窗口中，不整篇进 rope。

## 模块图

```
src/
├── main.rs, lib.rs, types/, mcp/, i18n/
├── runtime/          入口装配、命令通道、文本几何、窗口外壳、路径与测试基线
├── app/              应用对象
│   ├── ui/           外壳：chrome、menus、tabs、launch、outline、editing、appearance、
│   │                 keyboard、settings_page、settings_controls、settings_state
│   ├── view/         render、glide、viewer_input、wrap、layout
│   ├── edit/         document、storage、folds、insert、save
│   └── control/      state、protocol、files
├── configure/        dispatch、rendering、builtin、conf、csv、json、markdown、plain
│   ├── markdown/     flow、blocks、inline、mapping、document、page、frame
│   └── plain/        keys/{core,chords,text,editing,navigation,interface,targets}, overlay
├── gui/              chrome、commands、editing、files、pages（帧级测试）
├── text/             layout（含编码与渲染后端）、mark、window
├── theme/            调色板、theme/{chrome,mica,surfaces}、catalog（主题包与内置值）
└── settings/         settings/{forms,model}、设置键、设置应用
```

目录就是职责：要判断一个文件属于哪一侧，先看它在哪个组。一个源码目录（包括 `src/` 根）
直接容纳的项不超过 12 个；大模块按职责拆组，父模块用 `#[path = "组/文件.rs"] mod 名字;`
声明，保持所有 `crate::…` 逻辑路径与 `super::` 引用不变。带 `#[path]` 的模块，其隐式子模块
和相对资产路径按新物理位置解析；`include_str!` / `include_bytes!` 路径也以父文件所在目录为准。
`configure/markdown/children.rs` 与 `settings/settings_declare.rs` 只是把过长的声明清单从父模块
抽出的同目录 `include!` 清单，不是独立模块。组与父模块继续互相 re-export，所以搬文件不必
改业务调用。

## 五条边界（违反了就会出 bug）

### 1. 绘制有唯一入口，身体由配置选择

`app/view/render/render.rs` 只问当前配置要一个 `Render` 身体，然后交给它画；它不认识任何具体配置名。
文本配置最终走 `app/view/glide/viewer.rs::view`：行号、正文、选区、光标、命中底色、缩进参考线、
括号框、滚动条。渲染面和编辑面的差别是配置交给 `View` / `Host` 的能力，不是两套画法。
`app/view/glide/viewer_parity_tests.rs` 用同一份文档画两遍再比对画笔收到的内容，守住像素一致。

改文字绘制必须同时改两条路径：`configure/markdown/flow/flow_draw.rs::laid`（排版）与 `paint`
（把已排好的矩形放回屏幕）。

### 2. 输入只有一个门

普通文本的输入全部经 `configure/plain/apply.rs`：IME、键盘、指针、剪贴板按固定顺序应用，
一帧最多一次；`configure/plain/input.rs` 做键盘与剪贴板的解释，指针在 `pointer.rs`。
**不要「顺手再调一次 X」**：输入法文字翻倍、粘贴翻倍都是这么来的。

Markdown 页面是另一扇门：`configure/markdown/page/page_keys.rs::keystrokes` 必须在
`app/ui/.. typing.frame` 之前取走 `Text` / `Paste` / `Enter` / `Backspace` / `Delete` /
复制剪切事件，页面自己把键翻成 `Command`；隐藏的 `TextEdit` 只保留 IME。
配置之间的分派由 `Host` / `Command` 回到外壳，页面不直接改别的标签或窗口。

`typing_here` 的判据是「有没有别的文本控件握着焦点」，不是鼠标按在哪；只有焦点真的丢了才
请求焦点，每帧请求焦点会让 egui 满速重画。

### 3. 模型就是文件

`Doc` 始终持有文件的编辑模型（或大文件的只读映射），写操作直接改模型；`save` 写模型，
按文件原本的 CRLF/LF 还原行尾，编码由 `encoding::encode` 编回去。窗口里的
`Data::Text.text` 只是预览切片，不能拿来撤销或保存。

保存、替换全部、换行符转换、缩进、Markdown/CSV 页面编辑都落在同一个模型上，所以
`Ctrl+Z` 只有一个真相源（`App::undo_in_model`），未保存状态也只有一个判定
（`Snapshot::differs_from`）。

### 4. 几何与字宽只有一个出处

- 行高 / 行号宽 / 可见行范围：`app/view/render/text_util.rs`。
- 行在屏幕上的 y：`text_util::row_y`（f64、相对首个可见行，避免大文件坐标失真）。
- 光标与命中带的 x：`app/view/layout/viewer_metrics.rs` 量真实字体。
- 折行用的字符宽度：`viewer_metrics::wrap_metrics` 喂给 `wrap::Metrics`。
- 配置页面的字形测量与折行在各自的 `flow*` / `caret*` 里复用同一套字体族与指标。

折行、绘制、点击反查、选区、查找、横向滚动必须用同一套 `Metrics`；曾因各算各的，出现
光标偏、底纹偏、命中飘、换字体后溢出右边界。`src/runtime/limits_tests.rs` 还守着「只有
`geometry.rs` 把像素换算成行列」一类的入口规则。

### 5. 一个配置只有两种属性之一，字号可以跟着配置走

`Aspect` 只有 `Render`（画，不可改）和 `Edit`（画 + 可改），没有第三种。
`Configure::read_only()` 由 `aspect().edits() && !editable()` 算出，不能另存一个布尔。
`Identity::aspect()` 是配置自身的属性；标签的 `Mode`（View / Edit）只表示这一帧在哪一面，
默认面由 `opens_editing()` / `opens_rendered()` 决定：Markdown、CSV 是 `Aspect::Edit`，但
默认分别开在页面和表格。`resolved_config()` 只返回与当前模式一致、且能呈现该面的配置。

问「能不能呈现某一面」一律用 `aspect().presents(side)` / `edits()` / `renders()`；
**不要写 `aspect() == Aspect::Edit`**，那会让需要区分能力的地方退回等值比较。

字号和折行是**窗口的默认值**（`settings.font_size` / `settings.wrap` / `settings.font`），
并允许按配置覆盖（`typography.<配置名>`）；配置参数里的默认值不压过窗口默认。
渲染、命中、缩放、面板、菜单、落盘都读同一份参数，不另存 `App.font_size` / `App.wrap`。

## 渲染入口与事件顺序

- `app/ui/chrome/frame.rs::frame_body` 的层次是：**配置浮层 → 配置身体 → 外壳浮层**。
  `configuration_overlays` 调活动配置的 `overlays()`；返回 `true` 表示有 modal，身体这帧不画。
  外壳自己的层（查找卡片、通知、未保存确认等）在身体之后注册，因此总能盖在上面。
- `app/view/render/render.rs` 负责「配置 → 身体 → 排空命令」：每帧末尾把 `Command` 队列交给
  `app/ui/chrome/overlays.rs` 的 `run_command`；需要重绘时再 `request_repaint`，不靠下一帧碰巧醒来。
- 命令只有 `Command` 一种跨层语言（光标、选区、编辑、刷新、格式、任务框、保存等）；
  配置之间、页面与工具栏之间都通过它回外壳。

## 配置与身体

九个配置在 `CONFIGURES: [&dyn Configure; 9]` 注册，顺序为 Markdown、表格、JSON、SVG、
图片、设置、只读、默认、十六进制；`suit` 声明配置接受哪些后缀。一个文件用哪个配置的顺序是：
标签上读者手动选定的配置（`edit_config` / `view_config`），再是后缀的手动映射，
最后才是打开路径的自动解析（后缀默认，再回退默认文本）。「设置」与其他配置使用同一套选择、
渲染与保存流程；大文件的只读状态是文档属性，不再由配置名或文件大小在渲染层单独判断。

契约与钩子见 `docs/framework.md`，重要的是：

- `Render::draw` 只画；需要跨帧状态（缓存、语法主题）的画者实现它；`Render::body` 每帧新建，
  只通过 `Host` 动外壳（动作、开文件、切标签、通知、调参数、交给默认文本身体）。
- 页面输入靠 `View` 的命令通道与 `Host` 回到模型，页面不直接写别的标签、不直接存盘。
- Markdown 页面由 `map.rs` 建块表，`flow.rs` 排块、`flow_draw.rs` 画字，`caret.rs` 处理
  页面光标/选框，`literal.rs` 决定「字面窗」；工具栏和浮层都在 `configure/markdown/` 内。
- 伴随列（源码 / 大纲 / 图片信息）是配置的 `Compare` / `Companion` 能力，
  页面把光标偏移交给源码栏，源码栏滚动时通过 `compare_pull` 让页面跟随一次。

## 大文件与后台任务

- `READ_ONLY_BYTES = 32 MiB`：打开时先走只读映射与窗口；状态栏与提示行说明原因。
  `auto_load_large = true`（默认）时，约 350 ms 无输入后自动请求整篇载入，只限
  `load_guard::AUTO_LOAD_BYTES`（64 MiB）以内的文件；更大的文件保持只读映射，只有读者显式切到
  可编辑配置时才整篇读入。`auto_load_large = false` 时同样保持只读映射；选择只读配置也会保持只读。
- Markdown 超过 `PAGE_BUDGET_BYTES`（1 MiB）时，只读面不整页排版，改由共享文本视图绘制源码
  （`wants_text_body(editable, bytes)`）；编辑面本来就是源码。小文件仍走整页排版。
- 长行按 `LINE_CAP`（20 000 字符）截断测量；宽字符、换行索引、超大文件滚动都按切片做。
- 后台任务只有 `app/control/` 的一种形状：起任务、报进度、可取消、结果落在同一个消息
  通道里；窗口不等待它完成再画下一帧。
- 折叠只藏行、不重建模型（`app/edit/folds/folds*.rs`）；所有折行/折叠/光标坐标换算走
  `wrap_map` 与 `viewer_hit`，页面/正文都不自己数屏幕行。

## 设置、主题、字体与本地化

- 设置文件是 `key = value`：窗口默认值、每配置参数、后缀规则、手动映射。
  配置只通过 `Configure::parameters()` 声明可调项，外壳不按配置名写死控件。
- 主题是 24 个颜色字段的调色板；`theme/` 提供内置主题包、亮度修正、可读性修正和
  `.conf` 包加载。字段名与别名见 `theme/theme_fields.rs` 与 `docs/themes/`。
- 界面语言有 11 个 Fluent 目录（en、zh-Hans、zh-Hant、ja、ko、de、fr、ru、es、pt-BR、it），
  由 `settings.lang` / `--cmd lang` 选择；菜单与提示通过 `i18n::t`，缺键回退英文。
  字体链默认 Segoe/雅黑/等宽补充面，韩文等语言缺字时按字形覆盖补齐。
- 状态栏与文件信息由 `app/ui/tabs/status_place.rs` + `configure/plain/strip.rs` 画；
  换行、编码、配置名是可点的胶囊菜单，位置、总行数、字节数与字符数来自一个地方。

## 守卫与测试

- `src/runtime/limits_tests.rs`：所有自有 `.rs` 不超过 350 行；若干「只此一处」的入口规则。
- `src/configure/dispatch/aspect_tests.rs` 与各配置测试：外壳不比较配置名字、不点名配置模块；
  工具栏/浮层/身体各自住在配置里；`CONFIGURES` 八项能力齐全。
- `src/gui/`：帧级测试（真实 egui 帧、输入事件、图像/菜单/状态栏守卫）；需要跨文件
  夹具的用 `tests/fixtures/`。
- `src/text/`、`src/text/layout/encoding.rs` 等有库级单测；`cargo test --locked` 是唯一门禁，
  fmt 与 clippy 见 `docs/conventions.md`。
- 屏幕上的观感问题（菜单宽度、缺字、箭头位置）不能只靠模型测试：优先补帧级/几何测试，
  并在真实窗口中确认实际效果。自动化点不到的原生交互应明确标为待人工验证，不能写成已验过。

## 已知取舍与不为

- **不做 Office 预览、PDF 渲染、插件市场、云同步、分屏**：容器（zip 等）只列成员，
  目录只列文件；其它内容交给系统默认程序。
- **不内置 WebView**：界面由 egui 直接绘制；GPU 默认 wgpu（D3D12），可点名 glow，
  驱动不可用时回退到 `--software` 的 CPU 外壳（`hdrshot-egui-backend` + `softbuffer`）。
- **单实例不阻止但只有一个可被驱动**：后启动者拥有 `control.txt`，先启动者 2 秒后重读并让出，
  见 `docs/install.md`。
- **GUI 子系统，CLI 按需接入 stdio**：Windows 的非测试构建使用 GUI 子系统，系统从不在启动时
  为本进程创建控制台窗口（控制台子系统会在 `main` 之前闪一下窗口，`FreeConsole` 来不及消除）。
  `--cmd`、`--mcp`、探针等需要打印的入口在 `main` 最早处调用 `console::attach_stdio()`：已有重定向
  或继承的标准流保持不动，缺失时先 `AttachConsole(ATTACH_PARENT_PROCESS)` 接入终端，接不上就
  指向 `NUL`。启动期调用 `reg.exe` 等控制台子程序必须带 `CREATE_NO_WINDOW`
  （见 `src/runtime/console.rs`、`src/theme/theme_system.rs`）。
- 文档描述现行契约，不按时间追加工作日志；决策理由放 [decisions/](decisions/README.md)，历史测量
  要注明日期与条件。文档与代码冲突时，先确认真实行为，再在同一个改动中修正两者。
