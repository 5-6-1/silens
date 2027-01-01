# 配置层重构独立审计与待办总表

审计日期：2026-12-31。审计口径来自用户确认的
[讨论记录](config-refactor-discussion.md)、历史交接记录与本轮逐文件核对。结论：**配置层重构仍未完成，不能把
`cargo test` 全绿、显式 `crate::app` 引用归零或某个迁移批次结束当作完成证明。**

本文是当前整改待办的唯一总表；其他重构文档是设计来源或历史记录，与本文冲突时以本文的现状核对为准。

> **整改进展（2027-01-01 更新）**：P0-1 ~ P0-12 已落地代码、单测与守卫（P0-8 `99f4764`，P0-9 `a45edde`，P0-10 `6034036`，P0-12 已落地 `5129367`、`c57d880`、`5cb5ebe`，**P0-11 已实现代码层** `e9ba62e`、`55c7c3f`、`d877314`、`c14ac2c`：LSP/重命名/片段/补全键层、普通文本键表、四个非文档窗口按键目标及全部控件/渲染层均改为消费帧入口捕获的统一输入事实，吞键同步写回 facts 快照）；P0 剩余仅 **真实 GUI 总验收**（`p0-gui`）；`p0-mechanical` 已补 LSP 实例归属守卫（`6034036`）、语言窗口/面板绘制归属守卫（`5129367`、`c57d880`）、输入事实守卫 `language_input_layers_read_the_shared_input_facts`（`e9ba62e`、`55c7c3f`、`d877314`）与全树原始输入守卫 `raw_input_is_read_only_in_the_shared_facts_and_platform_layers`（`c14ac2c`）。**2027-01-01 隔离浅色默认配置 GUI 抽查通过**：真实窗口内验证了正文打字/撤销与脏标记、内置单词补全弹窗的 ↓/Enter 接受、Ctrl+P 快速打开输入过滤后 Enter 打开、齿轮设置页 Tab 宽度步进与脏标记/→Escape 关闭、Markdown 笔记编辑与撤销、文件菜单 Escape 关闭、脏标签 Ctrl+W 确认卡的 Esc 取消，以及设置页打开期间 Ctrl+W 不关闭背后文档（见文末验收记录）。同日另修复 **P1-6 备份生命周期**（`c6b51e7`：撤销回干净/恢复后再撤销/保存/正常关闭后旧备份即删）与**启动窗口闪烁**（`c6b51e7` 独占释放后用户仍见闪两下；实测为控制台子系统窗口约 1ms 闪烁 + `reg.exe` 子进程控制台窗口，`51bc4f4` 改用 GUI 子系统并在 CLI 入口按需接入 stdio、`reg` 查询带 `CREATE_NO_WINDOW`，新实测见文末），见“整改记录”。**仍未做集中验收的**：真实 LSP 服务/跨配置切换/全部浮层/右键菜单/暗色与其他主题/小窗口/IME/多光标/大文件，仍列在 P1。下面“一、已核实的核心问题”是 2026-12-31 审计当时的现场快照，**现行状态以 P0 表与文末“整改记录”为准**。

## 审计方法、证据强度与局限

- **代码取证（强）**：2026-12-31 逐文件核对参数契约、全局/标签配置存储、保存与切换清理、实例创建与释放、普通会话槽、`ViewHooks`、`LspUi`、`LspHost` 和输入路径。A/C 两组结论均能对应到具体字段、函数和调用链，不依赖文档自述。
- **文档与测试证据（中）**：全量测试在某次提交时全绿只能证明当时覆盖的行为；`crate::app` 文本引用为零、某个迁移批次提交或时间线标记 done 都不是架构验收。UI/LSP 条目的既有验证来自各轮隔离 GUI 与工作记录，部分早于本次审计，本次没有重新安装并逐项重跑全部 GUI 场景。
- **已知限制（弱）**：CUA 的右键/Shift+F10 未能弹出编辑器右键菜单，该入口只能由帧级测试与代码核对支持；本审计没有新增性能基准测试，P2-5 数据来自工作区已有记录；会话/LSP 的归属判断是静态结构核对，未对每个生命周期边界做新故障注入。
- **能力评估**：本审计足以作为后续重构的范围与验收清单；具体改造仍需按 P0 分阶段逐域重读调用点、补机械守卫并用真实 GUI/帧测试验收，不能把这份文档当作实现已经改完的证明。

## 一、已核实的核心问题

### A. 职责与控制反转仍由外壳掌握

1. **`ViewHooks` 仍是配置到外壳的大回调集合。** `src/view/view_hooks.rs` 定义了输入、滚动、选区、覆盖层、快照、补全、光标等十余个钩子；`src/app/view/layout/view_settings_host.rs` 的 `impl ViewHooks for ViewSettings` 把每一项转调回原有外壳逻辑。迁移只是把调用从直接依赖改成了 trait 间接依赖，没有把界面绘制与输入处理交还配置实例。
2. **LSP 功能界面仍归外壳。** 补全、悬停、签名帮助、重命名、问题面板与选择列表由 `LspUi`（`src/view/lsp_ui.rs`、`src/lsp/ui.rs`）实现，配置没有拥有这些可见界面；窗口键盘也由外壳 `App::handle_window_keys` 先交给 LSP 处理器、再由 `KeyTarget` 处理剩余事件（`src/app/control/frame.rs`）。移动补全结构或保留少数适配器都不等于完成这项归属。
3. **“直接引用归零”只说明文本计数归零。** 迁移批次后 `crate::app` 的显式反向引用为零，但 `ViewHooks`、`LspUi`、共享视图工具仍以中性命名封装了原外壳职责；不能据此宣称控制反转完成。
4. **输入与焦点继续混合。** `configure/plain/pointer_gesture.rs`、`text_gate.rs`、`key_route.rs` 已抽出有用的纯分类器与门控，但输入仍主要来自 egui 的控件响应/已翻译事件，LSP 又保留自己的弹窗与重命名按键处理；顶层还没做到“只产生基础事实信号，由配置自行决定手势与按键含义”，且没有覆盖弹窗归属、IME、多光标、浮窗按键的整体帧级/真实 GUI 验收。

### B. 配置私有状态仍未真正归配置实例

1. **普通文本会话仍经过 egui 临时槽。** `src/configure/plain/session.rs` 以 `SharedSession = Arc<Mutex<PlainSession>>` 表示会话，通过 `ctx.data_mut` 的全局槽 `slot / handle / with / install` 存取；`RenderConfigure::render_with_session` 把 `SharedSession` 交回外壳，`TabInstance.session` 保存句柄，`ensure_instance_for`、`open_plain_session`、`close_plain_session` 每帧安装/切换。配置实例没有独占私有会话，外壳与测试仍通过临时槽访问它。这正是验收边界第 3 条明确禁止的形态。
2. **LSP 宿主仍归 `App`。** `src/main.rs` 的 `App.lsp: LspHost` 全局持有配置、客户端、租约、诊断、签名帮助、语义令牌、内嵌提示、工作区撤销、重命名、片段、补全/悬停请求与弹窗状态。文档关闭与空闲服务器释放、按路径计数的 `lease_document`/`return_lease` 已补齐，但租约按路径而非配置实例记，宿主和多数跨文档状态不随实例销毁；配置实例并不拥有自己发起的语言服务任务与结果归属。

### C. 参数契约只有显示层分类，存储与生命周期未完成

1. **类型仍只有浮点数。** `ParameterKind` 只有 `Switch` 与 `Range { step, decimals }`，`ParameterValues` 是 `HashMap<&'static str, f32>`；文本、枚举（如键位模式）、路径等没有强类型值。`Parameter` 只有 key、label、kind、min/max/default；没有结构化的类型、单位、校验器、迁移/版本声明或配置自定义语义。
2. **没有“每个标签 × 每个配置”的参数表。** `App.config_values` 是全局的每配置默认表（启动时由声明默认 + 保存的 typography + 映射覆盖构建）；`TabFile.values` 只保存 `rule.<suffix>.*` 的后缀规则，`readonly` 与 `key_mode` 又各有独立存储。`render.rs::set_parameter` 对 `readonly`、`helix` 硬编码，其余参数若文件规则中已有该键就写规则表，否则写共享的 `config_values[resolved_config]`——修改会泄漏到同配置的所有标签，并不是当前标签的私有参数。程序性设置（如进入设置页 `set_parameter("outline", 1.0)`、大纲面板发 `Command::Parameter`、缩放）也走同一张共享表，无法区分用户主动修改与程序/默认/继承/强制覆盖。
3. **不存在“最新样板”模型。** 普通参数修改只改运行中的全局表，再由调用方 `persist()` 写会话/视图，不会把“用户主动修改”写入该配置类型的持久化样板；也没有“仅影响之后创建的同类实例、不追溯已开实例”的语义。
4. **新实例不是空白参数状态。** 新文件直接回落到全局默认表；没有“每个配置的未设置集合 → 首次启用时取文件历史、样板、声明默认”的选择链，也没有按文件保存历史参数。
5. **切换配置丢失旧配置参数。** `switch_config` 释放实例并把 `state.file.values` 直接覆盖为新配置的后缀规则；之前在该标签上为旧配置调整过的参数没有按配置独立保留，违反“参数按标签独立存活到关闭”。
6. **清理规则与已确认要求相反。** 交接文档旧规则写“不认识的已保存值读取时忽略、保存时不主动删除”；`apply_saved_typography` 与 `rule_values` 只在内存中过滤未声明键，不删除设置文件里的失效条目；配置失效、移除、停用时也没有统一清除文件参数、规则、绑定。讨论记录明确要求“文件里为它保存的参数及失效绑定一并清除”，这里尚未对齐。
7. **缺少通用版本迁移。** 只有旧版 typography/侧栏 outline 等零散兼容代码，没有配置声明的版本号、`migrate` 规则或“无法迁移的旧值丢弃并按默认值回退”的统一流程。
8. **另存为不保实例。** `save_as_to` 成功后无条件 `release_instance(active)` 并替换文档对象；没有“同类型且同配置才保留实例，否则按新打开处理”的分支。
9. **配置初始化失败无回退。** `ensure_instance_for` 调用 `render_with_session` 返回 `None` 时直接返回，没有回退到该类型默认配置、回滚失败选择、保存失败提示或后续错误路径；也没有覆盖这些情况的测试。
10. **参数修改的可见逻辑仍散落。** `active_value` 直接读 `state.file` 与 `config_values`，缩放/视图命令通过 `ParamChange` 回调外壳，面板与菜单各自调用 `set_parameter`，没有统一的“参数由配置声明并拥有、工具只负责持久化/继承/编辑”的约束。

### D. 其余已观察问题

1. **备份恢复生命周期（已修复，`c6b51e7`）**：在隔离 profile 中打开 `hello.txt`，插入字符后 `Ctrl+Z` 回到干净状态并关闭，再次启动仍把旧的崩溃副本恢复为未保存标签。修复：`Backup` 记录本会话写入或采纳的 key，`backup_now` 每帧先 `sweep_backups`，只保留仍被未保存标签占据的 key；`restore_backup` 采纳后登记，`forget_backup` 顺带清扫旧身份留下的孤儿 key。回归测试 `a_tab_undone_back_to_clean_takes_its_backup_with_it`、`a_restored_backup_undone_back_to_the_file_is_dropped`（`src/app/control/state/backup_tests.rs`），原 6 项备份测试保持通过。恢复逻辑拆入 `backup_restore.rs` 以满足 350 行预算。
2. **UI 待办内部有一处不实记录**：`ui-polish-backlog.md` 第 5 条曾写“右键菜单行高在真实 GUI 下复核”，但第 4 条明确记录 CUA 右键与 Shift+F10 均未成功弹出菜单；该表述已随本次文档修订更正为“仅帧级测试/共享常量对齐，真实右键待验收”。
3. **语义着色的适用范围限制**：当前仅在 `language == "rust"` 且命令文件名是 `rust-analyzer` 时启用服务器语义令牌（`lsp/semantic.rs::is_rust_analyzer`）；测试覆盖全部内置主题包，但真实 GUI 只复核了浅色 Rust 测试服务，其他主题与通用服务器的语义着色未做最终验收。

## 二、完整待办总表（不得遗漏）

### P0：先修正架构归属

| ID | 待办 | 当前证据/缺口 | 来源 |
|---|---|---|---|
| P0-1 | 强类型参数契约与配置声明 | **已实现**（`configure/dispatch/value.rs`）：`ParameterValue{Switch,Number,Text,Choice}` + `ParameterKind{Switch,Range,Text,Choice}`，`validate` 强类型校验/范围钳制/NaN 拒绝，`decode_number` 仅在数值入口按 kind 解码，`parse_saved` 解析旧文本；无单位/自定义校验/版本迁移（P0-5 另列） | 讨论记录；代码核对 |
| P0-2 | 每标签每配置参数表与未设置语义 | **已实现**（`render/instance.rs`、`render/parameters.rs`、`TabFile::parameters`）：每标签按配置索引保留独立 `ParameterValues`（切换配置再切回不丢）；优先级固定为后缀规则 > 标签该配置表 > 实例表 > 配置模板 > 声明默认，缺省键逐层回落而不写入“未设置”标记；`set_parameter` 有规则时只改规则，否则更新当前实例表与模板，活兄弟实例不受影响；`drop_parameter_override` 同时清模板、同配置活实例与全标签表项；强制只读（`ForcedReadOnly`）在 `active_value` 中优先且不入参数表；初始化失败回退见 P0-7 | 代码、单测与 GUI 核对 |
| P0-3 | 用户修改与样板持久化分离 | **已实现**：只有用户经菜单/快捷键的参数修改进入规则或模板/实例表并随 `settings.conf` 的 `typography.<name>` / `rule.<suffix>.<field>` 持久化；强制只读、全局 Helix 等程序性状态不写入参数表，保存只写与声明默认不同的模板值并带 `v=2` 版本；同配置另存保留实例见 P0-6；单测 `forced_values_and_global_helix_stay_outside_the_parameter_tables`、`a_tab_rule_is_edited_in_place_without_touching_the_template` 覆盖程序性值与规则编辑边界；机械守卫 `only_ui_handlers_call_the_user_parameter_setter` 扫描生产源码，规定 `.set_parameter(` 只能出现在 `src/app/ui/` 的用户处理器与 setter 定义文件，防止程序性代码复用用户意图写入 | 代码与单测核对 |
| P0-4 | 按已确认规则清理失效配置数据 | **已实现**（`settings/settings_cleanup.rs`）：加载与渲染共用同一组谓词——`typography.<name>` 只留仍存在配置的已声明字段并按默认值压缩（整行失效则删除）；`rule.<suffix>.<field>` 只留该后缀可用配置声明的参数（排除 readonly/helix，空组删除）；`config_for.<suffix>` 只留对该后缀可用的配置并规范化名称；快捷绑定只留现存 action。解析后立即 `sanitize_stale`，渲染时再过滤（覆盖运行时 set 的失效条目）。测试：`stale_typography_rules_mappings_and_bindings_are_removed`、`saved_settings_never_write_stale_configuration_data`、`loading_an_old_file_drops_retired_configuration_data`；旧测试改用仍存在的字段。`Rule.log.wrap` 等历史无效字段按新规则不再保留 | 代码与单测核对 |
| P0-5 | 版本迁移机制 | **已实现参数模式版本迁移**（`configure/rendering/typography.rs::SCHEMA_VERSION = 2`）：保存的参数行写入 `v=<版本>`；加载时识别版本、逐级迁移（v0/v1 丢弃已改为窗口级的 `wrap`，保留仍有效的 `size/font/outline` 等），`v > SCHEMA_VERSION` 的未知新版本整行丢弃并回退声明默认值；旧无版本行与 positional 旧格式继续可读。测试：`a_newer_schema_version_falls_back_to_defaults_instead_of_guessing`、`an_unversioned_line_migrates_to_the_current_schema`；输出断言更新为 `v=2,...`。范围仅参数行；`rule.*`/快捷键尚无独立版本字段（失效项由 P0-4 清理，不静默迁移） | 代码与单测核对 |
| P0-6 | 另存为同类型同配置保留实例 | **已实现**：`save_as_to` 解析前后配置；相同则保留原 renderer/session/参数表（leases 改挂目标路径），不同才释放重建；`save_as_with_the_same_configuration_keeps_the_instance_and_its_parameters` 与 `save_as_under_another_configuration_replaces_the_instance` 单测通过 | 代码与单测核对 |
| P0-7 | 初始化失败回退类型默认并报告 | **已实现**：`ensure_instance_for_with` 可注入工厂；主配置失败时回退 `PLAIN_CONFIG`（默认）并 `notice_error` 报告配置名，默认也失败则不安装实例并报告；`TabInstance.failed_config` 防止逐帧重试重建；fallback 文案已加全部 11 个 locale；两个回退单测通过 | 代码与单测核对 |
| P0-8 | 会话独占，去 egui 临时槽与 `SharedSession` | **已实现**（`99f4764`）：`PlainSession` 作为 `TabInstance.session` 字段直接持有（`app/edit/storage/tab_state.rs`），`SharedSession`、`session::slot/handle/with/install`、`open_plain_session`/`close_plain_session` 已删除；键层/帧渲染/LSP 菜单/滚动/光标发布全部改为显式 `&mut PlainSession`；守卫 `session_handle_holders_do_not_grow` 禁止 `SharedSession` 回流；1954 unit + 9 集成测试通过 | 用户指出；代码与单测核对 |
| P0-9 | 收窄/移除 `ViewHooks` 大回调，把绘制与输入归还配置 | **已实现**（`a45edde`）：`src/view/view_hooks.rs` 删除，改为 `src/view/view_input.rs` 单钩子 `ViewInput::run_input`；选择/光标/LSP 叠加/诊断快照/补全锚点/内联标签/滚动等由 `viewer.rs` 直接调用中立模块 `viewer_selection/viewer_caret/viewer_lsp/viewer_overlay/view_snapshot/helix_label`，不再经 `ViewSettings` 转调外壳 `viewer_*`；`viewer_overlay.rs` 负责快照+锚点；守卫 `the_viewer_asks_the_shell_only_to_run_input` 禁止旧钩子回流 | 用户指出；代码与单测核对 |
| P0-10 | LSP 按配置实例归属 | **已实现**（`6034036`）：`App.lsp: LspHost` 保留按项目/语言共享的服务进程、客户端、路径租约（共享服务引用计数）、诊断/语义令牌/内联提示/工作区撤销/失败记录/设置草稿；新增 `src/lsp/session.rs::LspSession` 由 `TabInstance.lsp` 独占，持有该实例的租约路径与全部交互状态（popup/popup_footprint/popup_list/completion_request/typing/signature/rename/snippet/hover/caret）；`App::{lsp_session,lsp_session_id,with_lsp_session,take_lsp_session,put_lsp_session}` 按活动实例存取；交互请求经 `Client::request_for(method, params, path, owner)` 在 `Pending.owner` 记录会话 id，`events.rs` 响应只写回 owner 对应会话，实例已销毁时丢弃；实例释放/丢弃时 `forget_lsp_interaction` + `LspSession::forget_path`/`forget_interaction` 清空交互状态（旧回复因 owner 不匹配被丢弃）；hover/completion/sync/lsp_tests 等单测更新并全绿 | 用户指出；`main.rs`、`lsp/` 代码与单测核对 |
| P0-11 | 顶层事实信号与统一输入/焦点归属 | **部分实现**（`e9ba62e`、`55c7c3f`）：新增中立层 `src/configure/input_facts.rs::InputFacts`，`App::handle_window_keys` 在帧入口捕获一次（`RefCell<Vec<Event>>` 事件快照、修饰键、指针按下/悬停、文本编辑焦点、键盘焦点），`src/lsp` 的 `ui.rs`/`ui/keys.rs`/`rename_input.rs`/`snippet_keys.rs` 与 `mod.rs` tick 全部改为消费事实，吞键/禁止编辑通过 facts 上的 `swallow_editing/swallow_rename/swallow_snippet/swallow_read_only_typing/drop_cut/drop_pressed_key/consume/consume_chord/retain` 写回 egui 并同步写回 facts 快照，守卫 `language_input_layers_read_the_shared_input_facts` 禁止 `src/lsp` 再直接读 `ctx.input`/`ctx.text_edit_focused(`；`55c7c3f` 把普通文本键表（`keyboard.rs`、`keymap.rs`、`keys_find.rs`、`tab_keys.rs`、`side_chords.rs`、`chord.rs`）也改为只读同一事实；新单测 `input_facts_tests.rs` 13 项覆盖按键/重复键/修饰键/文本与剪切/指针事实/吞键语义/只读吞键/组合键与事实同步。`d877314` 把四个非文档窗口按键入口也接入同一事实：`pending_card.rs::pending_keys(ctx, input)`（Enter/Esc/S/D/C 与 `retain` 吞键）、`quick.rs::quick_take_typing(input)`（读 `input.events()` 收集 Text 并 `retain` 掉）、`settings_shortcut.rs::capture(recorder, draft, input)`（从 facts 取最近按下键并 `retain` Key/Text/Paste）、`settings_controls.rs::save_pressed(input)`，外壳 `keyboard.rs` 四个 KeyTarget 全部传递 facts。**已实现（代码层）**（`c14ac2c`）：`InputFacts` 扩为全量帧事实（事件、修饰键、指针按下/松开/悬停/点击/双击/三击/原点、滚动与微调行、IME、焦点、时间、视口尺寸、纹理上限），`settings_text.rs`/`settings_number.rs`/`quick.rs`/`settings_controls.rs`/`menu.rs`/`sidebar.rs`/`conf_form.rs`/`overlays.rs`/`complete_keys.rs` 以及 markdown/csv/hex/image/svg 渲染器全部改为消费同一 `InputFacts`；事件声明拆入 `input_facts_claims.rs`（`consume_chord`/`retain` 单次求值并同步写回上下文与快照）以守住 350 行预算；`PointerGesture` 保留为普通文本指针分类器，但只读 facts 的指针字段；守卫 `raw_input_is_read_only_in_the_shared_facts_and_platform_layers` 全树扫描 `src/app`/`src/configure`/`src/lsp`，除 `input_facts.rs`/`input_facts_claims.rs` 与两处事件注入缝（`control_keys.rs`、`actions.rs`）外禁止 `.input(|`/`.input_mut(|` 读帧输入，仅豁免 4 行窗口内的 `viewport()`/`raw.hovered_files`/`raw.dropped_files` 平台事实；质量门：fmt、clippy `-D warnings` 零告警、`cargo test` 1972 unit（2 ignored）+ 9 集成通过 | 用户指出；代码与单测核对 |
| P0-12 | 收窄 LSP 界面归属（`LspUi`/`lsp/ui.rs`） | **已实现**（`6034036`、`5129367`、`c57d880`、`5cb5ebe`）：实例状态归 `TabInstance.lsp: LspSession`；浮动悬浮卡/列表窗/签名卡/补全列绘制移入 `crate::view::{lsp_windows,lsp_signature,lsp_completion_columns}`，语言服务面板绘制移入 `crate::view::{lsp_panel,lsp_panel_layout,lsp_panel_text}`（中立视图不含 `App`，面板以 `PanelModel` 事实入参并返回 `PanelAction` 动作回执，`lsp/ui/panel.rs` 只做事实收集与动作执行；守卫 `language_window_drawing_lives_in_the_neutral_view`）。控制器编排（`5cb5ebe`）：`src/lsp/ui.rs` → `src/app/ui/lsp.rs`，`src/lsp/ui/` → `src/app/ui/lsp/`（`completion.rs`/`keys.rs`/`panel.rs`/`resolve.rs`），`src/lsp/mod.rs` 不再声明 `ui` 模块，外壳调用点改走 `crate::app::ui::lsp::{draw,handle_keys,invoke_context,status_chip,poll_pointer}`；2027-01-01 隔离默认配置 GUI 抽查通过（见文末验收记录，不含真实 LSP 服务） | 用户指出；代码、单测与 GUI 抽查核对 |

### P1：输入与 UI/LSP 体验待办

| ID | 待办 | 当前状态/缺口 | 来源 |
|---|---|---|---|
| P1-1 | 统一输入、键位与鼠标手势（UI 清单第 2 条） | 部分完成：手势分类器、文本门控、键路由与窗口键单入口已有；2027-01-01 GUI 抽查覆盖正文输入/撤销、单词补全 ↓/Enter、快速打开输入与 Enter、设置页步进、菜单/确认卡 Esc（见文末）；仍缺 Ctrl+Click/右键/真实 LSP 浮窗按键/拖动松开取消/重复键/IME/多光标完整帧级与真实 GUI 覆盖，LSP 内部弹窗动作仍独立 | [ui-polish-backlog.md](ui-polish-backlog.md) 第 2 条 |
| P1-2 | 右键菜单真实 GUI 复核（第 4 条） | 分组、去快捷键列、格式化标签与帧级测试完成；CUA 右键/Shift+F10 均未弹出菜单，需系统输入或人工验收可用/不可用/选区/只读场景 | 第 4 条 |
| P1-3 | 浮窗紧凑度最终视觉验收（第 5 条） | 主要弹窗实现完成；小窗口、明暗主题与全部浮窗的完整巡检并入最终 GUI 验收；右键菜单不提前记作已复核 | 第 5 条 |
| P1-4 | 语义着色最终验收与适用范围 | 浅色 Rust 测试服务已复核，全部内置主题仅自动测试；暗/其他主题真实 GUI 与通用服务器支持未验收/未实现 | 第 7 条；`lsp/semantic.rs` |
| P1-5 | 最终 UI/LSP 文档同步与整体 GUI 验收 | 2027-01-01 隔离浅色默认配置抽查通过（正文输入/撤销/补全弹窗/快速打开/设置页/菜单与确认卡 Esc，见文末）；跨配置切换、全部弹窗/浮层、右键、其他主题、小窗口与真实 LSP 服务尚需一次集中真实 GUI 验收 | 时间线 `ui-docs-verify` / 第 154 行持续要求 |
| P1-6 | 备份恢复生命周期修正 | **已修复**（`c6b51e7`）：每帧清扫不再属于未保存标签的会话备份；撤销回干净、恢复后再撤销、保存、正常关闭后旧备份均删除，新增 2 项回归测试 | 2026-12-30 隔离 GUI 观察 |
| P1-7 | 大文件后台载入进度的真实 GUI 最终复核 | 历史交接记录将其列为待验证项；视图菜单已有进度读数与加载逻辑，但集中最终 GUI 清单尚无“首次打开进度、取消、失败回退”的完整验收，需先核对现有路径再决定是否补实现 | 历史交接记录 |

### P2：设计未决与后续阶段

| ID | 待办 | 说明 | 来源 |
|---|---|---|---|
| P2-1 | 工具层可选标准检测器、浮窗工具与绘制能力边界 | 讨论记录明确“尚未讨论完”，不得当作已定案或消失 | 讨论记录“尚未讨论完” |
| P2-2 | 参数如何具体声明、保存、迁移 | 本轮已确认它是架构缺口（P0-1），具体 schema/文件格式仍需定案并写 ADR/规格 | 讨论记录；提案 |
| P2-3 | 配置切换入口的呈现方式 | 讨论记录列为待继续项；目前是配置选择器与切换清理，未完成交互定案 | 讨论记录 |
| P2-4 | 提案未验证风险逐项验证 | 借用如何落成 Rust 接口、结果唤醒归属、局部范围与 UTF-8/UTF-16 坐标映射、共享 LSP 故障退订、工具边界不变成万能对象 | 提案“尚未验证的风险” |
| P2-5 | 内存与 CPU 优化（另立阶段，不属本重构验收） | 基准记录见工作区未跟踪的 `bench-editor-comparison.md` / `bench-baseline.md`，不应混入重构提交。待处理：① 空闲常驻内存基线约 445 MiB，需剖析常驻结构，目标由剖析确定；② 2 MB Markdown 占约 673 MiB 且 8 秒后仍上升，先延长观测到 15/30/60 秒并做 CPU/分配剖析；③ 4 MB 单行文本后台累计 CPU 约 4.36 秒且仍增长；④ 2 MB 表格解析/布局约 3.4 秒；⑤ 缺统一口径的交互时延测量（首帧/首次输入/滚动帧耗时）；⑥ 若要求内存恒定或大文件尾部可立即滚动，可能需放弃全量行索引改按字节轴滚动+按行估算（未实施、未定案）。另：LSP 保持默认关闭、关闭时零后台开销的基线不得回退 | 用户范围确认；`ui-polish-backlog` 范围说明；工作区基准记录 |
| P2-6 | Helix 有意缺失项是否进入范围待确认 | LSP 版 `gd/gD/gr/gi`、诊断/代码操作/语言服务选择器、树状缩进动词、`Ctrl-w` 窗口卡、`Ctrl-z` 挂起、Shell 管道等仍属有意不做或未定，不得误记为“已实现” | [helix-parity.md](helix-parity.md) |
| P2-7 | 测试时序偶发脆弱点 | 交接记录曾出现下拉设置/控件时序失败，未稳定复现定位；处理时不得用重跑掩盖真实回归 | 历史交接记录 |
| P2-8 | LSP 齿轮浮窗的已知低优先体验项 | `ui-polish-backlog.md` 第 10 条在标完成时仍保留：自定义命令编辑框在路径很长时仍为单行横向滚动。默认配置浮窗现在会在未授权时显示「等待授权」并提供「为该项目启用」入口（2027-01-01），不再需要离开浮窗 | 第 10 条原文；2027-01-01 复核默认配置浮窗 |
| P2-9 | LSP 类型层次与调用层次 | `docs/lsp.md` 明确不在当前版本范围；依赖各服务器/语言的结构化接口，不能靠普通跳转拼凑。若要支持需单列规格与验收，不得当作已承诺功能 | [lsp.md](lsp.md) |

### 已完成、不得重复列为待做

- 配置层中旧具名正文钩子（`plain_text_body` / `settings_body` / 旧 Markdown 正文入口）、`Host::apply(Action)` 与 `render_as_mut -> Any` 下转、只读并入默认配置参数、`ConfForm` 迁回外壳、可见的 `DocumentTool` 守卫。
- 文档正文与标签状态已由 `DocumentTool` 直接持有（`Vec<TabState>`），`App.tabs` 已移除外壳双持有；撤销编辑权威在文档/工具侧有源码守卫。
- 直接 `crate::app` 文本引用已清零，但只作为局部卫生指标，**不是架构验收指标**。
- UI 清单第 1、3、6、8、9、10、11 条已完成（第 7 条见 P1-4 范围限制，不重复实现已完成部分；第 2、4、5 见上表）。
- LSP 配置已迁入 `settings.conf` 的语言服务分节，旧 `lsp.conf` 首次保存迁移为 `.bak`，该迁移有单测与隔离 GUI 复核。

## 三、建议顺序与反例守卫

1. 先把参数契约做成真正类型化、按标签×配置独立存储的模型，同时补上清理、迁移、样板持久化、另存为与初始化回退；它涉及的存储和生命周期不解决，后续 UI 改造会继续叠在全局表和临时槽上。
2. 再把会话与 LSP 生命周期收回配置实例：去掉 `ctx.data_mut` 会话槽与 `SharedSession` 跨层传递；让 LSP 宿主/请求/任务能被实例释放与取消，路径级租约只作为共享服务计数的一部分。
3. 再收窄 `ViewHooks` 与 `LspUi` 的职责，统一输入/焦点事实管线；然后完成 UI 清单第 2、4、5 条与最终 GUI 验收。
4. 每完成一项都加机械反例守卫与真实 GUI 证据，并同步本文与来源文档；禁止再以测试通过、函数名消失、直接引用计数或时间线状态代替结构验收。

机械反例建议（实现时应能全仓检查）：

- 禁止在 egui `ctx.data*` 中安装/取回普通文本或模式会话，禁止 `SharedSession` 作为跨层句柄。
- 禁止 `set_parameter` 一类路径写入全配置共享表并影响其他标签；用户主动修改必须有可追踪意图，程序性 writes 不得更新用户样板。
- 禁止读取路径只过滤失效配置键而不安排清理；禁止另存为无条件释放实例；禁止初始化失败仅静默返回。
- 禁止在迁移文档中把历史收尾结论当现行结论；每次状态变化必须同步本文、`ui-polish-backlog.md` 与 README 索引。

## 整改记录与剩余 P0 现场（更新至 2027-01-01）

- **P0-8（会话独占）— 已整改（`99f4764`）**：审计时 `configure/plain/session.rs` 的 `SharedSession = Arc<Mutex<PlainSession>>`、egui `ctx.data_mut` 临时槽 `handle/install/with`、每帧 `open_plain_session/close_plain_session`、约八十处 `session::with(ctx` 已全部移除；`PlainSession` 直接由 `TabInstance.session` 持有并显式 `&mut` 传递。守卫 `session_handle_holders_do_not_grow` 留在 `configure/dispatch/dependency_tests.rs`，`SharedSession` 持有者基线只允许收缩。
- **P0-9（ViewHooks 收窄）— 已整改（`a45edde`）**：`view/view_hooks.rs` 的 10 个钩子与 `ViewSettings` 的 `impl ViewHooks` 已删除，只剩 `src/view/view_input.rs::ViewInput::run_input`；绘制/滚动/快照/锚点由 `src/view/viewer.rs` 直接调用 `crate::view` 下的中立模块（`viewer_selection`、`viewer_caret`、`viewer_lsp`、`viewer_overlay`、`view_snapshot`、`helix_label`）。守卫 `the_viewer_asks_the_shell_only_to_run_input`（`configure/dispatch/dependency_tests.rs`）禁止 `ViewHooks`/旧绘制回调回流；`viewer.rs` 仍受 350 行预算约束，新增绘制需进 `viewer_overlay.rs` 等模块。
- **P0-10（LSP 生命周期归属）— 已整改（`6034036`）**：共享服务层（`LspHost`：配置、客户端进程、路径租约引用计数、诊断、语义令牌、内联提示、工作区撤销、失败记录、设置草稿）与实例会话层（`src/lsp/session.rs::LspSession`，由 `TabInstance.lsp` 持有：租约路径、popup/popup_list/popup_footprint、completion 请求与自动完成节流、signature、rename、snippet、hover 卡片/锚点/跟踪）分离；交互请求携带 `Pending.owner`（`Client::request_for`），回复只写回所属会话；`App::with_lsp_session` 是 UI 四个入口（`poll_pointer/invoke_context/handle_keys/draw`）的唯一借出方式，借出期间 `checked_out=true` 占位防止重入；实例释放时 `forget_lsp_interaction`/`LspSession::forget_path`/`forget_interaction` 清空交互状态。守卫 `interactive_lsp_state_lives_in_the_tab_session` 禁止 `LspHost` 重新持有交互字段，并要求 `events.rs` 经 `pending.owner` 路由、`client.rs` 保留 `request_for`。
- **P0-11（统一输入与焦点归属）— 已整改（`e9ba62e`、`55c7c3f`、`d877314`、`c14ac2c`）**：新增中立层 `src/configure/input_facts.rs::InputFacts`（`capture(ctx)` 每帧在 `App::handle_window_keys` 入口捕获一次：`events: RefCell<Vec<Event>>` 快照、`modifiers`、`pointer_pressed`、`pointer_hover`、`text_edit_focused`、`wants_keyboard`；查询 `pressed(key)`/`any_event`/`has_cut`/`has_typed`/`modifiers`/`events`/`pointer_pressed`/`pointer_hover`/`text_edit_focused`/`wants_keyboard`，写回 `swallow_editing`/`swallow_rename`/`swallow_snippet`/`swallow_read_only_typing`/`drop_cut`/`drop_pressed_key`/`consume(key)`/`consume_chord(modifiers, key)`/`retain(keep)` 同时改上下文与自身快照，后续层读 facts 不会看到已被吞掉的键）。LSP 与补全键层全部改为消费者：`src/app/ui/keyboard/keyboard.rs::handle_window_keys` 捕获后先交 `lsp::ui::handle_keys(self, ctx, &input)`；`src/lsp/ui.rs`（`handle_keys/handle_keys_in/popup_keys`、Escape 判键、helix 补全弦 `drop_cut`）、`ui/keys.rs`（`shortcuts_allowed`/`popup_action`/`swallow_editing`，删除 `swallow_keys`）、`rename_input.rs`（`swallow_rename`/指针/输入/取消）、`snippet_keys.rs`（`swallow_snippet`/指针/事件迭代）、`mod.rs::tick`（`pointer_hover`）全部只读 facts；原直接读 `ctx.input`/`ctx.text_edit_focused` 的路径已归零（守卫 `language_input_layers_read_the_shared_input_facts` 禁止回流，并要求 `popup_action` 接收 `&InputFacts<'_>`）。`55c7c3f`：普通文本键表全部接入——`keyboard.rs::handle_keys(ctx, input)`/`document_keys(ctx, input)` 只读 facts；`keymap.rs::{apply_custom_keys, suppress_overridden_defaults}`、`keys_find.rs::{find_keys, folder_keys}`、`tab_keys.rs::tab_key`、`conf/chord.rs::Chord::pressed(input)`、`markdown/inline/side_chords.rs::chord_commands(ctx, input, …)`、`dispatch/traits.rs::Render::take_chords(ctx, input, …)` 都接收 `&InputFacts` 并用 `consume_chord`/`drop_pressed_key`/`retain` 写回；守卫扩到 `keyboard.rs`、`keymap.rs`、`keys_find.rs`、`tab_keys.rs`、`side_chords.rs`、`chord.rs`，断言无 `.input(|`/`.input_mut(|`/`ctx.text_edit_focused(` 直读，并检查快照同步 API 与 `handle_keys(ctx, &input)` 调用链。新单测 `src/configure/input_facts_tests.rs`（13 项）覆盖按下键与未按键、重复键、修饰键和弦、文本/剪切事实、三种吞键语义、`consume`/`drop_cut` 扣键、指针按下、只读吞键、格式化组合键与事实同步。`d877314` 把四个非文档 `KeyTarget` 入口接入同一事实：`pending_card.rs::pending_keys(ctx, input)`（Enter/Esc/S/D/C 与 `retain` 吞键）、`quick.rs::quick_take_typing(input)`（读 `input.events()` 收集 Text 并 `retain` 掉）、`settings_shortcut.rs::capture(recorder, draft, input)`（从 facts 取最近按下键并 `retain` Key/Text/Paste）、`settings_controls.rs::save_pressed(input)`；`keyboard.rs` 的四个 KeyTarget 均传递 facts，`settings_text.rs`/`settings_number.rs` 的保存检查改为用 `InputFacts::capture(ui.ctx())` 调用 `save_pressed`；守卫 `language_input_layers_read_the_shared_input_facts` 的禁止直读列表加入 `editing/pending_card.rs` 与 `settings_controls/settings_shortcut.rs`，并检查 `keyboard.rs` 四个目标调用字符串、`quick_take_typing` 函数体只读 facts、`save_pressed(input)` 签名与实现。质量门：`cargo fmt`、`cargo clippy --all-targets -- -D warnings` 零告警、`cargo test` 1970 unit 通过（2 ignored）+ 9 集成通过。**`c14ac2c` 收尾**：`input_facts.rs` 增加全量帧事实字段（`pointer_primary_released`/`pointer_double_click`/`pointer_triple_click`/`pointer_press_origin`/滚动与微调行/IME 事件/`stable_dt`/`focused`/`viewport_size`/`max_texture_side`）与对应查询方法，事件声明拆入 `input_facts_claims.rs`（`pressed`/`any_event`/`has_cut`/`has_typed`/`swallow_editing`/`swallow_rename`/`swallow_snippet`/`swallow_read_only_typing`/`drop_cut`/`drop_pressed_key`/`consume`/`consume_chord`/`retain`/`copy_text`，其中 `retain` 改为 `FnMut` 单次求值并把被拒事件从上下文移除）；`settings_text.rs`/`settings_number.rs` 的 Enter/Esc 提交与保存检查、`quick.rs` 浮层方向键与外部点击、`settings_controls.rs` 下拉列表方向键与点击、`menu.rs`/`sidebar.rs`/`conf_form.rs`/`overlays.rs`/`complete_keys.rs`，以及 `configure/{csv/draw,builtin/hex,builtin/image,builtin/svg,markdown/**,rendering/*,plain/*}` 全部改用 `InputFacts`；`PointerGesture` 保留为普通文本指针分类器但只消费 facts 的指针字段。守卫 `raw_input_is_read_only_in_the_shared_facts_and_platform_layers` 全树扫描三类生产源码、跳过测试与豁免文件（facts 两层、`control_keys.rs`、`actions.rs`），只允许 4 行窗口内的平台事实读取；新单测覆盖 `consume_chord`/`retain` 同步、只读吞键、组合键与事实快照。质量门：`cargo fmt`、`cargo clippy --all-targets -- -D warnings` 零告警、`cargo test` 1972 unit 通过（2 ignored）+ 9 集成通过。（注：`5cb5ebe` 起 LSP 控制器移至 `src/app/ui/lsp.rs` 与 `src/app/ui/lsp/`，上文 `lsp::ui::handle_keys`/`src/lsp/ui.rs`/`ui/keys.rs` 即现行 `crate::app::ui::lsp` 对应文件，守卫已同步新路径。）
- **P0-12（LSP 界面归属）— 已整改（`6034036`、`5129367`、`c57d880`、`5cb5ebe`）**：实例级 LSP 视图**状态**已归 `TabInstance.lsp: LspSession`（P0-10）；浮动语言窗口的纯绘制已移入中立视图：`src/view/lsp_windows.rs`（hover/列表/签名窗口放置与绘制、`PopupFootprint`/`PopupDraw`，连同 `lsp_windows_tests.rs`）、`src/view/lsp_signature.rs`（签名卡）、`src/view/lsp_completion_columns.rs`（补全列文本）；`src/lsp/ui.rs` 不再声明 `mod windows/signature/completion_columns`，改为从 `crate::view` 引用。语言服务面板也已改为中立视图：`src/view/lsp_panel.rs`（`PanelModel`/`PanelTarget`/`PanelStatusLine` 事实入参、`PanelOutcome{open, actions}` 与 `PanelAction` 回执，只调用 `crate::i18n`/`crate::theme`/`egui` 与 `crate::lsp::{Diagnostic, Status}` 数据类型）、`src/view/lsp_panel_layout.rs`（窗口与诊断列表高度上限）、`src/view/lsp_panel_text.rs`（状态/严重度文案键、元信息行拆分、失败日志过滤与折叠详情）、`src/view/lsp_panel_tests.rs`（7 个原有单测迁入）；`src/lsp/ui/panel.rs` 只做事实收集（`active_snapshot`、活动路径诊断、客户端状态、失败启动记录）与动作执行（`SetEnabled/SetInlayHints/SetSemanticColors/SetOnTypeFormatting/Approve/Start/Stop/Retry/QuickFix/GoToCurrent/GoToRelated`，动作在模型借用结束后才应用）；原 `src/lsp/ui/panel_layout.rs`、`panel_text.rs`、`panel_tests.rs` 已删除；`crate::lsp` 新增 `pub(crate) use client::Status` 供中立视图取类型。守卫 `language_window_drawing_lives_in_the_neutral_view` 禁止绘制模块回流 `src/lsp/ui`，要求窗口与面板视图不含 `crate::App`，并禁止 `lsp/ui/panel.rs` 再出现 `egui::Window::new`。`5cb5ebe` 收尾：控制器编排整体移出语言层——`src/lsp/ui.rs` → `src/app/ui/lsp.rs`，`src/lsp/ui/` → `src/app/ui/lsp/{completion,keys,panel,resolve}.rs`，`src/lsp/mod.rs` 删除 `pub(crate) mod ui`；外壳调用点（`chrome/frame.rs`、`keyboard/keyboard.rs`、`menus/actions.rs`、`lsp/mod.rs::tick`、`lsp/paint.rs`）改走 `crate::app::ui::lsp`；`src/lsp/session.rs` 改为引用 `crate::view::lsp_windows::PopupFootprint`；跨层需要的 `lsp` 模块（`config`/`documents`/`edit`/`rename`/`snippet`/`snippet_keys`）改为 `pub(crate)`，`edit::byte_edits` 同步 `pub(crate)`。守卫 `language_window_drawing_lives_in_the_neutral_view` 要求 `src/lsp/ui.rs` 与 `src/lsp/ui` 不存在、绘制不得回流外壳控制器；输入事实守卫与键盘单测改断言 `crate::app::ui::lsp::handle_keys(self, ctx, &input)`，其长测试拆到 `src/configure/dispatch/input_facts_guard_tests.rs` 以满足 350 行预算。质量门：`cargo fmt`、`cargo clippy --all-targets -- -D warnings` 零告警、`cargo test` 1970 unit（2 ignored）+ 9 集成通过。P0-12 代码层闭合；2027-01-01 隔离默认配置 GUI 抽查通过（见下）。

- **P1-6（备份生命周期）— 已修复（`c6b51e7`）**：见“其余已观察问题”第 1 条的修复说明与回归测试。
- **启动窗口闪烁（用户反馈，先 c6b51e7 后发现未根除）— 已根除（`51bc4f4`）**：`c6b51e7` 的独占控制台释放只把常驻控制台缩成一次极短闪烁；窗口监视实测（2027-01-01，重建 debug exe）发现两次闪烁：① 本进程 `ConsoleWindowClass` 标题 `target\debug\silens.exe` 出现于 1645ms 隐藏、1785ms 可见、1785ms 消失（控制台子系统在 `main` 前建窗，`FreeConsole` 来不及）；② `ConsoleWindowClass` 标题 `C:\WINDOWS\system32\reg.exe` 2076ms 隐藏、可见到 2170ms 消失（启动期 `theme::system_prefers_light()` 的 `reg query` 新开控制台）。根因修复：`src/main.rs` 顶层加 `#![cfg_attr(all(not(test), windows), windows_subsystem = "windows")]`，构建产物不再创建控制台；`src/runtime/console.rs` 改为 `attach_stdio()`（标准流已有有效句柄则保留；缺失时 `AttachConsole(ATTACH_PARENT_PROCESS)` 成功则装 `CONIN$`/`CONOUT$`，失败则装 `NUL`），`main` 最早处调用；`src/theme/theme_system.rs` 的 `reg query` 加 `creation_flags(0x0800_0000)`（CREATE_NO_WINDOW）；`console_tests.rs` 改为三项守卫（GUI 子系统属性、`attach_stdio` 先于任何入口、`reg` 查询带 CREATE_NO_WINDOW）。代价：GUI 子系统下从终端直接运行 `--cmd`/探针时终端不等进程、输出可能晚于提示符出现，重定向/管道/`Start-Process -Wait` 均正常（`--cmd help` 重定向实测输出 usage、exit 0）。新实测见文末“启动窗口闪烁复核”。

## 真实 GUI 验收记录（2027-01-01，隔离 profile）

环境：`target/debug/silens.exe`（提交 `c14ac2c` 后构建），`APPDATA`/`LOCALAPPDATA`/`USERPROFILE` 指向 `%TEMP%\silens-gui-p0gui` 隔离目录，浅色主题、默认 1150×1390 窗口，CUA 窗口定向输入（`pressKey`；`typeText` 未产生字符，已改用逐键 `pressKey`）。夹具：`hello.txt`（`hello world`）、`notes.md`（标题+段落+列表）、`prefs.conf`（空）。

1. 启动打开 `hello.txt`：标签 `hello.txt`，底栏 `1:1 · 1 行`、`11 B · 11 字`、`UTF-8`、`LF`。
2. 点击正文、按 `z`：文档变 `hello worldz`、`12 B`、底栏 `未保存 · 12 B · 12 字`、标签出现脏点；`Ctrl+Z` 回到 `hello world`、`11 B`、`未保存` 消失。
3. 输入 ` wo`：弹出内置补全“单词补全 · 自动”/`world 词`；`↓` + `Enter` 接受为 `hello world world`（17 B，未保存），候选窗由输入事实弹窗键层消费。
4. `Ctrl+P` 快速打开：面板出现并获得焦点（Edit `输入文件名…`），列出 `hello.txt/notes.md/prefs.conf`；逐键输入 `pre` 过滤为 `prefs.conf`；`Enter` 打开；`Escape` 关闭后回到原标签。空 `prefs.conf` 打开为空白配置表单页（标签 `prefs.conf`，底栏 `标签 2 · 0 B · 0 字`）。
5. 点击右上齿轮打开设置页（标签 `settings.conf`，`1396 B`）：底栏 `标签 3 · 1396 B · 874 字`；在“Tab 宽度”步进按 `+` 由 `4` 变 `5`，状态变为 `未保存`、标签脏点出现；按 `−` 回到 `4` 后脏点消失（文档模型归一为干净）。设置页打开期间按 `Ctrl+W` 不关闭页面、也不关闭背后文档（符合 `the_settings_page_owns_the_keyboard`）；`Escape` 关闭设置页回到上一个标签。
6. `Ctrl+P` → `no` → `Enter` 打开 `notes.md`：渲染标题 `Notes`、段落、列表，侧栏大纲 `Notes`；在正文行首按 `a` 后回到可编辑源码 `a# Notes`（48 B，未保存），`Ctrl+Z` 恢复渲染状态 `Notes`（47 B，干净）。
7. 打开“文件”菜单后按 `Escape`：菜单关闭、文档未被修改。
8. 脏 `hello.txt` 上 `Ctrl+W`：弹出确认卡“有未保存的修改 / 关闭这个标签会丢掉它的修改。/ hello.txt / 保存 (S) / 不保存 (D) / 取消 (Esc)”；按 `Escape` 取消，标签保留且仍为 `未保存 · 17 B`。
9. 清理：仅结束本会话启动的 `silens.exe`（PID 14920），确认夹具 `hello.txt` 磁盘内容仍为 `hello world`（11 B，未保存任何修改），删除隔离目录；仓库既有未跟踪基准文件未改动。

**结论与限制**：默认配置、浅色、无 LSP 服务器路径下的核心输入/弹窗/设置页/菜单/确认卡/快速打开均已由真实窗口验证；未在本轮验证真实 LSP 服务与补全/悬停/签名/面板、右键菜单、跨配置切换、其他主题、小窗口、IME/多光标/拖动取消、大文件载入，这些仍归 P1-1~P1-7 跟踪。本轮未修改产品代码，仅更新本文档；`p0-gui` 按“p0 整改的真实 GUI 抽查”口径记录，不等于 P1-5 的整体验收完成。

### Release exe 非交互冒烟（2027-01-01，隔离 profile）

环境：`target/release/silens.exe`（`c6b51e7` 后 `cargo build --release` 成功），`APPDATA`/`LOCALAPPDATA`/`USERPROFILE` 指向 `%TEMP%\silens-gui-rel`，`Start-Process`（新建控制台）打开 `hello.txt`（`hello world`）。

1. 进程正常启动，顶层可见窗口只有 `class=[Window Class] title=[Silens]` 与 `class=[Winit Thread Event Target]`（空标题）；`EnumWindows` 全窗口扫描（标题含 `silens` 或属于该 PID）没有 `ConsoleWindowClass`。
2. 对照：旧版 `dist/silens-0.2.1-windows-x64/silens.exe` 用同样方式启动时，同一扫描额外列出 `class=[ConsoleWindowClass] title=[D:\CS\Rust\silens\dist\silens-0.2.1-windows-x64\silens.exe]`，说明扫描方法能检出黑色控制台窗口；旧版进程已关闭、其隔离目录已删除。
3. 隔离 profile 生成 `silens/settings.conf`、`view.conf`、`places.txt`、`control.txt`（正常退出后 `control.txt` 移除），全程未编辑，未生成 `backup/` 目录。
4. 向主窗口 `PostMessage(WM_CLOSE)` 正常退出，随后删除隔离目录与夹具。

**限制**：本轮 CUA `getApp` 授权请求超时（`APP_ACCESS_TIMED_OUT`），未在 release exe 中做交互式输入/撤销/重启恢复的 GUI 复验；备份生命周期由 `backup_tests.rs` 中 2 项回归测试与全量单测覆盖（`cargo test` 1984 passed / 2 ignored）。

### 启动窗口闪烁复核（2027-01-01，debug 构建，隔离 profile）

环境：`51bc4f4` 后 `cargo build` 的 `target/debug/silens.exe`；自写 std 监视器每 ~1ms `EnumWindows`，以 `CREATE_NEW_CONSOLE` 启动（模拟双击/快捷方式），`APPDATA`/`LOCALAPPDATA`/`USERPROFILE` 指向 `%TEMP%\silens-watch-<pid>` 隔离目录并打开 `hello.txt`，跟踪 9 秒全部新窗口的类名/标题/PID/可见性/矩形变化。

结果：全程**没有任何 `ConsoleWindowClass`**（本进程与 `reg.exe` 均无）；`Winit Thread Event Target` 13×13 工具窗与 `IME`/`wgpu Device Class`/`MSCTFIME UI` 均隐藏或工具窗；主窗 `Window Class`/`Silens` 1523ms 以隐藏态创建（575×695），4768ms 才可见，期间无可见的中间尺寸。对照修复前同法实测：控制台窗口约 1ms 可见闪烁（1645→1785ms 消失）与 `reg.exe` 控制台窗口（2076→2170ms）。

CLI 回归：`Start-Process target/debug/silens.exe --cmd help -RedirectStandardOutput` 实测 exit 0、文件内容为完整 usage。质量门：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 零告警，`cargo test` 1985 passed / 2 ignored（含新 `console_tests` 3 项）。

### 语言服务会话恢复与界面修复（2027-01-01，`dd652c4`）

用户反馈（四项）：自定义命令选项点击即闪回；底部进度常停在 `Roots Scanned 93%`；Windows 窗口图标仍是默认应用程序图标；语言服务功能大量失效且视图菜单的“语言服务”行应移除。

1. **LSP 交互全部失效的根因**：真实 exe 探针显示 `--cmd lsp` 已报告 `Ready`、hover 请求也有返回，但窗口不弹。追踪发现 `App::take_lsp_session` 借出时把槽替换为 `checked_out=true` 的占位，而归还的 `put_lsp_session` 经 `DocumentTool::lsp_session_mut` 查找槽位，该函数会过滤 `checked_out`，找不到便把会话丢弃；一次借出后该标签的 `LspSession` 永久消失，补全、悬停、跳转、重命名全部无状态可用。修复：新增 `DocumentTool::lsp_session_slot_mut(id)`（不过滤占位），`put_lsp_session` 改用它；回归测试 `a_checked_out_language_session_returns_to_its_tab`（`src/app/view/render/instance/tests/session_state_tests.rs`）。修复后隔离 debug exe 探针验证 hover 弹窗与 F12 跳转恢复可用。
2. **自定义命令闪回**：该行是否显示输入框取决于 `config.servers` 是否已有该语言，旧代码点击“自定义命令”只改局部变量。`src/lsp/config.rs::choose_custom_command` 在点击时立即把 `command(language)`（或检测到的命令）写入 `servers` 并返回作为 `command_draft`，弹窗调用后立即 `save()`；单测 `choosing_a_custom_command_is_recorded_at_once`（`src/lsp/lsp_host_tests.rs`）。
3. **视图菜单去重**：`menu_view.rs` 删除“语言服务”行；配置弹窗（开关、批准、齿轮设置）与状态栏语言服务标记（打开诊断面板）保留；`gui_menu_tests.rs` 断言视图菜单不含“语言服务”。
4. **Windows 任务栏图标**：GPU 路径（eframe）通过 `renderer::app_icon()` 设图标；`--software` 的 winit 路径未设置窗口图标。`app_icon` 改为 `pub(crate)`，软件外壳创建窗口时 `with_window_icon`；创建窗口属性代码抽到 `src/runtime/software_window.rs` 以守 350 行预算。
5. **进度 93% 复核**：隔离 profile 打开 `D:\CS\Rust\iostream\src\out_stream.rs` 轮询 `--cmd lsp` 实测：3.1s enabled → 4.8s Fetching → 8.2s `Roots Scanned 93%` → 9.9s `Building compile-time-deps` → 11.7s Ready。该进度条是 rust-analyzer 自身 `$/progress` 中间态，本机约 3.5 秒后自行推进，未复现永久停滞；应用侧 `events_progress.rs` 在 `end` 时清除并在无剩余进度时置 Ready。若再出现，需在卡住时抓 `--cmd lsp` 输出确认停在哪一步（多半受项目依赖缓存与 `cargo metadata` 影响）。
6. 质量门：`cargo fmt --check` 通过；`cargo clippy --all-targets -- -D warnings` 零告警；`cargo test` 1987 passed / 0 failed / 2 ignored（另 9 集成）。

### 语言服务修复的 release 真实验证（2027-01-01，隔离 profile）

用 `scripts/release.ps1 -EnforceBudget` 重新构建（`target/release/silens.exe` 19.38 MB，预算 30 MB）并复制到 `dist/silens-0.2.1-windows-x64/silens.exe`。以独立的 `APPDATA`/`LOCALAPPDATA`/`USERPROFILE` 目录（复制含已批准 rust-analyzer 的 `settings.conf`）运行 `silens.exe --software D:\CS\Rust\iostream\src\out_stream.rs`：

- `--cmd lsp` 输出 `enabled true`、`server Ready rust rust-analyzer D:\CS\Rust\iostream` 及 inlay 列表；子进程 `rustup.exe` 在运行，验证发布 exe 的 LSP 会话可正常启动并驻留。
- Win32 `EnumWindows` 按 PID 探测主窗口：`class=[Window Class] title=[Silens] visible=True smallIcon=0x232C12EB bigIcon=0x0`。winit 0.30 的 `set_window_icon` 只设置 `ICON_SMALL`，因此小图标句柄非零即软件外壳已应用自定义图标，与 eframe 路径一致。
- 本机 CUA `getApp` 授权请求超时（`APP_ACCESS_TIMED_OUT`），未对 release 窗口做交互式点击/输入截图复核；会话恢复与界面行为由探针、单元测试与 `dd652c4` 记录保证。

#### 交互式补测（授权后，2027-01-01）

用户在旁时重新以隔离 profile 启动同一 release 构建并完成真实窗口交互：

1. **悬停（Hover）**：真实鼠标移到 `Option` 上，`--cmd lsp` 出现 `popup Hover`，内容为 `core::option::Option<T>` 文档摘要。
2. **定义跳转（F12）**：控制通道在 `out_stream.rs` 内按 F12，跳转到 `core/src/option.rs:598` 并新开标签；`--cmd tab 0` 可返回原标签。
3. **补全（Completion）**：真实点击把光标放到 `self` 后由控制通道输入 `.`，`--cmd lsp` 出现 `popup Completion 14` 及 `Box::new(expr)`、`function(expr)` 等候选；`Esc` 关闭弹窗。随后 `--cmd undo` 恢复原文，测试期间从未 `save`，磁盘文件 `out_stream.rs` 长度与修改时间（2026/12/29 01:22:03）不变。
4. 退出：`--cmd quit` 打印 bye，无残留 `silens.exe`/`rust-analyzer` 进程；隔离目录已删除。
5. 说明：后台 PostMessage 指针事件不被 winit 接受，悬停与点击改用真实系统指针（经用户授权）；视图菜单“语言服务”行移除仍由 `gui_menu_tests` 断言覆盖。
