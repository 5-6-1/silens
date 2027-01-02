# CPUI 迁移计划：从 egui/eframe/softbuffer 到 CPUI 0.5.0

状态：进行中（2027-01-02 启动）。用户决定直接在主工作树完成完整替换，不做独立可运行原型；
只在必要时用分支提交保证可回滚。相关实测见 `docs/memory.md`，对手对照见
`docs/editor-strategies.md`。

## 目标与范围

- 目标：全部 UI（窗口/呈现、标题栏、菜单、命令面板、设置、编辑区、Markdown/图片/表格视图、
  查找、终端、对话框、LSP 浮窗与补全、诊断展示）改用 `cpui`，最终从 `Cargo.toml` 与代码中
  移除 `eframe`、`egui`、`egui_extras`、`egui-winit` 及旧 `wgpu`/`glow`/`softbuffer` 呈现路径。
- 不在本次目标内：重写文本模型、语法解析、LSP 协议与会话、配置系统、命令系统；这些保持行为
  不变，只替换它们的 UI 消费侧。
- 依赖：`cpui = "=0.5.0"`（Apache-2.0，edition 2024，rust-version 1.89，crates.io 2026-12-31
  发布；官网 https://cpui.io/zh-cn/ ，源码 https://github.com/DEEIX-AI/cpui ）。Winc 为
  GPL-3.0，只借鉴设计思路，不复制其代码。

## 整体架构分析

- 当前代码约 758 个 `.rs` 文件中 353 个引用 egui，`src/app/ui` 118 个文件中 82 个引用 egui；
  UI 状态（主题、窗口布局、面板开关、编辑视图缓存）与核心状态（文件/rope/配置/LSP 会话/
  命令）混在同一层。
- 迁移边界按「核心状态与命令」/「纯度很高的渲染与文本布局」/「UI 壳层与交互」划分：
  1. 核心状态：`types/`、`text`/Zed 模型、配置加载与写回、LSP 客户端、终端会话、文件系统；
  2. 可复用渲染：syntax、highlight、图片/markdown 排版尽量保持纯数据输入输出；
  3. egui 适配层：所有 `egui::*` 类型引用、`eframe::App`、`ctx.input`、`Ui`、绘制与事件。
- CPUI 与 egui 同为即时模式：`impl App for X { fn ui(&mut self, ui: &mut Ui) }`，状态仍在应用
  结构体中；因此逐屏移植可行，但不是类型级别的直接替换，需要逐个控件和事件路径改写。
- 设计模式考量：优先保持现有状态机/命令分发不变，新 UI 层只做「读取状态 → 发命令」，
  避免在迁移中重写业务规则；公共主题 token（颜色、间距、字体、圆角）从 egui 类型抽成 UI
  无关结构；对 CPUI 的自定义渲染能力先查清 API 再决定自绘边界。

## 阶段（按可交付拆分）

1. **数据与评估落盘**：`docs/memory.md` 追加分项优化清单与本计划；固定 CPUI 版本并读通其
   API（窗口、事件循环、字体/IME、绘制、自定义控件、测试工具）。
2. **新壳层**：入口与窗口创建改为 CPUI；主题/字体（按需加载）、DPI、标题栏、菜单栏、底部/
   侧边栏容器、快捷键与事件循环跑通；核心状态可挂载。
3. **核心状态去 egui 化**：去掉状态结构体中的 egui 类型与缓存，保留命令测试。
4. **编辑区迁移**：文本/代码视图、光标/选区/滚动、查找、Markdown/表格/图片视图、标签页。
5. **外围面板**：设置、命令面板、菜单、文件/目录对话框、终端、状态栏、通知等。
6. **LSP 浮窗**：hover/补全/签名/重命名/诊断展示与键盘导航。
7. **清理与验收**：删除 egui 依赖与残留代码；`cargo check`、`cargo clippy --all-targets -- -D
   warnings`、`cargo test`、`cargo fmt --check`；按 `scripts/mem-bench` 复测 idle/10MB/100MB/
   markdown/LSP 并更新 `docs/memory.md`。

## 失败模式与对策

- CPUI 0.5.0 缺少必要的自定义绘制、富文本、停靠/多面板、文本选择或浮窗能力 → 先读源码/API，
  在对应阶段用 CPUI 的绘制回调或 `cpui-render` 补足；若某能力完全缺失，记录缺口并评估最小
  自绘层（不复制 Winc GPL 代码）。
- 版本新、迭代快（约一个月 13 个版本）→ 精确锁 `=0.5.0`，升级单独提交。
- IME/中文输入、剪贴板、无障碍、高对比度回归 → 每个壳层里程碑做真实窗口冒烟；保留现有文本
  模型测试，关键交互写 CPUI 测试或手动验收清单。
- 迁移期编译长期失败、旧 egui 与新 CPUI 并存难维护 → 按阶段提交，尽量先让新入口独立可编译，
  再逐屏切换；不要长期维护两套默认 UI。
- 性能不达标（例如固定字体/整屏重绘、大文件视图）→ 把 `SILENS_MEM_FACTS` 阶段日志与
  mem_monitor 接到新壳层；CPUI 的官网 28 MB 是 800×600、macOS 0.1s 数据，本机为
  1150×1390@200%，以实测为准。
- 失去 GPU 路径（CPUI 为 CPU 即时模式）→ 这是用户明确选择的方向；若未来需要 GPU，由后续
  独立评估再决定，不在本次保留两套呈现栈。

## 回滚方案

- 每个阶段在 `main` 上以独立提交推进；迁移前 HEAD 为 471d5fb（含之前内存改动）。若回归可在
  阶段边界 `git revert` 或从标签恢复。
- 依赖只变更多个 crate 的 Cargo.toml/lock；在清理阶段之前不删除旧 egui 代码，便于比对和
  逐步移植；清理后旧实现仍可从 git 历史取回。
- 涉及入口切换时用一次性可逆提交，先保证 `cargo check` 再继续。

## 测试策略

- 核心单元/集成测试不放宽：现有约 2000 个测试保持通过；只在 UI 类型移除后做等价行为断言
  调整，并说明原因。
- 新 UI 用 CPUI 自带测试工具（`cpui-test` 如可用）覆盖基本壳层；编辑器关键行为（打开文件、
  编辑、撤销、查找、设置读写、LSP 状态）用现有测试与非 UI 层测试保证。
- 手动验收清单：首窗时间、中文输入法、复制粘贴、窗口缩放、滚动、主题切换、深浅色、各文件
  视图、LSP 浮窗。
- 内存/性能：复用 `scripts/mem-bench`，至少 idle、open_1mb、open_10mb、open_100mb、
  markdown_2mb、code_8mb_rs、lsp_rust；记录到 `docs/memory.md`。

## 复杂度与性能分析

- 复杂度集中在前 353 个 egui 引用文件的逐屏移植与状态解耦，属于多子系统长期重构；文本模型
  与 LSP 协议不重写，风险可控。
- 性能收益预期：移除 wgpu/glow D3D12 驱动栈（实测 idle 约 335 MiB 驱动栈）与 egui/eframe
  基座，CPU 即时模式 + 按需字体 + 大文件按需加载，目标把主进程 idle 从 110.2 MiB（software）
  向 tens-of-MB 区间推进；具体数值待实测，不预设达标承诺。
- 主要成本是 CPUI 对现有 UI 细节的覆盖度与自研适配；先做可编译壳层、再逐屏迁移，保持里程碑
  可验收。

## 进展记录

### 里程碑 1：首个 CPUI 切片（2027-01-02）

- 依赖固定 `cpui = "=0.5.0"`；环境变量 `SILENS_UI=cpui` 启用新前端，未设置时仍走 eframe。
- 启动打开逻辑抽到 `src/app/startup_open.rs`，两个前端共用同一份初始标签状态。
- `src/cpui_ui/` 已接入：CPUI 集成标题栏（窗口按钮由 CPUI 自动绘制，内容让出
  `ui.title_bar_insets()` 的右侧）、由 silens `Palette` 映射的主题、标签栏切换、只读正文的
  虚拟行列表与状态栏；关闭窗口时执行 LSP shutdown、备份与设置落盘。
- debug 构建冒烟：打开 `docs/memory.md` 后窗口存活，Working Set ≈ 60.6 MiB，Private ≈ 39.6 MiB。
- 质量门：`cargo fmt`、`cargo clippy --all-targets -- -D warnings`、`cargo test --bin silens`
  通过（2001 passed / 0 failed / 2 ignored）。第一次全量测试曾有一例设置下拉测试在并发下报
  `missing setting Renderer`，单独运行与重跑全量均通过，保留观察。
- 下一步：编辑交互（键盘/IME/选区/复制粘贴/右键）、菜单与命令、查找、设置与对话框、侧栏/
  大纲/终端、LSP 浮窗、文件对话框、控制服务器唤醒、无障碍；全部迁完后移除 egui/eframe 并
  重新跑 mem-bench 与手感验收。
- 组件更换建议持续记录在 `docs/cpui-component-suggestions.md`；凡是会改变视觉或交互的替换，
  必须等用户批准后再动手。

### 里程碑 2：菜单栏、快捷键与未保存确认（2027-01-02）

- 新增 `src/cpui_ui/menu.rs`：`cpui::actions!` 定义 `ShellAction`，`Keymap` 绑定
  `mod-n/o/s/shift-s/w/q/z/shift-z/y`；菜单栏含文件（新建、打开文件/文件夹、保存、另存为、
  关闭标签、退出）、编辑（撤销、重做）、视图（自动折行，带勾选态）。执行时直接调用现有核心
  命令（`new_untitled`、`open`、`run(Op::Save)`、`save_as`、`request_close`、`undo_in_model`、
  `body_wrap`/视图设置），剪贴板、查找、跳转、设置、重命名仍留给 egui 壳层（CPUI 面板尚未移植）。
- `src/cpui_ui/shell.rs` 新增「有未保存的修改」对话框：复用现有 i18n 文案与 `pending_targets`，
  关闭标签/退出时支持保存、不保存、取消；保存走 `save_tab`/`save_all_dirty`，不保存时调用
  `forget_backup` 并清脏标记。`close_requested` 在存在未保存修改时置 `Pending::Quit` 并返回
  `false`，由该对话框确认后才调用 `shutdown`（LSP shutdown、`backup_force`、`persist`）并
  `ui.quit()`；无修改时直接释放资源关闭。
- 真实窗口冒烟（debug，`SILENS_UI=cpui`，CUA）：菜单栏/三个菜单与条目正确渲染；`文件→新建`
  出现未命名标签；Ctrl+W 弹出关闭标签确认，点「不保存」后标签关闭；Ctrl+N 后点系统关闭按钮
  弹出「关闭窗口」确认且窗口保持打开，点「不保存」后进程退出。窗口启动后 Working Set
  ≈ 45.0 MiB、Private ≈ 24.8 MiB（未加载编辑缓冲的只读预览状态，仅作冒烟记录）。
- 质量门：`cargo fmt`、`cargo clippy --all-targets -- -D warnings` 通过；
  `cargo test --bin silens`：2001 passed / 0 failed / 2 ignored。
- 下一步：编辑交互（键盘/IME/选区/复制粘贴/右键）与可写正文视图；查找/跳转与设置面板；
  侧栏/大纲/终端、命令面板、LSP 浮窗、文件对话框、控制服务器唤醒、无障碍；全部迁完后移除
  egui/eframe 并重新跑 mem-bench 与手感验收。
