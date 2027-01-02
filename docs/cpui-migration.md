# CPUI 迁移计划：从 egui/eframe/softbuffer 到 CPUI 0.5.0

状态：方法纠正后重新起算（2027-01-02）。目标不变：把所有 UI 完整迁移到 CPUI 0.5.0，最终移除
`eframe`、`egui`、`egui_extras`、`egui-winit` 与旧 `wgpu`/`glow`/`softbuffer` 呈现路径，保留
silens 现有功能、框架与测试。相关实测见 `docs/memory.md`。

## 硬约束：迁移必须走 silens 自己的框架

界面分工以 [framework.md](framework.md) 为准，任何 CPUI 代码不得绕开：

- 外壳只负责窗口带、标签条、主菜单、配置胶囊、`?`、侧栏/大纲的框与拖拽、底栏位置、未保存
  确认与通知等外壳浮层；外壳不按配置名字分支，不实现某个配置的正文或编辑规则。
- 正文、正文滚动之外的呈现、配置浮层、快捷工具槽、文档命令槽、底部提示/输入行属于各
  `Configure`（`RenderConfigure`、`Configure`、`Render`、`Host`）；默认文本的编辑、光标、补全、
  Space / `g` / `:`、状态行都属于 `configure/plain/`。
- 每帧顺序固定为：配置浮层 → 配置身体 → 外壳浮层；配置注册表 `CONFIGURES` 的八项配置
  （Markdown、CSV、JSON、SVG、图片、设置、默认、十六进制）都必须经同一套分发到达；只读是
  默认配置的参数与标签页守卫，不是独立配置。
- 打开的文档缓冲区是唯一数据源；渲染路径不持有或重建缓冲区；副作用通过 `Host` 与 `Command`
  回到外壳。核心状态、命令、LSP、配置与存储不重写。

## 已撤回的错误尝试（2027-01-02）

首版 CPUI 接入（`676bd88`、`9db4c34` 及未提交的 `editor.rs`）在 `src/cpui_ui/` 里另写了一个
精简前端：自己画标签与正文、自己用 `Doc` 处理键入/删除/caret，再逐步补菜单和对话框。它
直接调用核心命令和 `Doc`，完全绕开了 `CONFIGURES`、`Render::body`/`Render::draw`、`Host`、
`Command`、`document_tools()`、`overlays()` 与默认文本配置。结果是只有一个能敲字的独立
  demo，既不是原版 silens 的界面框架，也不是各配置的迁移；相关内存数字只代表这个精简壳，
不能当作迁移收益。

处理：从主工作树移除 `src/cpui_ui/`、`SILENS_UI=cpui` 入口与 Cargo 的 CPUI 依赖，恢复原有
入口；保留中性的 `src/app/startup_open.rs` 提取与文档。两个提交留在历史中仅作 API 调研
记录，不再作为实现基础。

## 正确路线：先接通框架，再逐屏等价迁移

1. **框架接入（先做）**：CPUI 窗口壳承载 `App`，按 `app/ui/chrome/frame.rs` 的顺序跑完整帧
   管线；把 `Configure`/`Render`/`Host` 的 UI 消费侧从 egui 类型迁到 CPUI 可用的呈现边界，
   让配置分发、配置浮层、工具槽、通知/确认、侧栏/大纲与状态行都由框架真实产出，不再有
   第二个编辑器。UI 输入事实 `configure/input_facts.rs` 同步改为 CPUI 事件来源。
2. **外壳与各配置等价移植**：标题栏、标签、主菜单、配置胶囊、侧栏/大纲、提示/状态行、
   对话框按原版布局和交互逐项对齐；九个配置的正文视图、浮层、工具槽与输入逐项迁移。
   Markdown 渲染页/大纲、代码语法高亮/折叠、CSV 表格、图片/SVG/JSON/十六进制、设置卡片、
   只读/默认文本都走各自配置，而不是在壳里重写。
3. **清理与验收**：全部切换后删除 egui/旧呈现依赖与残留代码；过
   `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`；用
   `scripts/mem-bench` 复测 idle/10MB/100MB/markdown/LSP 并更新 `docs/memory.md`；
   在真实窗口验收中文输入法、复制粘贴、缩放、主题、各视图和 LSP 浮窗。

在框架接入完成前，不把 CPUI 路径作为可用的产品入口对外展示；集中迁移期以原有 egui 前端
作为唯一视觉与交互基准，只有通过框架、覆盖完整界面后，CPUI 才称为“迁移完成”。

## 当前进展（2027-01-02）

- `Cargo.toml` 增加 feature 门控的可选依赖 `cpui = "=0.5.0"`（`[features] cpui = ["dep:cpui"]`）。
  默认构建不编译 CPUI，仍以 eframe/egui 为唯一界面；在完整界面接通前不恢复 `SILENS_UI`
  或任何半成品入口。
- `src/configure/dispatch/cpui.rs` 定义 CPUI 侧渲染契约：`CpuiView` 与 `CpuiRender`，钩子镜像
  `Render`（`draw`、`wants_text_body`、`wants_conf_form`、`overlays`、`document_tools`、
  `switch_mode`、`goto_line`、`current_line`、`refreshed`、`typed`、`wants_repaint`、
  `take_chords`、`byte_at`），不依赖 egui 类型。
- `RenderConfigure::cpui_render` 返回 `Option<Box<dyn CpuiRender>>`，默认 `None`；壳层只问同一
  配置对象要渲染器，不按配置名分支，也不存在静默占位实现。
- `docs/framework.md` 同步更正配置表为八项（只读是参数不是配置）以及两条身体的真实契约。
  已通过 `cargo check`、`cargo clippy --all-targets -- -D warnings`（默认与 `--features cpui`
  两套）与默认 `cargo test`（1999 通过、2 忽略、集成 9 通过）。
- 首个 CPUI 渲染器落地：`src/configure/json/cpui.rs` 实现 `CpuiRender`，由
  `JsonConfigure::cpui_render` 返回（仅 `feature = "cpui"`）。容器展开状态由渲染器自己按
  路径维护（默认展开规则与 egui 端一致：深度 < 2 且子项 ≤ 500），可见行压平后交给
  `cpui::List` 虚拟化绘制；叶子右键菜单提供复制路径/值；`scroll_offset` 与 CPUI 的
  `(row, within-row)` 滚动状态互转。无头测试用 `cpui::Context::frame` + `Offscreen` 真实
  绘制三帧并检查像素变化，另有展开/折叠/超大容器行数单测
  （`src/configure/json/cpui_tests.rs`）。
- 契约已去 egui 类型：`CpuiView.palette` 改为 `&CpuiPalette`（`cpui::Color` 镜像，含 20 个
  语义色与 6 个语法色），`cache` 字段移除，纹理/缓存由各 CPUI 渲染器自己持有；唯一的
  双色桥接在 `src/theme/cpui_palette.rs`（egui `Palette` → `CpuiPalette`）。JSON 渲染器
  改用 `CpuiPalette` 后无头测试通过。
- 输入词汇已从 egui 抽出：`src/configure/input/` 提供 UI 无关的 `Key`（全部逻辑键、
  `name`/`from_name` 解析、功能键判定）与 `Modifiers`（字段、组合、逻辑匹配）；egui 类型与
  中性类型之间只在 `egui_bridge.rs` 做转换。`Chord` 字段改为中性 `Key`，`matches` 接受
  `impl Into<Modifiers>`/`impl Into<Key>`；`InputFacts::modifiers()` 返回中性 `Modifiers`，
  `InputFacts::pressed()` 接受任意可转为中性 `Key` 的键。现有 2004 个测试（另 2 个忽略）
  与 `clippy --all-targets -- -D warnings` 全部通过。
- `InputFacts` 的键位认领接口同步中性化：`consume`、`drop_pressed_key`、`consume_chord`
  接受 `impl Into<configure::input::{Key, Modifiers}>`，内部再桥接到 egui 的
  `consume_key`；架构守卫测试已更新为检查新签名。
- 事件快照已中性化：`InputFacts` 捕获并对外提供 `configure::input::InputEvent`
  （`Key`/`Text`/`Paste`/`Copy`/`Cut`/`ImePreedit`/`ImeCommit`/`PointerButton`/
  `MouseWheel`），内部保留平行的原始 egui 事件用于精确认领；13 个语言层与输入消费者
  （LSP 悬停/补全、重命名与片段输入、只读提示、键盘映射、配置快捷键、Markdown 分页、
  Hex、Helix 键位、指针与滚动）全部改读中性事件。2004 个测试（另 2 个忽略通过），
  `cargo fmt --check` 与 `cargo clippy --all-targets -- -D warnings` 通过。
- 命令侧的窗口副作用抽成端口：`src/app/shell_port.rs` 定义 `ShellPort`（复制文本、注入
  快捷键、关闭窗口），`App::apply`、`copy_selection`、`copy_file_path`、
  `finish_pending`、`answer_pending` 改收 `&dyn ShellPort`，不再直接写 egui 类型；
  `src/app/ui/egui_shell.rs` 是 egui 的唯一实现，现有调用点与 2004 个测试（另 2 个忽略）
  行为不变，`fmt`/`clippy --all-targets -- -D warnings` 通过。
- 端口补上帧调度：`ShellPort::request_repaint`/`request_repaint_after`，备份定时
  （`backup_dirty`）、大文件加载的让路与延迟读取（`start_a_pending_load` 改为显式接收
  本帧 `&InputFacts`）、LSP 重命名与片段输入（`ensure_live`/`handle_keys`/`cancel`/
  `confirm`）不再接触 `egui::Context`；`poll_pointer` 去掉未用参数。原有 2004 个测试加
  `shell_port` 守卫测试（共 2005 通过、2 忽略）与
  `clippy --all-targets -- -D warnings` 通过，大文件加载单测在默认上下文中显式捕获输入事实。
- 输入事实拆成中性快照 + 认领后端：`src/configure/input/{geometry,snapshot}.rs` 定义
  `Point`/`Vector`/`InputSnapshot`；`InputFacts` 改为用 `RefCell<InputSnapshot>` 持有
  全部指针、滚轮、时间与焦点事实，`src/configure/input_facts_backend.rs` 的 `Backend`
  分 egui（保留 raw 队列与 `consume_key` 语义）与中性（只过滤快照并把复制文本收进缓冲）
  两种；新增 `InputFacts::from_snapshot` 与 `take_copied_text`，egui 几何转换只留在
  `egui_bridge.rs`，所有消费者改收中性 `Point`/`Vector`。守卫测试同步更新并豁免后端
  文件，另加 4 个中性路径单测；全量测试 2009 通过（另 2 个忽略）、9 个集成测试通过，
  `cargo fmt --check` 与 `clippy --all-targets -- -D warnings` 通过。
- 下一步：让 CPUI 前端按帧采集 `InputSnapshot` 并接上 `take_copied_text` 的剪贴板，
  再按真实帧顺序抽取 CPUI 可直接消费的命令边界，并逐配置提供 `cpui_render` 实现。

## 设计模式与架构考量

- 保持 `App` 的状态机与命令分发，只替换它们的 UI 消费侧；不为 CPUI 另写一套状态或编辑器。
- `Host` / `Command` / 配置注册属于框架骨架，优先保持签名与职责稳定；需要改的仅是直接
  依赖 egui 的 UI 参数与事件/绘制适配。
- 先查清 CPUI 0.5.0 的窗口、画布、输入、IME、浮层、列表、菜单与字体 API（调研事实保留在
  历史提交与 `docs/cpui-component-suggestions.md`），缺口用 CPUI 自己的 canvas/绘制回调
  补足；不复制 GPL 代码。
- 组件替换若会改变现有视觉、交互或键位，逐个登记并等用户批准；等价移植不需要逐项批准，
  但要在建议表登记。

## 失败模式与回滚

- CPUI 缺少必要绘制/输入/浮层能力 → 在配置的 CPUI 身体内用其 canvas 自绘兜底，并记录缺口。
- 双后端并存导致长期编译不过 → 以框架接通的垂直切片推进，每个切片可编译；新入口在完整
  之前不默认启用。
- IME/中文/剪贴板/无障碍/高对比度回退 → 每个配置迁移都做真实窗口冒烟并保留核心测试。
- 版本升级风险 → 精确锁 `=0.5.0`，升级单独提交。
- 回滚：本阶段起点为 `9db4c34` 之后的工作树清理提交；旧 egui 前端一直保留到替换完成，
  任何失败可停用新入口并按提交回退。

## 测试策略

- 约 2000 个现有测试不放宽；框架守卫（外壳不点名配置、分发走 trait、设置与文档同路径等）
  继续通过，并新增 CPUI 路径的守卫，禁止壳内直接实现正文编辑。
- CPUI 壳层用 `cpui` / `cpui-test` 做帧级测试；真实窗口覆盖打开示例、九类文件视图、编辑、
  未保存确认、设置读写与 LSP。
- 内存/性能复用 `scripts/mem-bench`：idle、open_1mb、open_10mb、open_100mb、markdown_2mb、
  code_8mb_rs、lsp_rust；记录到 `docs/memory.md`。

## 复杂度与性能分析

- 复杂度集中在 egui 耦合的 UI 消费侧：核心模型、LSP 与配置逻辑不动；最大成本是八项配置
  与外壳、浮层的逐屏移植和输入适配。
- 性能目标不变：移除 wgpu/glow 等驱动栈与 egui/eframe 基座，按需字体与按需加载结合，把
  idle 从 110.2 MiB（software）向 tens-of-MB 推进；以完整界面实测为准，不拿精简 demo 的
  数字做承诺。

- CPUI 输入桥：src/configure/input/cpui_bridge.rs 实现 CpuiInputCapture::capture(&cpui::Input) -> InputSnapshot（跨帧维护指针位移、按压原点、双击/三击与次键释放）和 orward_copied_text；覆盖快捷键/文本/剪贴板/滚轮/IME/指针共 12 个单测，clippy --features cpui --all-targets -- -D warnings 通过。
