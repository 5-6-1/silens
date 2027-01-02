# 五家编辑器对照：UI 策略、内存策略与 Winc 深挖

测量日期 2027-01-02（数据见 [`memory.md`](memory.md)；另有 2026-12-27 历史批次补充于 3.4）。
对象：silens 0.2.1（本仓库）、Winc 0.3.1030、lite-anvil 2.18.7（Lite XL 路线）、
idetea 0.29.1、ochrepad 0.5.0。本文字节数为 MiB；源码引用来自对应版本的对手源码目录
（`Winc-0.3.1030`、`lite-anvil-2.18.7`、`idetea-0.29.1`、`ochrepad-0.5.0`），版本目录的
来源与复现方式见 `scripts/mem-bench/README.md`。

**证据边界**：内存与窗口出现时延数据来自 `scripts/mem-bench` 实测；UI 与手感机制来自源码阅读，
**没有**对 Winc 或 silens 采集运行时帧日志、也没有做关闭滚轮动画的 A/B 盲测，因此“手感/通透”
的归因是机制层面的解释，不是实测因果结论。CPUI 的渲染器内部源码未包含在本地依赖源码中，
涉及 cpui-render 的部分只引用 Winc 仓库自身的用法与注释。

## 结论先行

实际体感上 Winc 在手感、流畅度、通透度上“高人一档”，源码侧能看到对应的三组机制，
而且它们彼此独立：

1. **手感**：输入事件直接驱动下一帧，命中区域与 OS 窗口输入同步；滚轮不是一格一格跳，而是
   125 ms 三次缓出的一段滚动，连续同向滚动会续接剩余距离；松手有 0.998/ms 的惯性；关键
   重绘按显示器刷新对齐，每次刷新最多画一帧。
2. **流畅**：用系统 DWM 合成信号（`DwmFlush` 线程）驱动帧，而不是让事件循环和刷新率互相
   错位；呈现缓冲都被占用时宁可跳过并两帧后重试，不阻塞事件线程；光标闪烁是唯一的局部
   重绘；高亮/搜索这类重活切片做，不在单帧里卡死；不可见时释放预览缓存。
3. **通透**：字体走 Windows 桌面的 ClearType 子像素抗锯齿 + 强制 hinting，按 editor/UI/
   terminal/prose 四套字体栈预加载；视觉上的“通透”主要是**应用内绘制的背景图层**
   （默认不透明度 15%，0–100% 可调），加上自绘标题栏与 DWM 8px 圆角/投影的正确对接，
   不是系统 Acrylic/Mica 透明窗口（窗口属性 `transparent: false`）。
4. **内存**：普通文件整篇 ropey，超过 **16 MiB** 的文件改走 `LargeText`（原文留磁盘、内存
   只留 64 行/64 KiB 检查点索引与编辑片段），这是它空闲约 10–11 MiB、打开 100 MB 文件
   仍只有约 27 MiB 的根本原因。这一条是存储层决策，不是 UI 技巧。

Winc 的优势是一套**垂直整合**的栈（winit 窗口 + CPUI 控件/布局/自绘 + 自己的字体与文本排版 +
磁盘驻留大文件 + 帧日志可观测），不是单个“CPU 渲染”或“原生 Win32”标签能概括的。

---

## 1. Winc 深挖

### 1.1 整体架构

- 窗口壳：`winit 0.30`（`ActiveEventLoop`，事件空闲时 `ControlFlow::Wait`，有定时动画时
  `WaitUntil`，见 `winc-app/src/winc.rs`）。后台事件（LSP 等）经代理唤醒界面线程。
- 界面与绘制：`cpui-render 0.4.3`（CPUI 自研工具包的渲染器），不是 egui/iced 这类现成 UI
  框架；窗口事件后 `winc-app` 逐帧调用自己的 `view::draw` 绘制，文字、布局、命中区域都在
  应用代码里。仓库中文 README 写明“界面是 Rust + winit，渲染是 CPUI 自己在 CPU 上画的”。
- 事件入口对多窗口有专门处理：窗口激活状态、光标归属（一个窗口收到 CursorMoved 时，其它
  仍认为光标在内的窗口先收到“光标离开”）、`after_event`；后台 `UserEvent::Lsp` 等唤醒。
- 以上意味着 Winc 不需要在 wgpu/OpenGL 驱动栈上背 300+ MiB 的基线，也没有 GPU 着色器编译
  与驱动同步路径；CPU 光栅的代价是整屏/脏区重绘成本落在 CPU 上，但它的架构把重绘量与
  调度控制得很细。

### 1.2 手感：输入、滚动、惯性

**输入到画面**

- `window.rs:582` `paint_now()`：同步画一帧，不等待下一次事件循环。若干需要“本帧布局结果”
  才能继续的操作（命中区域、刚改完的布局）走 `paint_then()`：非 Wayland 时先同步画一帧再
  执行回调；只有非 macOS 的 Wayland 才需要 `waits_for_callback()` 返回 true 去等回调。
- 命中测试回调在窗口显示前安装；窗口从遮蔽（cloaked）状态显示、最大化时，第一帧在用户看到
  之前画好，提交后才 `set_cloaked(false)`（`events.rs:162`、`window.rs:655-660`）。这解释了
  为什么打开窗口时看不到“白屏→内容”的闪动。
- Windows 上每个绘制帧之后调用 `sync_window_input()`（`window.rs:620 redraw` 末尾），让
  OS 窗口的输入区域与刚画出的布局保持同步。

**鼠标滚轮（`app/scroll/wheel.rs`）**

- 只对离散的 `LineDelta`（鼠标滚轮整格）做滑动动画；触控板发来的连续 `PixelDelta` 不
  再叠加动画，直接跟手。鼠标在终端里也不 glide（终端的整格滚动语义是按键/行缓冲，不拆分）。
- 一段 glide：`SCROLL_GLIDE = 125ms`（`app/animation.rs:20`），进度 `t = elapsed/duration`，
  位移比例 `ease_out(t) = 1 - (1-t)^3`（三次缓出，`animation.rs:190`）；每帧的增量是
  `distance * (applied - prev_applied)`。启动需要 DWM display link 存在，且配置
  `editor.smoothScrolling` 未显式关闭（默认开启）。
- **同向续接**：滚动进行中再次收到同向滚轮，`WheelGlide::extend` 把“剩余距离 + 新距离”
  合并，`applied` 归零、`started` 取上一帧时刻、`duration` 在原时长上加已运行时间，从当前
  显示位置继续平滑加速/减速，不会每收到一格就重置动画而顿一下；反向则结束旧段、开新段。
  按下鼠标（直接控制）时先把当前 glide 停在屏幕显示位置再处理。
- **每刷新最多一帧**：`pace_wheel_frame` 在有 display link 且窗口可见时，把滚轮触发的重绘
  推迟到下一次屏幕刷新（`dirty=false; retry_frame(now)`），而不是 winit 事件到达后立刻画。
  源码注释点明：立刻画会与刷新不同步，部分周期画两帧、部分周期空一帧，滚动就抖。
- Windows 滚轮步长调用 `windows::wheel_scroll_amounts()` 读系统“每次滚动的行数/字符数”设置，
  再乘以行高/等宽字符宽；Alt+滚轮有 `FAST_WHEEL` 倍数，Shift+滚轮把鼠标整格转横向；
  触控板混入少量横向位移时不抖动，同一手势内锁定主轴。
- 触摸惯性（`app/scroll/fling.rs`）：`DECAY_PER_MS = 0.998`（参照 UIScrollView normal 的
  0.998/ms），`MIN_FLING_SPEED = 50` 逻辑像素/秒（参照 Android 默认 50 dp/s）；只取位移
  较大方向，低于速度或在边缘受阻则停止；每帧按解析积分推进，抬手速度来自触摸位置样本的
  估计。鼠标滚轮与按下会清掉 fling。
- `advance_wheel_glide` / `advance_fling` 在 `prepare_frame`（`window.rs:543`）里、画之前统一
  推进；若滚动进行中焦点换窗格，在原窗格继续推进或丢弃不可见窗格。

**为什么体感“更跟手”**：输入与显示之间没有异步帧管道，滚轮每格先经过缓出曲线而不是瞬时
跳变，连续滚动不重置动画，且只在刷新边界提交。这套组合减少了“格子感”和“有时多画一帧”的
抖动。注意这里不是零延迟——125 ms 的 glide 本身就意味着滚动是带一点“滑”的，但这是可感知
的平滑，而不是卡顿。

### 1.3 流畅：帧调度与资源状态

- **显示信号**：`src/windows/display_link.rs`（约 109 行）在后台线程调用 `DwmFlush`，等 DWM
  完成下一次合成后通过 tick 唤醒界面。没有动画时线程停在条件变量上，不空转；`DwmFlush`
  可能立即返回，连续两次唤醒间隔不足半个刷新周期时 sleep 补足一个 `refresh`；线程创建失败
  则退回计时器。
- **刷新节奏**：`schedule_frame`（`app/animation.rs:532`）在 `animating()` 时若有 display link
  就交给每刷新一次的 link，否则 `next_frame = started + frame_interval`；无动画时停止 link。
  `animating()` 覆盖滚动条淡入/淡出、面板折叠、光标运动、滚轮 glide、fling、触摸等几十种。
  `frame_interval`（`window.rs:820`）从当前显示器 `refresh_rate_millihertz` 取；低于 30 Hz
  或查询不到按 60 Hz。
- **呈现缓冲忙时**：`retry_frame` 不立刻重试，有 link 时把下一帧定在 `started + 2 *
  frame_interval`，把帧让给合成器；`redraw` 中如果本帧没画出来（未 drawn），记录
  `frame_skipped` 后重排（`window.rs:620` 起）。
- **不可见释放**：`window.rs:840` 的 `UnseenReclaim` 在窗口持续不可见一段超时后一次性释放
  预览位图缓存，恢复可见前不重复计时；隐藏/最小化时 Winc 还会丢弃不必要的状态。
- **高亮/搜索切片**：`prepare_frame` 里 `advance_search`/高亮等有预算；括号配对按
  `BRACKET_BUDGET` 行，查找按 8 ms 时间片。画后如果高亮/搜索还没完成就置 dirty，下一帧
  接着做，并注释说明：每帧有预算，**不按刷新率等**，否则反而常错过刷新（`window.rs:679`）。
- **局部重绘只有一个用例**：`app/lifecycle/damage.rs` 的 `FrameDamage` 默认 `Full`；所有
  `request_redraw`（`app.rs:1107`）都置 Full。只有光标闪烁的 `request_blink_redraw` 在
  `!frame.dirty` 时使用 `Blink`，且要求 `can_partial_blink`（无动画、无对话框/设置页/提示、
  焦点在编辑区且非终端/diff/hex 等特殊视图）。`begin_frame_damage` 把每个脏矩形加 1 px
  扩展交给 `renderer.damage_next_frame`；`view::draw` 只跳过未受损区域并保留命中表。
  也就是说 Winc 的滚动/输入也是整帧重绘，它的优势不是“局部重绘一切”，而是整帧被控制在
  很轻的 CPU 成本里，同时光标闪烁不会拖累整帧。
- **可观测性**：`app/frame_log.rs` 由 `WINC_FRAME_LOG` 打开，每 5 秒输出实际绘制的帧数、
  draw 的 p50/p95/max、超过刷新周期的慢帧数、`refresh_ms`、尺寸、`pointer_to_frame`
  的 p50/p95/max、window_queries、skipped_frames、reclaimed_surfaces。静止时无输出。
  这是后续做公平感官对比时现成的测量点。

### 1.4 通透：文字清晰度与窗口外观

**文字渲染**

- `app/lifecycle/appearance.rs:261-299`：`new_font_system`/`FontPreload` 预加载；Windows 上
  `fonts.set_desktop_settings(windows::desktop_text_settings())`。桌面文本设置映射为
  `DesktopTextSettings { antialias: Subpixel(Rgb|Bgr) / Grayscale / None, hinting: Some(true) }`：
  即跟随系统 ClearType 子像素顺序，并开启 hinting。与 egui 默认的灰阶字形图集相比，子像素
  RGB 渲染在相同字号下横向边缘更锐利，这是“文字通透”的直接来源之一。
- 字号/粗细/OpenType features/CJK 语言等分 editor、UI、terminal、prose 四套字体栈；
  未配置时用渲染器内置的系统字体路径表，避免按字体名查询 CoreText 的 4–7 ms 启动开销
  （源码注释：只做几次 stat）。

**外观**

- 背景图：`app/lifecycle/wallpaper.rs` + `winc-config` 的 `ui_background_image`、
  `ui_background_opacity`、`ui_background_fit`；`BACKGROUND_OPACITY = 15.0`，范围 0–100，
  `opacity < 0.5` 时视为不显示；按窗口尺寸、缩放、配置匹配缓存在 `wallpaper.cache`，经
  cpui-render 的 `Wallpaper`/`WallpaperFit` 图层在应用内合成。有背景图时，悬停按钮遮盖层
  改用 `surface_clipped`，Markdown 表格渐变也走 wallpaper 分支，避免暗色覆盖块破坏整体
  通透感（`view/workspace/panel.rs:685` 等）。
- 窗口是**不透明**的：`window.rs:1001` 配置 `transparent: false`；只有 macOS 分支有
  `with_titlebar_transparent(true)`（`events.rs:138-145`）。所以这里的“通透”不是系统
  Acrylic/Mica 或分层透明窗，而是应用自己把背景图画进内容区，并在控件层面为它让路。
- 自绘标题栏的细节：`windows/corners.rs` 在 Win11 请求 DWM 圆角（半径 8 px，最大化/贴靠
  时为 0）；为保留阴影用 `DwmExtendFrameIntoClientArea` margins `{0,0,1,0}`。注释解释了
  为什么不用 winit 的 `set_undecorated_shadow(true)`：它在 `WM_NCCALCSIZE` 里把上下边界
  同时下移 1 px，Win10 顶部会出现黑线、Win11 客户区越界 1 px 触发 DWM 裁切/拉伸发糊；
  统一框架向客户区延伸 1 px、由应用背景盖住，使客户区与窗口严格对齐。这是“边缘干净不糊”
  这类通透感的来源。

### 1.5 内存：大文件磁盘驻留

- 阈值：`winc-search/src/file.rs:17` `pub const LARGE_FILE: u64 = 16 << 20;`（16 MiB）。
  `document/disk.rs:1360` `let large = size > LARGE_FILE;` 决定走 `Content::Large`
  （`Document::text` 是 `Content::Rope(Rope)` 或 `Content::Large(Box<LargeText>)`）。
- `document/large.rs` 顶部注释就是策略：**原文留在磁盘上按需读，内存只保存行索引和改动
  （piece table）**；打开时扫一遍文件建索引，每隔一定行数或字节数记录检查点。
  - 检查点：`CHECKPOINT_LINES = 64`、`CHECKPOINT_BYTES = 64 KiB`、新检查点至少相隔
    `CHECKPOINT_MIN_BYTES = 4 KiB`（隔够行数但字节太少时继续等，避免稠密检查点）。
  - 顺序读取每次 `CHUNK = 128 KiB`；建索引 `SCAN_CHUNK = 1 MiB`，每段至少 `SEGMENT_MIN =
    32 MiB`，线程数 `size/SEGMENT_MIN` 限制在 1–8 且不超过 CPU 核数（源码说扫描是顺序读，
    更多线程不会缩短建索引时间）。
  - 从检查点定位读取每次 `PROBE = 16 KiB`（通常几次到目标），最近位置读取最少 64 字节；
    顺序读取首读 4 KiB 然后翻倍直到 128 KiB。
  - `MEMO_CAP = 1024` 记忆最近换算过的字符位置：画面每帧换算可见行的位置，而检查点相隔
    64 行，缓存后滚动来回走的屏幕位置可直接命中或从更近的位置开始读。
  - 改动：`added: String` 只追加新文字，`pieces: Vec<Piece>` 每片只指向 `Original` 或
    `Added` 的一段字节并记字符/换行数与原始位置。原文件本身不被修改；保存走后台任务，
    保存前核对原文件时间戳/版本，外部已变化的大文件拒绝覆盖。
- 大文件不是只读锁死，而是按能力降级：可编辑，但折叠（`editing/folding/commands.rs:8`）、
  自动缩进（`document/indentation.rs:136`）等直接禁用；`document/preview.rs:54` 大文件只允许
  `PreviewKind::Table` 预览；`document/disk.rs:1076` 一带对超过 `LARGE_FILE` 的文件有单独
  打开路径；存在超长行时只读打开；非 UTF-8 转码后的副本有独立的 `decoded_from` 版本校验。
- 这与内存数据完全吻合：空闲 10.8 MiB，打开 100 MB 文件 26.8 MiB（仅 +16 MiB），2 MB
  Markdown 31.8 MiB。

### 1.6 Winc 做法的代价与边界

- CPUI 是自己一整套控件/布局/渲染/字体栈，Winc 的许多体感来自它能在每处细节上“为下一帧
  服务”（命中区域、悬停刷新、字体栈、标题栏 1 px、呈现缓冲重试）。照搬单个技巧（比如只加
  滚轮缓动）不会自动得到同样的整体质感。
- CPU 光栅的算力预算天然低：Winc 用“小脏区只给光标、其余整帧但轻量、重活切片”来守住每帧。
  如果换成高动态内容（大量动画、视频、复杂 GPU 效果），CPU 光栅的劣势没有在本轮测量中覆盖。
- 本轮没有 Winc 的运行时帧日志，也没有同一台机器上输入到画面延迟的对比数据；下文的建议
  第一步就是补这类数据，而不是直接以“改架构”开局。

---

## 2. 其他四家的 UI 与内存策略

### 2.1 lite-anvil 2.18.7（Lite XL 路线）

- **UI**：`anvil-core` 自己实现编辑器视图与输入循环，窗口/事件用 SDL3（`sdl3-sys`），Windows
  上是 SDL 的窗口表面路径；`renderer/mod.rs` 是一套自有的 **CPU 帧缓存**：每帧收集绘制命令
  （`RenCache`）、`compute_dirty_rects()` 算脏矩形、逐矩形光栅到 SDL window surface 后
  `SDL_UpdateWindowSurfaceRects` 提交；没有 GPU 加速依赖。Linux 上显式设
  `FRAMEBUFFER_ACCELERATION=0`、`RENDER_DRIVER=software`，注释说明避免 SDL 静默启用
  OpenGL 驱动把 RSS 从约 18 MB 涨到约 70 MB。字体用 fontdue/FreeType 相关栈（Cargo 依赖）。
  窗口被遮挡/隐藏时 `drop_hidden_caches` 丢弃字形位图与渲染缓存。
- **内存**：行式缓冲 `BufferState { lines: Vec<String>, .. }`（`editor/buffer.rs:200`），即
  打开即整篇解码为行字符串，没有磁盘驻留。大文件用 `LargeFileConfig` 统一治理：
  - 默认 `soft_limit_mb = 20`、`hard_limit_mb = 4096`、`long_line_limit_kb = 64`，
    `soft_limit_mb = 0` 关闭大文件行为。
  - `PerformancePolicy::resolve`（`open_doc.rs:309-323`）：超过软限时 `large = true`，按配置
    设 `read_only`、`plain_text`（不语法高亮）、`disable_lsp`、`disable_autocomplete`；默认
    这四项全为 true；超限文件在后台线程载入（`background_load_threshold` 用软限），超过
    硬限直接拒绝。文档注释还说明载入峰值约文件大小的 2.5 倍（行拆分所致）。
  - 多套有界缓存：token 缓存按行淘汰/校验，语法缓存 LRU 上限 8，撤销历史
    `MAX_UNDOS = 2_000` 条并有 64 MB 撤销预算（见 [`memory.md`](memory.md) 第 51 行），
    搜索缓存、渲染缓存等。空闲 22.4 MiB、100 MB 文件 179.4 MiB。
- **对 silens 的启示**：它证明 CPU 帧缓存 + 脏矩形 + 行式缓冲可以做到 20–40 MiB 基线；
  但 100 MB 文件仍是 179 MiB（整篇解码），说明“文件级有界”需要 Winc 式的磁盘驻留，光省
  渲染基线不够。

### 2.2 idetea 0.29.1

- **UI**：`iced 0.14`（Elm 架构：Message → update → view 重建 UI 树，由所选渲染后端提交；
  本项目使用 `iced` 的默认特性，未单独指定后端）。编辑器核心是第三方 `iced-code-editor 0.7`
  的 fork（`Cargo.toml:72`，git rev `7db5306…`，为 inlay hints 虚拟文本加了 `idetea-main`
  分支）；`tea-editor` 只是包装 `CodeEditor::new(&text, &syntax_for(path))`（
  `crates/tea-editor/src/lib.rs:199, 368`），语法用 `two-face`。`tea-app` 的 LSP 管理器把
  进程工作目录（`launch.root`，默认 `current_dir`）作为 rust-analyzer 初始化根
  （`crates/tea-app/src/lsp.rs`）。
- **内存**：项目源码里没有发现 mmap/磁盘驻留/大文件降级路径（`crates/` 下仅搜索工具
  `tea-ext-search` 有 `MAX_FILE_BYTES = 4 MiB` 的跳过阈值；编辑器本身是示例
  `examples/large_file.rs` 测量 iced-code-editor 打开合成大文件的操作耗时，没有另做载体）。
  实测：空闲 159.6 MiB，100 MB 文件 526.0 MiB，8 MB Rust 源 268.8 MiB，2 MB Markdown
  71.0 MiB（旧批次 101.58）。这是“整篇文本 + 编辑器组件 + iced 栈”随文件线性增长的画像；
  LSP 整树复测 642.8 MiB，仅次于 silens 与 ochrepad。短板是大文件内存，强项是相对轻的
  空闲基线（比 silens 少约 286 MiB）与功能密度。

### 2.3 ochrepad 0.5.0

- **UI**：`egui/eframe 0.36.2` 立即式界面（`egui_dock` 停靠、`egui_commonmark` 预览），
  `main.rs:124-141` 配置 `NativeOptions` 的 wgpu surface：benchmark 时 `AutoNoVsync`，
  否则 `AutoVsync`，`desired_maximum_frame_latency = Some(1)`。Cargo 依赖为 eframe 默认特性，
  未显式声明 renderer（具体后端取决于 eframe 0.36 的默认特性，本轮未在本地核对源码）；
  无论具体后端，实测空闲 356.6 MiB 与 silens 的“框架+GPU 驱动栈”基线处于同一数量级，
  这说明 egui/立即式栈在 Windows 上的基线明显高于 lite/Winc。
- **内存**：
  - 文本 ropey 1.6.1；`ochrepad-fileio/src/lib.rs` 的 `MAX_LOAD_SIZE = 1 GiB`，注释说明
    文本在内存里存在多份（文件字节、解码文本、rope、撤销），超过上限拒绝打开以避免
    OOM；更大的文件走只读的大文件 Viewer（`bigfile.rs`，[`memory.md`](memory.md) 记录阈值
    默认 256 MB）。
  - 语法缓存：`ochrepad-syntax/src/lib.rs:39,41`：默认高亮大小上限 10 MB，最多缓存
    `100_000` 行缓存，超过后只缓存 viewport 内的行（行 463 的条件）。
  - 换行缓存按行数封顶，补全词索引用首字母分桶（见 [`memory.md`](memory.md) 第 53-55 行）。
  - 数据：空闲 356.6 MiB；100 MB 文件 475.6 MiB（只读 Viewer），2 MB Markdown 398.0 MiB
    （比 silens 改后的 461.4 低约 63 MiB，但高于 lite/winc/idetea）；LSP 整树 773.8 MiB。
- **对 silens 的启示**：同为 egui，ochrepad 的高基线不是单个实现问题；它用“Viewer 阈值、
  高亮/缓存上限”守住了文件级增量，但无法把基线拉低到 Winc/lite 的区间。这支持“严格内存
  目标需要换壳/换层”的既有评估。

### 2.4 silens（本项目的现状）

- **UI**：`eframe 0.38`/`egui 0.38` 立即式界面；默认 `wgpu`（D3D12），可显式用 `glow`
  （OpenGL）；`wgpu` 在驱动不可用时回退到 CPU shell（`hdrshot-egui-backend 0.2` +
  `softbuffer 0.4` + winit 0.30 的独立绘制路径，源码注释称 WARP 软适配器约每百万像素
  150 ms，而这个 CPU 绘制器一屏约 5 ms）。`renderer = software` / `--software` /
  `SILENS_RENDERER=software` 是可选的低内存路径；用户已于 2027-01-02 解除“默认渲染器
  不得设为 software”的约束，它也可以成为默认值（需同时评估手感）。
- **文本与内存**：
  - 文本/rope 来自 vendored Zed 的 rope/多片文本模型，正常文件整篇进 rope；`load_guard`
    `AUTO_LOAD_BYTES = 64 MiB`、原有 `READ_ONLY_BYTES = 32 MiB`、`MAX_EDIT_BYTES = 8 MiB`、
    `MAX_LOADED_BYTES = 128 MiB`：超过 64 MiB 的只读映射文件自动模式不再整篇读入，只有手动
    切到可编辑时才读，仍受护栏限制。
  - Markdown：`PAGE_BUDGET_BYTES = 1 MiB`，只读面超过 1 MiB 或编辑模式时走共享文本视图
    （不再保留整页排版）；1 MiB 以内仍整页排版。
  - 字体：`install_fonts` 安装 13 个 face，原始字节 56,889,340（54.25 MiB）；`SILENS_MEM_FACTS`
    阶段日志显示 software 的字体安装阶段 Private 增量约 63.7 MB（60.8 MiB），是最大单一可控项；
    语法用 syntect 5.3 + two-face 0.5。
  - 数据：改前空闲 446.1 MiB；改后（wgpu）idle 445.4、open_100mb 467.2、markdown 461.4；
    software 最新（映射索引去重后）idle 110.2、100MB 132.7、markdown 131.3；默认组首窗
    189–332 ms，software 组 286–360 ms；LSP 整树 wgpu 871.0、software 544.0（RA 约 415–427，
    余量主要在 117.5 MiB 的 software 主进程；详见 [`memory.md`](memory.md)）。
- **手感侧现状**：egui 自带滚动/输入批处理；silens 没有像 Winc 那样用 DWM 合成信号驱动
  帧、没有为滚轮整格做 125 ms 缓出与同向续接，也没有 ClearType 子像素路径；但本轮也没有
  silens 的运行时帧延迟数据，无法把“体感差距”拆成具体分值。这是下一步量化任务的入口。

---

## 3. 全部实测数据

内存采样方法见 [`memory.md`](memory.md) 第 6-21 行：Windows `GetProcessMemoryInfo`/
Toolhelp32 整树、隔离 profile、每场景 3 轮、中位数；LSP off 指关闭语言服务后再启动。

### 3.1 LSP off · 主进程 Private Bytes（MiB，9 场景，5 家）

来源：[`memory.md`](memory.md) 基线表（改动前）第 25-35 行。最低者列出供对照。

| 场景 | silens | idetea | lite | winc | ochrepad | 最低者 |
|---|---:|---:|---:|---:|---:|---|
| idle | 446.1 | 159.6 | 22.4 | 10.8 | 356.6 | winc 10.8 |
| open_1mb | 456.4 | 234.7 | 24.2 | 27.4 | 361.7 | lite 24.2 |
| open_10mb | 483.2 | 254.5 | 38.1 | 38.1 | 379.3 | winc/lite 38.1 |
| open_100mb | 729.6 | 526.0 | 179.4 | 26.8 | 475.6 | winc 26.8 |
| code_8mb_rs | 477.2 | 268.8 | 40.2 | 35.9 | 382.6 | winc 35.9 |
| json_4mb_json | 488.4 | 254.5 | 35.0 | 31.0 | 371.5 | winc 31.0 |
| longline_4mb_txt | 469.5 | 246.7 | 38.0 | 31.3 | 385.4 | winc 31.3 |
| markdown_2mb_md | 638.2 | 71.0 | 29.5 | 31.8 | 398.0 | lite 29.5 |
| table_2mb_csv | 483.7 | 199.8 | 25.8 | 28.6 | 372.5 | lite 25.8 |

### 3.2 silens 改前 / 改后 / software（主进程 Private MiB）

来源：[`memory.md`](memory.md) 的复测表。改后＝64 MiB 自动整读上限 + 1 MiB Markdown
页预算；software＝显式 `--silens-renderer software`，取映射索引去重后的 3 轮中位（默认仍为
wgpu/D3D12；去重前的旧 software 数据见 memory.md）。

| 场景 | 改前 | 改后（默认 wgpu） | 变化 | software 最新中位 |
|---|---:|---:|---:|---:|
| idle | 446.1 | 445.4 | -0.7 | 110.2 |
| open_1mb | 456.4 | 456.6 | +0.2 | 129.7 |
| open_10mb | 483.2 | 481.1 | -2.1 | 154.6 |
| open_100mb | 729.6 | 467.2 | **-262.4** | **132.7** |
| code_8mb_rs | 477.2 | 479.0 | +1.8 | 153.0 |
| json_4mb_json | 488.4 | 490.5 | +2.1 | 157.2 |
| longline_4mb_txt | 469.5 | 473.3 | +3.8 | 139.6 |
| markdown_2mb_md | 638.2 | 461.4 | **-176.8** | 131.3 |
| table_2mb_csv | 483.7 | 481.3 | -2.4 | 147.1 |

改后主进程 Working Set（silens）：idle 471.8、open_100mb 583.5（改前 842.6）、
markdown_2mb_md 488.5（改前 636.9）。最新 software 的 Working Set：idle 127.0、
open_100mb 248.2，其余（按场景）148.1–172.0。

### 3.3 LSP on 整树公平复测（`lsp_rust`，3 轮中位）

来源：[`memory.md`](memory.md) 第 137-160 行。idetea 已修正为从 fixture 工程根启动。

| 指标 | silens | idetea | lite | winc | ochrepad |
|---|---:|---:|---:|---:|---:|
| 主进程 Private（MiB） | 447.0 | 238.1 | 22.8 | 11.4 | 370.8 |
| 整树 Private（MiB） | 871.0 | 642.8 | 453.2 | **441.6** | 773.8 |
| 整树 Working Set（MiB） | 951.1 | 701.7 | 527.1 | 519.2 | 834.3 |
| 首窗可见时间（ms） | 212 | 280 | 266 | 129 | 120 |

silens 改用 software 渲染的同类测量（2027-01-02，3 轮中位）：主进程 Private 117.5 [117.3–119.8]、
整树 Private 544.0 [541.8–554.4]、整树 Working Set 614.1 [613.5–622.1]、首窗 258 [217–318] ms；
子进程约 424.2–437.1 MiB（rust-analyzer 约 414.5–427.3、rustup 2.8、conhost 1.2、两个
proc-macro-srv 各 2.9）。software silens 整树低于 idetea/ochrepad，仍高于 lite/winc。

### 3.4 历史批次补充指标（2026-12-27，5 家 × 7 场景，8000 ms 末次采样）

来源：2026-12-27 横向对比批次（silens 0.2.1；主进程口径；三轮中位数）。该批次与 3.1–3.3 不是
同一批汇总：例如 idle 的 winc 在此批为 9.82、仓库文档为 10.8；silens 在此批为 445.51、文档为
445.4；该批次没有 `open_1mb` 与 `open_10mb` 两行。这里完整列出供核对趋势，**不要与 3.1–3.3
的数字混用**。该批次的窗口时延定义为 `Process.Start` 到主窗口句柄首次非零，**不代表首帧或
可交互就绪**；silens 的 Markdown/CSV 走默认的可视化/表格视图，与 Winc/lite 此时主要走纯文本
或语法高亮的路径不是同等功能成本，**空闲与 100 MB 纯文本最可比**。

**Working Set（MiB）**

| 场景 | silens | idetea | lite | winc | ochrepad |
|---|---:|---:|---:|---:|---:|
| idle | 489.41 | 169.65 | 39.80 | 34.22 | 367.83 |
| open_100mb | 859.78 | 464.35 | 192.99 | 54.45 | 485.51 |
| code_8mb_rs | 524.12 | 320.46 | 82.88 | 63.70 | 397.52 |
| json_4mb_json | 530.35 | 262.52 | 52.40 | 58.58 | 393.12 |
| longline_4mb_txt | 515.54 | 259.48 | 51.14 | 58.94 | 389.16 |
| markdown_2mb_md | 697.23 | 109.34 | 47.20 | 60.40 | 409.66 |
| table_2mb_csv | 522.21 | 208.87 | 43.54 | 56.23 | 387.08 |

**峰值 Working Set（MiB）**

| 场景 | silens | idetea | lite | winc | ochrepad |
|---|---:|---:|---:|---:|---:|
| idle | 501.63 | 176.26 | 39.80 | 50.26 | 377.09 |
| open_100mb | 879.30 | 762.96 | 192.99 | 54.46 | 542.05 |
| code_8mb_rs | 533.84 | 344.07 | 96.49 | 63.72 | 406.31 |
| json_4mb_json | 545.82 | 273.30 | 52.41 | 58.64 | 393.56 |
| longline_4mb_txt | 526.50 | 270.38 | 70.28 | 58.96 | 493.80 |
| markdown_2mb_md | 699.67 | 110.07 | 47.21 | 60.42 | 416.52 |
| table_2mb_csv | 541.41 | 213.73 | 43.55 | 56.62 | 387.88 |

**窗口出现时延 WindowMs（ms；主窗口句柄首次非零，不等于首帧或可交互；每场景 3 轮中位数）**

| 场景 | silens | idetea | lite | winc | ochrepad |
|---|---:|---:|---:|---:|---:|
| idle | 98 | 168 | 137 | 69 | 62 |
| open_100mb | 115 | 211 | 749 | 69 | 62 |
| code_8mb_rs | 109 | 200 | 257 | 92 | 74 |
| json_4mb_json | 113 | 195 | 177 | 80 | 60 |
| longline_4mb_txt | 114 | 193 | 396 | 71 | 72 |
| markdown_2mb_md | 111 | 168 | 170 | 61 | 61 |
| table_2mb_csv | 139 | 169 | 156 | 59 | 65 |

该历史批次的原始汇总还包含 `PeakWsMB`、`CpuMs`、`Threads` 列、`Kind`/`CheckpointMs`
（1000/3000/8000 三个检查点）及逐轮记录。按 [`memory.md`](memory.md) 的方法，正式口径以
入库文档中的汇总为准。

### 3.5 关键结论一页

- **Winc 在内存上是全场最低且几乎与文件大小无关**：LSP off 空闲 10.8 MiB（2026-12-27 历史
  批次 9.8–9.82），100 MB 仅 26.8 MiB，2 MB Markdown 31.8 MiB；LSP on 整树 441.6 MiB 也为
  五家最低，其中主进程仅 11.4 MiB。
- **lite-anvil 是最轻的“传统整篇载入”实现**：22.4 MiB 空闲；超 20 MB 软限后切换只读/纯文本/
  关 LSP，硬限 4 GB；100 MB 仍要 179.4 MiB。只读 2 MB Markdown 29.5 MiB。
- **idetea 是中等基线、随文件增长**：空闲约 159 MiB，100 MB 526 MiB，Markdown 71 MiB
  （旧批次 101.6 MiB）；LSP 整树 642.8 MiB。
- **ochrepad 是 egui 类的高基线**：空闲 356.6 MiB，100 MB 475.6 MiB（只读 Viewer），
  Markdown 398.0 MiB，LSP 整树 773.8 MiB；有语法/缓存上限但基线降不到 Winc/lite 区间。
- **silens**：两处自伤已修（100 MB -262 MiB、Markdown -177 MiB），映射索引重复又修掉
  100 MB 的 10.4 MiB；但 auto/wgpu 默认路径基线仍最高。software 已把 idle 降到 110.2 MiB、
  100MB 132.7、Markdown 131.3，LSP 整树 871.0→544.0；software 仍高于 lite/Winc 的 idle、
  小文件与整树（544.0 对 441.6/453.2）。2027-01-02 起 software 可作为默认候选，110 MiB
  的来源已拆清：字体安装约 64 MB、窗口/表面约 26 MB、首帧后保留约 12 MB、进程底约 13 MB。

---

## 4. 对 silens 的下一步建议

按“先量数据、再做可逆小改动、最后决定是否动架构”排序：

1. **先把体感差距做成数字（不改产品行为）**：给 silens 加与 Winc `WINC_FRAME_LOG` 同类的
   帧日志（绘制耗时 p50/p95、输入事件→下一帧呈现的延迟、因呈现忙跳过的帧数、动画期间
   实际帧率）；在 Winc 上开 `WINC_FRAME_LOG` 跑同一组脚本（滚轮整格滚动、触控板连续滚动、
   快速打字、hover、打开大文件）。目标：确认“手感/流畅”差距是落在输入到画面延迟、滚轮
   平滑度还是帧率稳定性上，再决定投资顺序。
2. **直接可移植的手感改造（egui 内可做，低耦合）**：滚轮整格的 125 ms 三次缓出 + 同向续接
   + 每刷新最多一帧；实现时应接管 egui 自身的滚动动画以免叠加。先做成可开关的实验项并
   以第 1 步的指标验收；同时评估是否值得把触摸惯性（0.998/ms、50 px/s 阈值）加入。
3. **视觉通透的可行拆解**：
   - 低成本：确认/补齐“应用内背景图层”（参考 Winc 的 `ui_background_image` / 0–100% 不透明度
     / fit 模式），而不是透明窗口或 Acrylic；背景图存在时检查悬停/选中/表格覆盖块是否仍
     保持统一对比度。
   - 高成本：ClearType 子像素抗锯齿与 hinting 需要脱离 egui 的灰阶字形图集，改文本
     光栅/着色路径；在投入前先做小样对比（同一字体、字号、缩放下与 egui 灰阶的截屏）。
     本轮不建议直接改动。
4. **内存方向**：现有 64 MiB 自动整读上限、Markdown 1 MiB 页预算与映射索引去重（100 MB
   143.1→132.7 MiB）是正确的止损；software 约 110 MiB 已拆清：字体安装 +63.7 MB 是最大
   可控项（13 个 face 原始 56.9 MB，其中 CJK bold+Hangul 共 30.34 MB 可按需延迟，乐观估计
   idle 可降到约 75–80 MiB，需实现与中文/韩文显示验收）。若要继续追平 Winc/lite 的
   “文件级”，还需把 1–64 MiB 编辑面也改成磁盘驻留/分块索引 + 编辑片段表（Winc `LargeText`
   路线），并替换 egui/窗口层，属于大工程。严格逐场景目标仍按 [`memory.md`](memory.md)
   的评估；2027-01-02 起允许把 software 作为默认候选，但切换前要先量化整屏重绘的手感。
5. **是否重做 UI/渲染栈**：若你的优先级是 Winc 那种整体质感（而不是单纯省内存），建议
   把它作为独立的设计立项评估（类似 Winc 的自有轻量 UI + CPU 自绘 + 清晰字体路径能同时
   解决基线与手感），而不是在现有 egui/wgpu 上继续做补丁式优化；评估需覆盖现有 egui 依赖
   面（悬停浮窗、Markdown 预览、主题、IME、设置页、LSP UI）的迁移成本。该决策超出本轮
   文档范围，留给后续讨论。

---

## 参考

- [`memory.md`](memory.md)：内存测量方法、数据、LSP 公平复测、严格目标评估。
- `docs/conventions.md`「渲染器」：渲染器选项与默认值取舍（software 已可为默认）。
- 对手源码位置（按版本目录）：`Winc-0.3.1030/crates/winc-app/src`、
  `lite-anvil-2.18.7/anvil-core/src`、`idetea-0.29.1/crates`、`ochrepad-0.5.0/crates`；
  silens 对手副本的获取与放置见 `scripts/mem-bench/README.md`。
- Winc 关键文件：`crates/winc-app/src/windows/display_link.rs`、
  `crates/winc-app/src/app/animation.rs`、`crates/winc-app/src/app/scroll/wheel.rs`、
  `crates/winc-app/src/app/scroll/fling.rs`、`crates/winc-app/src/app/lifecycle/window.rs`、
  `crates/winc-app/src/app/lifecycle/damage.rs`、`crates/winc-app/src/app/lifecycle/appearance.rs`、
  `crates/winc-app/src/app/lifecycle/wallpaper.rs`、`crates/winc-app/src/windows/corners.rs`、
  `crates/winc-editor/src/document/large.rs`、`crates/winc-editor/src/document/disk.rs`。
