# 配置层重构交接

> **当前结论（2026-12-31，最新）：重构仍未完成。** 下文阶段 A/B/C 的“验收已达成”只是历史实现与局部回归记录，不是整体完成证明；真实收尾缺口见文末「只读复核整改」与[正文所有权收口方案](doc-storage-plan.md)。正文双持有已收口（`66f5545`：`DocumentTool` 直接持有文档与标签状态；`61e0893` 增加源码守卫，生产路径只有它修改文档向量）；配置反向依赖直接引用已降到 1 个文件（仅 `plain/mod.rs` 集中 re-export；表单 UI 已归 app；经 `super::` 的隐式依赖仍在）。架构迁移已启动：文档模型、job 与纯 view 几何/测量工具已迁入中立模块（`744c061`、本轮）；LSP 文档关闭、空闲服务器释放与按配置实例计数的文档租约已补齐（`1dd4d69`、`d17f7cb`、`467e2c4`），但 `LspHost` 仍是全局宿主、egui 临时槽仍在；参数契约已补显式 `ParameterKind` 但存储与清理语义未完成。在剩余缺口真正整改并以机械证据验收前，不得把本重构标记为完成。

> 给下一位接手者。先读本页，再读[逐点讨论](config-refactor-discussion.md)和[建议方案](config-refactor-proposal.md)。下方「已核实的起点」是接续前的历史基线（`d68df35`）；接续后的实际进展与待办以「2026-12-30 进展记录」及当前仓库为准。

## 当前状态

- 基线提交：`d68df35 docs: record config refactor plan`。
- 该提交只增加三份文档。`main` 上另有重构前的功能提交及三份无关的未跟踪 `docs/bench-editor-comparison*` 文件，不要误提交或删除。
- Goal 与时间线只是过程记录，不是完成证明；阶段 A/B/C、质量门与 GUI 冒烟只证明局部实现与回归，整体完成状态以文末「只读复核整改」为准（正文双持有已完成；反向依赖边界、LSP 宿主/临时槽、参数存储与清理仍未完成）。重构阶段、提交策略可自行调整，但最终验收目标不能降格。
- 原会话在设置目标后没有完成任何重构代码，不应把时间线中的活动状态当作已有实现。

## 不可遗忘的用户要求

1. 最终必须是真正重构完成，不是加一层新名字包住旧代码。阶段中允许临时适配，最后必须删除兼容层、旧旁路、重复权威和只读独立配置。
2. **只读并入默认配置**：只读是默认配置参数；大文件强制只读是顶层临时保护，不是第三种独立配置。旧的 `ReadOnlyConfigure`、`READ_ONLY_CONFIG` 及选择旁路最终移除。
3. 配置实例状态只属于当前打开文件的这次配置会话；切走立即取消它启动的任务并释放私有状态。文件本身的历史、保存内容、用户设置不跟着销毁。
4. 文本改写统一走文档工具；禁止配置互调、借 `Host` 偷改别的模块或把旧 `&mut` 转发口换个名字。
5. 有取舍先解释，不重复询问已确认事项；步骤和工程细节由实现者承担，不能因此空转。

完整规则以讨论记录和方案里已确认条目为准。若旧摘要与用户后续纠正冲突，采用较新的明确决定并更新文档。

## 已核实的起点（不是猜测）

- `src/app/mod.rs` 的 `App`（定义在 `src/main.rs`）直接持有 `tabs: Vec<Document>`、`state: Vec<TabState>`、`render: Option<Box<dyn Render>>`，还持有全局参数、载入任务等。
- `src/types/document.rs` 的 `Document` 目前同时承担文件信息及数据；文本编辑器模型 `app::doc::Doc` 放在 `TabEdit.editor`。撤销历史、LSP 同步和视图状态并未独立归属文档工具。
- `src/app/view/layout/host.rs` 的 `impl Host for App::tab()` 直接返回 `TabRef { index, doc, state }`，即同时借出 `&mut Document` 和 `&mut TabState`。`Frame` 与 `Host` 还带有 `plain_text_body`、`format_link` 等具名配置入口。迁文档工具时必须改掉这条真实所有权，不是新增一个会 Deref 到旧字段的空壳。
- `src/configure/mod.rs` 的 `CONFIGURES` 仍登记 `ReadOnlyConfigure` 与 `DefaultConfigure`，并有 `READ_ONLY_CONFIG`、`PLAIN_CONFIG` 下标。保留独立只读与最终目标直接冲突。
- 语言服务当前是横跨编辑、界面和配制的子系统，存在双向引用；迁移时先保住真实 GUI 行为，再拆共享受管服务和配置解释层。

这些是核实到的入口，不代表全部影响面。下一位应继续读具体调用链，不凭本页盲改。

## 推荐第一步（实现者自行调整）

先做默认文本与文档工具的竖切片，但把“真实写入所有权”纳入切片：

1. 选定一条真实修改路径，通读“输入事件 → 编辑事务 → 脏标记/版本 → 撤销 → 保存 → LSP didChange”。一次替换多处编辑也必须是一个原子提交和一个撤销单位。
2. 让文档工具拥有权威文本、版本和撤销/重做记录；配置只拿自己那份解释状态。文件关闭时清历史，切换配置保留文件历史，已保存磁盘文件不变。
3. 不要改到一半留下两份冲突正文。若用临时适配，明确记下所有临时入口和删除条件；最终以旧 `&mut` 通路无法到达、旧只读不再注册为验收，不以“测试还绿”代替。
4. 每阶段提交前运行 `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、完整测试；GUI 行为用 CUA 观察关键状态。自动化测试须覆盖归属和释放，不能只有快照截图。

## 已确认的编辑语义（实现时别另发明）

- 同版本文本上的范围可直接校验；旧版本范围必须先随版本历史映射，再验证目标范围与必要上下文；仍成立才接受，否则拒绝。不能把助手曾经提过的“只要行号碰巧相同就接受”当规则。
- 快速连续编辑、撤销重做、多处修改、UTF-8 字节偏移与 LSP UTF-16 坐标都是必测边界。别在未验证前就宣传完整事务模型已实现。
- 查看参数、切换配置、隐藏/显示界面不进入撤销；用户主动修改参数不是文本编辑。历史与参数不是一回事。

## 已确认的生命周期与参数规则摘要

- 一个配置标识一份声明，每类可有多个文件绑定到它的独立实例；同类新文件不共享旧私有状态。旧配置与新配置只是切换前后两个实例。
- 用户设置、绑定、每文件参数和最新样板由顶层统一存于指定应用位置；配置声明并解释参数，负责版本迁移。
- 样板为首次设置提供起点，只有用户主动改参数才更新，不由程序继承、策略、大文件处理反向污染。
- 文件不再适用、配置被移除或停用等按讨论稿对应规则清理；不要重新设计“按路径另存参数”或“自动恢复旧值”的机制。
- 切换配置立即停旧实例；切回重新创建，结果可复用缓存但不能让旧私有状态复活。

## 下一位的操作建议

- 开干净会话，先 `git status --short`、`git log -5 --oneline`、读三份文档；再用 `get_goal` / `timeline_read` 判断是否接管旧 goal，别重复建一套计划。
- 上下文预算有限就分真正可提交的小步并正确使用压缩；不要连续多个回合只回答“仍在进行中”。压缩后必须重新核实现状，不能凭摘要编造已做改动。
- 交班前如实记录：改了哪些文件、哪些命令通过、哪些 GUI 行为实际看过但未覆盖、哪些仍是临时兼容以及下一条删除点。不要把没跑过的验证写成交付。

## 2026-12-30 进展记录（未完成最终验收）

本节是接续后的实际状态，不改变上面的验收目标。基线 `d68df35` 之后已落地并提交到本地 `main`（未推送）：

- 正文权威与编辑工具：`Doc` 持有版本、文本与撤销权威，`TextEdit`/`Doc::commit` 成为统一写入入口，旧的直写方法与配置侧调用方已移除；相关提交 `6b59191`、`4418cf0`、`108001c`、`01e2796` 等。
- 配置实例与私有状态：渲染实例按文件会话持有，切换/关闭即取消任务并释放；`PlainSession` 及设置页草稿、滚动、跟随、对话框等临时状态迁入会话/页面（`118f9d8`、`f225e07`、`9157550`、`4906f76`、`81b89b9`、`3d781fa`、`4a2dc2a`、`e4d921b`、`455cca6`、`58c4d7d` 等）。
- 只读并入默认配置（`304f1b1`）：`ReadOnlyConfigure`、`READ_ONLY_CONFIG`、`Configure::read_only()` 与旧会话“只读”选择已删除；只读是默认配置的参数 `readonly`，大文件与归档成员是标签顶层强制保护（`ForcedReadOnly::{Large, Member}`），载入完成前参数菜单显示“大文件强制只读 · 进度”。每文件 `readonly` 与会话行持久化，`readonly` 不进入全局 typography 样板。
- `Host::tab()` 及 `TabRef` 已删除（`0e2cd15`）：配置不再经端口借出 `&mut Document` / `&mut TabState`，Markdown 浮层只通过 `Host::render_as_mut()` 访问自己实例的 `Any`。
- Multi 光标与 `Range` 归文档工具（`8a53a8d`）：`src/app/edit/document/{range,multi,doc_multi}.rs` 成为权威，`Configure` 侧的 `keys::multi` 删除；多光标经 `Document::multi()` 读取。
- 语言服务不再访问配置私有会话（`6c95edc`）：`workspace_history`、`ui`、`plain/body`、`plain/keys/core/helix_run` 等改为经指针/参数接收按标签框与历史声明；`src/lsp` 下已无 `crate::configure` 引用。
- LSP 绘制输入收为 `lsp::paint` 转接（`5ba38c8`）：新增 `src/lsp/paint.rs`，提供 `App::lsp_paint_marks(path) -> (Vec<Diagnostic>, Vec<LspInlayHint>, Option<SemanticOverlay>)`、`App::lsp_claims_history(undo)`、`App::lsp_status_chip(ui)` 三个外壳转接；`configure/plain/{body,strip}.rs` 只消费调用方传入的只读数据，不再引用 `crate::lsp`；`src/configure` 下已无 `crate::lsp` 引用。（更正：此处并无名为 `Paint` 的结构体，以本行为准。）
- LSP 收口评估（2026-12-30）：`git grep` 确认 `src/configure` 无 `crate::lsp`/`lsp::` 引用、`src/lsp` 无 `crate::configure` 引用；绘制输入（诊断/inlay/语义覆盖）在绘制前按标签路径从 `App.lsp` 拷贝为值，历史声明与状态条 chip 也经显式方法调用；`src/lsp` 下无 `static` 可变全局、`thread_local!`、`OnceLock`/`LazyLock`（仅 `&'static str` 字样）。结论：语言服务与配置私有呈现之间无隐式全局状态，该缺口按“绘制输入显式复制、状态归属 App.lsp”验收通过；后续若新增 LSP 绘制数据必须继续经 `lsp/paint.rs` 转接，不得让 `configure` 直接命名 LSP 类型。
- 端口收口（`910e707`）：`Frame`、`Host::format_link`、`Host::format_picture` 删除；`Render::body` 接收 `editable: bool`；`Configure::overlays` 返回 `Layers { modal, commands }`，链接/图片对话框的答案作为 `Command::Edit` / `Select` / `Refresh` 交回外壳执行，文档写入仍只走 `TextEdit`/`Doc::commit`。
- 端口去配置化（`d77a5d8`）：`Host::space_action`、`Host::fold` 删除；Helix 前缀菜单动作改在 `configure/plain/keys/interface/helix_space.rs` 内经通用端口（`active_path`、`tab_titles`、`selection`、`activate_tab`、`apply`）执行，折叠请求改走 `Action::Fold(FoldOp)` 由外壳 `fold_op` 统一处理。
- 参数纪律（`eb8f7fb`）：只读参数不再进入共享样板：`config_defaults` 排除 `readonly`；`mappings.conf` 里的 `readonly` 被拒绝并给出“per-file choice”警告，不进入映射参数表；`rule.<后缀>.readonly` 被 `rule_values` 忽略；全局/会话只保存排版键。新增针对性测试覆盖这三处。
- 遗留配置清理规则（`1a6757b`）：配置被移除/停用后遗留的行采用**读取时忽略、保存时不主动改写**策略（不删除用户的旧行，以免重新启用配置或回退版本时丢失选择）：`config_for` 中未知/已移除的配置名（含旧“只读”）回退到后缀默认解析；`typography` 中未知配置名被跳过，已知配置的保存行只接收该配置声明的排版键（`wrap`、`readonly` 等被丢弃）；`rule` 中 `readonly` 与非声明键被忽略。新增测试覆盖上述情况。
- 遗留名在会话与快捷键中的策略（`11e798b`）：`session` 行里的旧“只读”/未知配置名经 `handler_by_name` 得 `None`，回退默认配置且不产生只读保护或 `readonly` 参数（`tabs_lazy_tests` 已覆盖小文件恢复与后台载入大文件两种）；`settings.keys` 只保存动作名到快捷键的绑定，不含配置名，无需清理；`settings.conf` 实际重写时同样不主动剔除无效行，与前条策略一致。缺口 4 据此收口。
- 2026-12-30 06:42（Asia/Shanghai）验证：`cargo fmt --check` 干净；`cargo clippy --all-targets --locked -- -D warnings` 零警告；`cargo test --locked` 为 1873 个单元测试加 9 个集成测试全部通过（2 个单元测试 ignored）。
- 大文件与提示文案格式（`e717877`）：状态栏“只读 · 大文件”与只读提示里的 MB 改为保留一位小数（此前真实 GUI 显示 `45.948028564453125 MB`）；该格式修改后质量门全绿，未重新构建 GUI 复核。
- 真实 GUI（2026-12-30 06:30–06:37，`target/debug/silens.exe`，使用临时隔离配置目录，自有进程验证后已关闭并清理，未触碰用户真实配置）：
  - 默认配置：顶部配置菜单只列“默认（编辑）”“十六进制（只读）”；默认配置菜单含“只读”参数，勾选/取消与菜单勾选态、状态栏“只读”联动（此前已验）。
  - 大文件第三态：48,180,000 B（45.9 MB）纯文本在关闭自动整份载入时以“默认”配置打开，状态栏显示“只读 · 大文件（… MB）”，输入字符不改变正文、磁盘文件字节数不变；开启自动整份载入时后台载入完成后同一文件转为可编辑且不再显示只读。
  - 归档成员：打开 zip 列表中的 small.md 成员，标签处于只读保护（状态栏“只读”、配置菜单“只读”勾选），输入不改变正文；该标签的配置菜单仍提供 Markdown/默认（编辑）与十六进制（只读）。
  - Markdown 渲染与切换：small.md 以 Markdown 打开可见侧栏大纲与工具栏；从菜单切到“默认”后正文保留并渲染为纯文本。
  - 只读会话恢复：在“默认”配置勾选“只读”后关闭，会话行写入 `readonly` 标记；无参数重启后前台标签恢复为“默认”且状态栏显示“只读”。
- 仍未验证/仅代码审查：大文件后台载入期间进度项的逐帧显示、Markdown 链接/图片对话框与侧栏交互、CSV/JSON/图片/设置页等其他渲染器的切换与实例释放可观测行为（`e717877` 的小数格式修改也需重新构建 GUI 后目视确认）。
- 正文模型工具提取（阶段 A 推进，`6073d39`、`718ca67`、`2f99757`、`f01c8a0`、`e32da70` 及本轮 `frame::begin`）：`configure/plain/model.rs` 接手文档模型建立/复用与编辑后的 dirty/generation/fold/syntax/wrap 维护；`wrap_tail.rs` 接手映射换行索引的后台推进；`frame.rs` 的 `settle` 接手 `view` 返回后的落账（快照、文档节点、换行阶段、折叠、偏移、长行清 cache），`begin` 接手 `view` 之前的准备（叠加层登记、模型建立、wrap 推进、主题变化清排版行、按键表发布、待显示字节落点、多光标登记、补全让位）。`frame_tests.rs` 3 条测试（含 `FrameStart`）。最新质量门：1883 单元 + 9 集成全绿（2 ignored），clippy 零警告；真实 GUI 冒烟（临时隔离 profile，已清理）：Markdown 打开、切默认配置、键入字符出现未保存标记、不保存关闭后磁盘文件未变。`Host::plain_text_body` / `settings_body` 仍在，`body.rs` 仍持有 LSP 标记获取、`ViewSettings` 组装与 `view` 调用、锚点/悬停写回、右键动作、长行提示、overlays 绘制，阶段 A 未完成，最终验收不通过。
- ViewSettings 组装切片（阶段 A 推进）：新增 `ViewInputs` 与 `ViewSettings::assemble(&mut TabView, ViewInputs)`（`src/app/view/viewer_input/viewer_settings.rs`，`viewer.rs` 重导出 `ViewInputs`），把逐字段构造从 `configure/plain/body.rs` 移入视图工具侧；装配只借 `state.view`，保证 `state.edit.editor` 同时可用于 `view(...)`。新增 `viewer_settings_tests.rs` 3 条测试（输入映射、只读保留光标但不给补全、语言工具持有补全列表时不重复提供）。质量门：1886 单元 + 9 集成全绿（2 ignored），fmt/clippy 零警告；真实 GUI 冒烟（临时隔离 profile，已清理）：smoke.md 打开、切默认配置、键入 z 出现“未保存”与 23 B，不保存关闭后磁盘文件仍 22 B。`Host::plain_text_body` / `settings_body` 仍未删除，阶段 A 未完成。
- 整帧编排切片（阶段 A 推进，`daf1976`）：`configure/plain/frame.rs` 新增 `show(ui, state, index, FrameStart, ViewInputs, next_gen) -> Settled`，把 `begin` → `ViewSettings::assemble` → `view` → `settle` 合为一次调用，`body.rs` 只采集输入与执行返回结果；`frame.rs` 不再直接命名 `crate::lsp::hover::PointerHover`，改从 `app/view/viewer_input/viewer_settings.rs` 的重导出引用（`configure/plain` 下已无 `lsp` 字样）。质量门：1886 单元 + 9 集成全绿（2 ignored），fmt/clippy 零警告。一次并行全量测试里 `dropdown_tests::a_choice_opens_a_list_and_arrow_enter_picks_it` 偶发失败，单独复跑与再次全量均通过，未定位到与本次改动相关的原因，记为已知测试时序脆弱点。
- 文本视图工具落地（阶段 A 完成，`237194f`）：新增 `src/configure/plain/text_view.rs`（`TextView`/`TextViewFlags`/`TextViewOutcome`，`TextPaint` 与 `ViewInputs` 由视图工具提供），`configure/plain/body.rs` 已删除；`BodyEnv { host, text }` 与 `Render::wants_text_body` 接入 `Render::body`，`PlainRender`/`MarkdownRender` 改调 `TextView::show`，`SettingsRender` 暂经 `env.host.settings_body`；`src/app/view/render/body_dispatch.rs` 负责 `take_text_view`/`restore_text_view`/`finish_text_body`（`#[cfg(test)] viewer_body` 仅测试辅助）。`Host::plain_text_body` 已删除，`Host::settings_body` 留待阶段 B。质量门：1887 单元 + 9 集成全绿（2 ignored），fmt/clippy 零警告；真实 GUI 冒烟（隔离 profile 已清理）：Markdown 打开/切默认/键入 z 显示未保存与 23 B，不保存后磁盘仍 22 B；`prefs.conf` 设置页表单仍正常。
- 配置表单工具落地（阶段 B，`9104beb`）：新增 `src/configure/dispatch/conf_form.rs`：`ConfForm` 持有原 `SettingsPage` 的全部表单状态，`ConfFormFrame`/`FormIntent`/`ConfFormOutcome` 与 `show` 承接旧 `settings_page` 的绘制（确认块、状态、诊断、未保存标签、目录/滚动/`show_marked`、changed 清状态、Escape 分层处理），副作用改为意图返回：`HideOutline`、`RestoreDefaults`、`Save`、`Close`、`Open(path)`。`BodyEnv` 增加 `form: Option<&mut ConfFormFrame>`，`Render::wants_conf_form` 接入，`SettingsRender::body` 直接调用表单工具；`App::settings_page` 正文入口删除，改为外壳 `take_conf_form`/`restore_conf_form`（`app/ui/settings_page/settings_page.rs`），保留 `app.settings_page` 字段与 `SettingsPage` 兼容别名以维持测试/键盘/菜单访问；`settings_watch::poll` 仍在取页前由外壳执行，save 意图经外壳 `Op::Save` 执行，`restore_default_settings`/`open`/`close_settings` 等仍为外壳服务。删除 `Host::settings_body`、`app/view/layout/host.rs` 对应实现与 `src/app/ui/settings_page/settings_escape.rs`（Escape 测试改由 `settings_page.rs` 注册为 `escape_tests`）。`aspect_tests.rs` 新增 `the_settings_form_is_a_tool_not_a_host_callback`。质量门：1888 单元 + 9 集成全绿（2 ignored），fmt/clippy 零警告；真实 GUI 冒烟（隔离 profile 已清理）：`prefs.conf` 以“设置”打开，`window/font_size/wrap` 表单正常显示，点击 wrap 开关后顶部出现“未保存”、状态栏 `未保存 · 37 B · 37 字` 且标签出现脏点，不保存关闭后磁盘 `prefs.conf` 仍为 36 B 原内容。
- 阶段 C 预检记录（2026-12-30 08:39–08:53 Asia/Shanghai，修复前，真实 GUI，隔离 `%TEMP%\\silens-gui-r19`/`r20`，自有进程已关闭、目录与临时图片已清理，文件未改）：Markdown 页面 `links.md` 正常渲染目录、标题、段落与带下划线的链接；但块级图片仅显示约 20×10 逻辑点的小色块：fixture `picture.png`（160×96，蓝灰椭圆）显示为小椭圆，另用临时生成的 320×160 纯红图 `red.png` 复现为小红块，说明不是 fixture 透明背景造成的错觉。点击外链无界面变化（源码为 `ctx.open_url(OpenUrl::new_tab(address))`，可能交给系统浏览器；不再重复点击）。在该小色块处或按预期 160×96 矩形的中心单击/双击都未命中图片（点击矩形中心会把光标落到下一行列表项），图片对话框因此未弹出。设置页 `prefs.conf` 在阶段 B 后仍正常显示表单，切换 `wrap` 后出现“未保存”、37 B 与脏点。纯文本编辑（Markdown 切“默认”后键入 z）正常。仍有 38 个非测试 configure 文件引用 `crate::app::*`，未开始逐项收口。
- Markdown 块级图片尺寸修复（`104feb8`）：根因是图片首帧异步解码未完成时以 24×24 占位布局，`flow_draw::laid` 记下的占位矩形被 `Page::place` 当作已显示尺寸保留，后续帧走 `flow_picture::cached` 把真实图片压进 24×24 盒子。`flow_picture::waiting(ui, drawn, sheet)` 检查每个图片 run 的 `Image::load_for_size` 是否仍 pending；`configure/markdown/mod.rs` 在布局后若仍等待则 `page.refresh()`，保持重新布局直到纹理到达。新增测试 `a_picture_still_decoding_keeps_the_page_open_to_layout`（首帧等待为真、无图片页为假）。质量门：1889 单元 + 9 集成全绿（2 ignored），fmt/clippy 零警告；真实 GUI 隔离 `%TEMP%\\silens-gui-r22`（自有进程已关闭、目录已清理，源文件未改）：`img.md` 中 160×96 `sample.png` 以约 160×96 逻辑点完整显示，`after paragraph` 位于图片下方。图片对话框的 GUI 弹窗本次未单独复验。
- Markdown 侧 `impl App` 与快捷键旧旁路清理（`490b833`）：新增 `src/app/edit/document/document_commands.rs`，由外壳 `App` 持有 `can_write_through`、`format_selection`、`table_command`、`edit_span`、`toggle_task`（格式/编辑命令执行不再住在 `configure`）；`Render::take_chords(&mut self, ctx, selection, editable) -> Option<Vec<Command>>` 由 `MarkdownRender` 实现——Ctrl+B/I/Shift+X 返回 `Command::Format`，Ctrl+K 在本会话 `set_link_ask` 打开链接对话框并仅消费按键（`None` 表示未触发，`Some(vec![])` 表示已消费无缓冲命令）；`src/configure/markdown/inline/side.rs` 的 `impl App`、`is_markdown_config`、`can_format`、`open_link_dialog` 已删除，只保留链接对话框（`LinkAsk`/`set_link_ask`/`modal`），测试改用 `configure(app.resolved_config()).name()`；`src/configure/markdown/inline/side_chords.rs` 只产出命令，`src/app/ui/keyboard/keyboard.rs::format_chords` 取 active 编辑器选区调用当前实例的 `take_chords` 后交 `run_command` 执行；`markdown_mut` 仅测试使用（`#[cfg(test)]`）；`markdown/mod.rs` 仍为 350 行。质量门：`scripts/check.ps1` 全绿——1889 单元 + 9 集成全绿（2 ignored），fmt/clippy 零警告。真实 GUI 隔离 `%TEMP%\\silens-gui-r23`（自有进程已关闭并清理，源文件未改）：Markdown `keys.md` 按 Ctrl+K 弹出链接对话框（显示文本/地址/插入/取消），取消后页面恢复；按 Ctrl+B 在光标处插入 `****` 并出现未保存脏点与 24 B 状态，不保存关闭后磁盘仍 20 B。已知偶发测试时序失败：并行全量跑 `scripts/check.ps1` 一次在 `app::ui::settings_controls::dropdown_tests::escape_and_outside_clicks_close_without_changing_the_value` 报 `missing setting Renderer`，单独复跑与再次全量 check 均通过，与本次改动无直接关联，记为待查的测试隔离/时序脆弱点。
- 状态栏、提示行与 Helix 命令执行迁回外壳（`255179b`）：新增 `src/app/ui/chrome/strip.rs`（`impl App::status_strip` 与 `ENCODINGS`）与 `src/app/ui/chrome/hints.rs`（`impl App::hints_strip` 与 `line`），在 `src/app/ui/mod.rs` 注册；删除 `configure/plain/hints.rs`，`configure/plain/strip.rs` 只保留 `paint_bars` 与主题绘制；`configure/plain/mod.rs` 测试改为 `the_strip_and_prompt_are_drawn_by_the_shell`（断言 shell 文件含 `status_strip`/`hints_strip`、配置侧只画 `paint_bars` 且无 `impl App`）。`src/configure/plain/keys/chords/helix_command_run.rs` 移至 `src/app/edit/document/helix_command_run.rs`（`run(app: &mut App, ctx)`，从 `crate::configure::plain::keys::helix_command` 取已停车命令），在 `src/app/edit/mod.rs` 注册并从 `keys/mod.rs` 移除，`body_dispatch.rs` 改调 `crate::app::helix_command_run::run`。质量门：`scripts/check.ps1` 全绿——1889 单元 + 9 集成通过（2 ignored），fmt/clippy 零警告；`grep` 在 `src/configure` 已无 `impl App` / `&mut App`（只命中该测试断言字符串）。真实 GUI 隔离 `%TEMP%\\silens-gui-r24`（自有进程已关闭并清理，`keys.md` 仍 20 B、SHA256 不变）：Markdown 页面底部状态栏正常绘制位置、字节/字数和 `Markdown/UTF-8/LF` 药丸。状态栏/提示行在 Helix 模式下的提示行绘制本轮只由单元测试覆盖，未做 GUI 交互复验；阶段 C 全量 GUI 清单仍未完成，最终验收不通过。
- 阶段 C GUI 复验（2026-12-30 09:52–09:57 Asia/Shanghai，真实 GUI，隐藏隔离 profile `%TEMP%\\silens-gui-r25`，自有进程已逐一关闭、目录已清理；源文件除隔离 `prefs.conf` 的显式保存外均未改动）：（1）设置页 `prefs.conf` 显示 `window/font_size=15`、`wrap=开` 表单；点击 `wrap` 后出现未保存状态，Ctrl+S 保存后顶部出现“已保存 …\\prefs.conf”“已重新加载设置”，磁盘文件变为 `wrap = false`（37 B）；随后按 Escape 一次即关闭设置标签回到欢迎页（“打开一个文件或文件夹”）；（2）文件→“恢复默认设置”打开 `settings.conf` 设置页并显示确认条（说明原文件备份为 `settings.conf.bak`）；点“恢复默认”后顶部显示“已恢复默认设置”，主设置页正常显示外观/编辑/窗口/键盘/配置分组及默认控件；（3）表格配置打开 `data.csv` 正常渲染“2 行 × 2 列”及 Ada/Linus 行列；配置菜单提供 表格/默认/十六进制，切到“默认”后 CSV 源文本正常显示，切回“表格”后表格重新渲染；（4）`data.json` 以 JSON 只读配置打开，显示树形 `(2 项)`/`items: [3 项]`/`name: "silens"`；`sample.png` 以图片配置打开，显示 100% 缩放控件、160×96 蓝灰椭圆图片与底部 `图片 · 160×96 · 773 B`；（5）`img.md` 块级图片仍以完整 160×96 渲染、段落位于图片下方。未能验证项：图片对话框的鼠标双击未通过 CUA 注入（`clickCount:2` 与快速两次单击均未触发，egui 按自己的指针双击状态判断），仍仅由 `page_picture_tests` 等单元测试覆盖；Helix 模式提示行（hints_strip）与实例释放的可观测行为尚未做 GUI 交互复验。随后清理了本轮及此前遗留的 `%TEMP%\\silens-gui-r*` 临时目录。
- 阶段 C 设置页交互续验（2026-12-30 10:02–10:06 Asia/Shanghai，真实 GUI，隔离 profile `%TEMP%\\silens-gui-r26`，自有进程已关闭、目录已清理，源文件未改动）：（1）`prefs.conf` 设置页点击 `wrap` 使表单未保存（顶部“未保存”，状态栏 37 B，标签脏点），关闭窗口弹出“有未保存的修改 … prefs.conf”确认框（全部保存/不保存/取消）；点取消后窗口保留、表单仍为未保存状态；再次关闭窗口点“不保存”，窗口关闭且磁盘 `prefs.conf` 仍为 36 B、`wrap = true` 原内容（取消/放弃路径通过）；（2）在 `prefs.conf` 未保存时通过文件→“恢复默认设置”打开 `settings.conf` 与顶部确认条（提示原文件备份为 settings.conf.bak、未保存文档不受影响）；按一次 Escape 后仅确认条消失，`settings.conf` 标签仍打开并显示完整默认设置页，`prefs.conf` 标签脏点保留（Esc 分层中间态通过）；（3）Ctrl+W 在 `prefs.conf` 的配置表单内未触发关闭，标签栏关闭按钮在该窗口尺寸下也未命中，关闭脏设置窗口改用标题栏关闭按钮验证提示；Ctrl+W/标签 × 关闭脏设置页的入口行为仍待核实。未能验证项仍包括图片对话框双击、Helix 提示行、实例释放可观测行为、目录收起。
- 快捷键 Chord 语法归配置文本（本轮）：新增 `src/configure/conf/chord.rs`，把 `Chord`（字段、`parse`、`pressed`、`matches`、`allowed_while_typing`）与 `key_of`/`is_function_key` 从 `src/app/ui/keyboard/keymap.rs` 移入，并在 `configure/conf/mod.rs` 注册；`keymap.rs` 改为重导出 `crate::configure::conf::chord::Chord`，`configure/conf/syntax.rs` 的 `Chord::parse` 改经 `super::chord` 调用。`configure/conf/syntax.rs` 不再引用 `crate::app::ui`，`src/configure` 非测试文件引用 `crate::app` 的数量由 35 降为 34；真实 `app::ui` 直接引用只剩 `dispatch/conf_form.rs`、`plain/pointer.rs`、`plain/session.rs`（`plain/strip.rs` 仅文档注释提及）。质量门：`scripts/check.ps1` 全绿（fmt 干净、clippy 零警告、1890 单元 + 9 集成通过，2 ignored）。真实 GUI（r27/r28，隔离 profile，已关闭并清理，`keys.md` 于不保存关闭后仍 20 B）：Markdown `keys.md` 打开后按 Ctrl+B 在光标处插入 `**`，出现脏点与“未保存 · 24 B · 24 字”，重启二进制后复验结果一致。
- 阶段 C GUI 续验（2026-12-30 10:29–10:38 Asia/Shanghai，真实 GUI，隔离 profile `%TEMP%\\silens-gui-r29`，自有进程已关闭、目录已清理；源文件均未改动）：（1）Markdown `outline.md` 的“目录”不是外壳符号大纲，而是 Markdown 配置参数 `outline`（默认开）；在配置菜单中取消“大纲”后侧栏隐藏、正文区域左移，重新勾选“大纲”后侧栏恢复、标题条目回到侧栏，菜单勾选状态随切换更新；（2）文件→“打开设置文件...”在当前窗口打开 `settings.conf` 设置页并列出外观/编辑/窗口/键盘/配置分组；（3）在隔离 `settings.conf` 写入 `key.mode = helix` 后，纯文本 `hello.txt` 以 Helix 模式打开（状态栏 `NOR`、单个选区），按 `:` 弹出底部命令行与 `write/write-quit/quit/...` 候选列表，按 `g` 弹出 which-key 提示行（`g/e/h/l/s` 及中文动作说明）并在底部显示 `<g>`，文件保持 24 B 未变，hints 绘制与按键提示路径经真实交互复验。附带观察（未改代码，供后续判断）：在键盘设置分组可见的快捷键列表里没有从 Normal 切到 Helix 的控件；`src/settings/settings/model/typed.rs:293-295` 仅在当前已是 Helix 时输出 `key.mode` 选项，`menu_view.rs` 也没有键位菜单项，而 `docs/helix-parity.md` 仍写着 `视图 → 键位 → Helix`，三者不一致，属于既有 UX/文档缺口，不属于本次配置层重构验收项。
- 阶段 C GUI 续验（2026-12-30 10:43–10:48 Asia/Shanghai，真实 GUI，隔离 profile `%TEMP%\\silens-gui-r30`，自有进程已关闭、目录已清理；`prefs.conf` 仍 36 B、`outline.md` 仍 42 B）：（1）`prefs.conf` 脏设置标签点标签栏 × 弹出“有未保存的修改 / 关闭这个标签会丢掉它的修改”，按钮为保存(S)/不保存(D)/取消(Esc)；点取消后标签保留、仍显示未保存与 37 B；再次点 × 后点不保存，标签关闭回到欢迎页，磁盘文件保持 36 B 原内容；（2）在设置页表单内按 Ctrl+W 两次（含点击空白区后）均不关闭标签：`app/ui/keyboard/keyboard.rs:51-65` 明确写 Settings 目标只接管保存窗口和弦，不处理关闭标签，故不是回归；关闭脏设置标签的可用入口是标签栏 ×（已验证）或标题栏关闭（前轮已验证）；（3）Markdown `outline.md` 中 Ctrl+K 打开链接对话框后按一次 Escape 仅关闭对话框，页面（目录、标题、正文）恢复、文件未变且无脏点，验证了非设置对话框的 Esc 分层。仍未验证：图片对话框双击命中（CUA 双击注入限制）与实例释放的可观测 GUI 行为。
- 边界收口（2026-12-30，`9da7553`）：`configure/plain/input.rs`、`configure/plain/keys/chords/helix_command.rs`、`configure/plain/keys/targets/helix_label.rs` 中对 Helix 键位模块（`helix_run`/`helix_page`/`helix_insert`/`helix_insert_keys`/`helix_macro`/`helix`/`helix_word`）的调用改走 `configure` 自身路径或 `super::`，不再经 `crate::app` 的重导出；`src/configure` 非测试文件引用 `crate::app` 的数量由 34 降为 33（`helix_command.rs` 已完全不再引用 `crate::app`），`Doc`/`TextEdit`/`FoldOp`/`Range` 与 view 工具引用仍在，待后续逐项收口。`scripts/check.ps1` 全绿（1890 单元 + 9 集成通过，2 ignored，fmt 干净、clippy 零警告）；本次为模块路径等价替换，未重复 GUI 复验，运行行为沿用上述 r25–r30 验证。
- 实例释放可观测 GUI 复验（2026-12-30，真实 GUI，隔离 profile `%TEMP%\\silens-gui-r31`/`r32`，自有进程已关闭、目录已清理）：打开 242 行 `long.md` 后滚动到约 35–46 段（章节标题已滚出视野，滚动条在中部），在配置菜单切到“默认”时新实例从第 1 行顶部显示；再切回 Markdown 时同样从顶部 `Long`/第 1 段开始（状态栏 `2:1`、242 行），先前 Markdown 实例的 35–46 段滚动位置未复活，证明切换配置释放旧实例私有会话状态（先确认边界：outline 参数关闭后在切到默认再切回 Markdown 仍保持关闭，这是每文件参数持久化，不属于实例私有状态，行为正确）。同轮重开 `img.md` 确认图片仍按 160×96 完整绘制；CUA 系统级双击（`useSystemInput: true`）审批超时且明确未发送输入，非系统注入也不触发 egui 双击，因此真实桌面点击未作人工复验；该路径改由真实窗口帧级 GUI 测试补齐（`991ccb3`）：`gui::gui_picture_tests::double_clicking_a_painted_picture_opens_the_picture_dialog` 直接驱动实际绘制出的图片矩形中心（`picture_center` 读取 `page.rects()` 中 `run.picture.is_some()` 的屏幕矩形），送入两轮 `PointerButton` 按下/抬起，断言 `picture_dialog()` 打开、`alt == "Sample"`、`url == "sample.png"`、`span == 9..30` 且文档未脏。该测试在同一次 `scripts/check.ps1` 全量运行中通过（1891 单元 + 9 集成，2 ignored，fmt 干净、clippy 零警告）。

### 历史收尾记录（2026-12-30 中午，已被同日《重构收尾》覆盖）

以下保留中午复核时的差距清单与处理记录。其中“全部验收项均已满足”的旧结论已被当晚结构收尾推翻，仅作审计线索：

1. 阶段 A（`237194f`）与阶段 B（`9104beb`）已完成并提交：`Host::plain_text_body`、`Host::settings_body`、`configure/plain/body.rs` 与原 `App::settings_page` 正文入口均已删除；`BodyEnv` 以 `text`/`form` 两个工具槽位供渲染器绘制，外壳只做取页/还页与意图执行；`aspect_tests.rs` 已含 `the_text_body_is_not_a_host_callback`、`the_settings_form_is_a_tool_not_a_host_callback` 与既有 shell 边界扫描。Markdown 块级图片尺寸缺陷已由 `104feb8` 修复并完成渲染复验。阶段 C GUI 复验已推进：r25–r31 覆盖设置页、图片、目录、Helix 提示、链接 Esc 与实例释放可观测行为；图片对话框双击由帧级 GUI 测试 `991ccb3` 覆盖。但这一轮验收只覆盖了表面钩子与行为；当时正文仍整块搬移、`Host` 仍有 `dyn Any`/`apply(Action)`、会话仍经 `egui::Context` 临时安装、设置表单仍整页搬移，并未满足《收尾计划》的结构边界。
2. `src/configure` 仍有 33 个非测试源文件直接引用 `crate::app`（`9da7553` 把 `helix_*` 键位模块调用改走 configure 自身路径，`helix_command.rs` 已清零）。逐项清点结论：这些引用均为顶层共享工具，不再有反向重导出回环或旧配置旁路——（a）文档编辑工具 `app::doc::{Doc, TextEdit}`、`app::edit::{doc::Doc, folds::FoldOp, range::Range}` 与 `app::doc::multi`/`auto_indent`/`auto_pair`；（b）视图/几何工具 `app::view::{viewer_hit::Canvas, text_util, viewer_metrics, viewer_settings, viewer_scroll, scroll_look, caret_blink, binary_body, wrap_map, viewer, viewer_ime}` 与 `app::mapped::Mapped`、`app::find::mapping::Mapping`；（c）排版/配置绘制助手 `app::typography::Family`、`app::ui::settings_*`（仅 `dispatch/conf_form.rs`）与 `app::ui::context_menu::attach`（仅 `plain/pointer.rs`）；`plain/keys/mod.rs` 的 `use crate::app::*;` 只服务上述共享名。`src/app/mod.rs` 对 configure 的唯一反向重导出是 Helix 键位表（`640dbbb` 归入 `configure/plain/session.rs`、`27f95ac` 归入 `configure/conf/chord.rs`）；`SemanticMenu` 归 `configure/plain/session.rs`，`plain/session.rs` 不再引用 `app::ui`；`impl App`/`&mut App` 已全部清零（`490b833`、`255179b`）：`hints_strip`/`status_strip` 归 `src/app/ui/chrome/{hints,strip}.rs`、`configure/plain/strip.rs` 只留 `paint_bars`、Helix 命令执行归 `src/app/edit/document/helix_command_run.rs`。因此该差距按“共享工具显式依赖、无旧旁路/兼容层”判定收口；剩余的引用数量继续作为结构统计指标保留，不再是验收阻塞项。

## 后续改动（2026-12-30 中午）

- 键位选择归入默认配置参数：`configure::HELIX_PARAMETER`（`key = "helix"`，0..1 开关，默认 0）加入 `DefaultConfigure::parameters`，配置菜单显示 `Helix` 复选行；`active_value`/`set_parameter` 以 `settings.key_mode` 为唯一权威，切换即持久化并刷新当前实例；`config_defaults`、`rule_values` 与 `mappings.conf` 均将其视为窗口级选择而排除。与 `key.mode = helix` 等价，不再依赖文档中此前不存在的“视图→键位→Helix”路径（`docs/helix-parity.md` 已同步）。
- 首次打开默认窗口改为 575×695 逻辑点（200% 缩放下 1150×1390 物理像素），约占 1560×1040 逻辑屏幕 37% 宽、67% 高，对齐参考记事本截图；有横向需求时可加宽，高度保持约 695 逻辑点。规范写入 `docs/conventions.md` 的“窗口尺寸”，`docs/install.md` 同步；agent 真实 GUI 验证不再使用过大或极端窗口。
- 真实 GUI 验证（隔离 `%TEMP%\silens-gui-r34`，自有进程已关闭并清理）：无 `SILENS_SIZE` 启动时 CUA 窗口 bounds 为 1150×1390（物理像素）；默认配置菜单出现 `Helix` 行，勾选后状态栏变 `NOR`/`1 sel`，隔离 `settings.conf` 写入 `key.mode.now = "helix"`；重启后状态栏与菜单勾选保持 Helix；取消勾选回到普通模式，`key.mode.now` 行随默认值省略。质量门：`scripts/check.ps1` 全绿（1894 单元 + 9 集成通过，2 ignored，fmt 干净、clippy 零警告）。
- LSP 复查（2026-12-30，针对用户反馈的 `Roots Scanned 93%`）：隔离复制 `D:\CS\Rust\iostream`（不含 target/.git）冷启动实测，`rust-analyzer` 在 2.5s/12.2s/14.7s 分别为 Indexing 23%/66%/100%，16.2s 变为“LSP · rust · 就绪”；93% 是索引中间态，未发现死锁或回归，`--log-file` 日志仅两条路径 notify 警告。若长时间（>30s）仍停在同百分比，建议再查项目内 `rust-analyzer` 日志与 target 占用。

## 重构收尾（2026-12-30 晚）

按 [config-refactor-plan.md](config-refactor-plan.md) 的四条验收边界完成并复核；本节的结论取代上文中午记录中“全部验收项均已满足”的旧结论。

### 结构结果

1. **持久文档归文档工具持有**：新增 `src/app/edit/storage/document_tool.rs` 的 `DocumentTool`（持有 `Vec<TabState>`，实现 `Deref`/`DerefMut` 与 `IntoIterator`），`App.state` 改为该工具类型。`src/app/view/render/body_dispatch.rs` 的 `draw_text_body` 直接经 `DocumentTool` 借出 `&mut TabState` 与 `&mut Document` 交给 `plain::show`，文本正文整条路径不再搬运文档或标签状态；`take_text_view`/`restore_text_view`/`TextView`/`TextViewFlags`/`TextViewOutcome`/`BodyEnv` 与 `configure/plain/text_view.rs` 已删除。外壳仍保留标签索引、路径、磁盘读写、窗口与菜单职责；`DocumentTool` 是外壳持有的文档工具集合，不经 `egui::Context` 槽转移，也不把整个 `TabState` 取走再放回。
2. **配置接口强类型、职责收窄**：`Render` 删除 `body`、`take_plain_session`、`put_plain_session`、`plain_session`、`as_any`、`as_any_mut`；只读、类型化查询与绘制结果走具体类型或 `SharedSession` 句柄。`Host` 删除 `ensure_instance`、`render_as_mut`、`apply`、`notice`、`set_parameter`、`settings_body`，只保留窄操作：`index`/`open`/`next_tab`/`previous_tab`/`selection`/`activate_tab`/`tab_count`/`tab_titles`/`active_path`/`paste`/`fold`；配置只发 `Command`/`Layers`/`FormIntent` 等意图，由外壳执行。生产源码中已无 `render_as_mut`、`downcast_mut`、`as_any` 或 `Host::apply`（测试里保留的是字符串断言）。`MarkdownConfigure` 不再实现 overlays/document_tools；Markdown 的工具栏与链接/图片对话框归 `MarkdownRender`（实现位于 `src/configure/markdown/document/render_hooks.rs`，由 `mod.rs` 的类型化委托调用），外壳菜单条经 `ensure_instance` 后调用 `document_tools`，`configuration_overlays` 调用 `overlays`。
3. **模式私有会话真正归配置实例**：`PlainRender`、`MarkdownRender` 各自持有 `Arc<Mutex<PlainSession>>`（`SharedSession`）；`egui::Context` 槽只保存句柄克隆供跨模块访问，`plain::session::with` 先克隆句柄释放锁再锁会话，不再 `take`；`PlainSessionOwner`、`NEXT_INSTANCE` 与 `take_plain_session`/`put_plain_session` 已删除。`App::open_plain_session`/`close_plain_session` 在有/无渲染器实例时安装对应句柄或空句柄，切换配置或关闭窗口时随实例释放旧会话。`MarkdownRender` 的 `link_ask`、`page.picture_ask`、`nav`、`outline_width`、`page` 等仍在实例内；切换配置再切回会创建新实例，不复活旧会话状态。
4. **设置表单原地绘制**：`ConfForm` 仍保存在 `self.settings_page` 槽中，`ConfFormFrame<'a>` 只借 `&mut ConfForm` 绘制一帧并产出 `FormIntent`；新增 `show_conf_form` 在同一方法内借用表单、取回 `ConfFormOutcome` 并交给 `apply_conf_outcome`，删除 `take_conf_form`/`restore_conf_form` 与整表单 `mem::take`。表单状态继续由 `App.settings_page` 与保存/恢复/监听流程共享，外壳只在设置页激活时调用它。
5. **行数与边界**：`frame.rs` 拆出 `src/app/ui/chrome/configuration.rs`（`configuration_overlays`）；Markdown 的 `impl Render` 保留在 `mod.rs`（342 行），工具栏/对话框实现移到 `render_hooks.rs`；`frame.rs` 332 行，均低于 350 行预算。

### 验证（2026-12-30 晚，Asia/Shanghai）

- 质量门：`cargo fmt --all` 干净；`cargo test` 1893 passed / 0 failed / 2 ignored；`cargo clippy --all-targets -- -D warnings` 零警告；`cargo build` 成功。
- 反例检查（生产源码，排除 `*_tests.rs`、`host_tests.rs`、`aspect_tests.rs`）：`render_as_mut|downcast_mut|as_any|PlainSessionOwner|BodyEnv|TextView|take_plain_session|put_plain_session|take_conf_form|restore_conf_form|Host::apply` 无命中。
- 真实 GUI（隔离 `%TEMP%\silens-gui-r37`/`r38`，隐藏 APPDATA/LOCALAPPDATA；无 `SILENS_SIZE`，窗口实测 1150×1390；自有进程已关闭、目录已清理）：
  - 纯文本 `hello.txt` 输入 `z`：正文变 `hezllo world`，状态栏 `未保存 · 25 B · 25 字`、标签脏点；`Ctrl+Z` 撤销后回 `hello world`、24 B、干净；
  - `Ctrl+N` 新建“未命名”标签输入 `abc`，切回 `hello.txt` 再切回未命名：两标签正文/光标各自保留，状态栏显示 `标签 2` 与未保存；关闭含未保存标签的窗口弹确认框，按 `D`（不保存）后退出；
  - `img.md` 以 Markdown 打开：图片完整渲染（160×96 逻辑点，2× 屏 320×192），`after paragraph` 位于图下；`Ctrl+K` 弹出链接对话框，Esc 关闭后目录/标题/图/段落恢复、文件保持 46 B；配置菜单切“默认”显示源文本，再切回 Markdown 重新投影图片与段落；
  - 文件→“打开设置文件…”：`settings.conf` 表单正常显示外观/编辑分组；切换“插入制表符而不是空格”开关后出现未保存、标签脏点与 1395 B/873 字，`Ctrl+S` 后提示“设置已重新载入”、状态回到干净，隔离 `settings.conf` 写入 `插入制表符而不是空格 = true`；
  - 纯文本配置菜单勾选 `Helix` 后状态栏出现 `NOR`/`1 sel`，切换即时生效（键位选择与重启持久化此前 r34–r36 已独立验证，本轮未重复重启）。
- 额外观察（非本次验收项，未改代码，留待后续单独确认）：r37 首次对 `hello.txt` 输入 `z` 后按 `Ctrl+Z` 回到干净并关闭窗口；再次启动时隔离 profile 的 `backup/9d4dbc0bbaa9d034.txt` 仍含 `hezllo world` 并被恢复为脏标签，而磁盘 `hello.txt` 仍是 24 B 原内容。疑似撤销回干净后未清理旧备份、启动时无条件恢复备份的既有行为，与本次重构改动无直接对应关系，建议后续单独核查备份生命周期。

## 只读复核整改（2026-12-30 晚，进行中）

随后独立只读复核指出并确认：上一节只能算功能回归与部分入口迁移的完成记录，**不能证明重构整体完成**。当前确认的缺口与整改状态：

1. **正文归属（P0，已完成）**：上一版遗留的 `App.tabs: Vec<Document>` 双持有已删除。`DocumentTool` 直接持有 `tabs: Vec<Document>` 与私有 `states: Vec<TabState>`，只通过 `push_owned`/`remove_owned`/`replace_owned`/`swap_owned`/`truncate_owned`/`clear` 成对维护，并用 `get_doc_and_state_mut` 成对借出正文与编辑状态；`App` 仅保留 `state: DocumentTool`，正文绘制、保存、关闭、状态切换、脏判断和后台载入全部改走成对接口。`242b6e0` 移除了 `DocumentTool`/`TabState` 的可变解引用旁路，`f3ab461` 移除了 `TabSlot` 中间层，`61e0893` 增加源码守卫，确认生产路径只有 `document_tool.rs` 直接变更 `tabs` 向量。真实 GUI 冒烟（1150×1390 隔离 profile）：点击定位、输入 `z` 变脏、`Ctrl+Z` 撤销干净、`Ctrl+N` 新建标签输入 `abc`、两标签切换内容保留、关闭未保存标签弹确认并按 `D` 退出。全量 `cargo test` 1933 passed / 0 failed / 2 ignored，fmt/clippy 零警告。配置实例与 LSP 租约见第 3 项。
2. **配置层反向依赖（P0，未完成，已缩小范围）**：2026-12-30 深夜起按依赖类型分批外提：`mapped` 移到 `src/mapped.rs`（`bc56400`）、字体族 `Family` 移到 `src/typography.rs`（`45cb538`）、`FoldOp` 移到 `src/fold_op.rs`（`b2675e3`）、`TextEdit` 移到 `src/text_edit.rs`（`1748477`）、滚动请求归 `configure/plain/session.rs` 的 `ask_scroll_rows` / `take_scroll_rows`（`61e3296`）、`scroll_look` 与 `viewer_scroll` 移入 `configure/rendering/`（`437dead`，2026-12-31）。`af8c4db`、`e5da42b`、`96cf072`、`ecae3d6`、`95ceb74` 与 `f48cffe` 又让 `plain/frame.rs`、`plain/keys/targets/helix_label.rs`、`plain/keys/core/helix.rs`、`plain/keys/mod.rs`、Markdown 三个 block 与 `plain/apply.rs` 复用已有边界类型和 `plain/mod.rs` / `markdown/mod.rs` 的集中 re-export；直接引用的文件从最初 33 个降到 1 个，只剩 `plain/mod.rs` 的集中 re-export 边界（2026-12-31：表单 UI `conf_form.rs` 连同其 app 侧状态类型 `PageControls`/`Watch`/`Directory`/`Recorder` 迁回 `src/app/ui/settings_page/conf_form.rs`，配置层仅保留 `wants_conf_form()` 布尔契约；aspect/dependency/settings_page 测试与 clippy 通过）（`plain/{input,pointer,document_node}.rs` 与 `markdown/mod.rs` 已改经 `plain/mod.rs` 的集中导出；这只是收口到 re-export 边界，不代表反向依赖已消失）。`conf_form.rs` 的依赖不止绘制调用：`ConfForm` 字段直接持有 app 侧的 `Watch`、`Directory`、`Recorder`、`PageControls`，且 `show` 使用 app 的 `settings_diagnostics`/`settings_document`；要真正移除该依赖，需先把这些表单状态类型整体迁到配置层或通过接口注入，而不能只搬 `show`。（引用 app UI 表单控件）。它们依赖 `Doc` 编辑模型、表单控件或 `Host` 契约，需要随文档工具与 Host 收口一并替换；此前把单个文件或单类型搬出只算降低耦合，不等于完成本项。已加机器约束：`configuration_layer_reverse_dependencies_do_not_grow` 按生产段扫描精确允许清单：只有 1 个存量文件（`src/configure/plain/mod.rs`）可以显式引用 `crate::app`，新文件会被拒绝，移除依赖无需改测试；为满足 350 行预算，`0ac3478` 把它从 `aspect_tests.rs` 拆到 `src/configure/dispatch/dependency_tests.rs`。**口径限制（2026-12-31 复核）**：该扫描只统计文件里的显式 `crate::app` 路径；像 `helix_label.rs` 仍通过 `super::{viewer_cues, viewer_cache, helix_run, coords, viewer_settings}` 等路径依赖 app 模块，`plain/mod.rs` 与 `markdown/mod.rs` 仍集中 re-export 编辑模型和 drawing helpers，文件数下降不能证明反向依赖已收口，后续应以实际模块依赖图和所有权迁移为准。
3. **会话与生命周期（P1，LSP 租约已落地）**：已提交 `6e748d8`、`a43175b`、`1f82dd0`、`1dd4d69`：`TabInstance` 创建时一次性接收 `SharedSession`，`release_instances`/`release_instance` 统一取消标签工作并释放实例；`LspHost::release_document` 清理按路径归属状态。2026-12-31 新增配置实例→LSP 的文档租约：`TabInstance.lsp_lease` 在实例创建（`ensure_instance_for`）时登记路径，`LspHost.leases: BTreeMap<PathBuf, usize>` 维护引用计数；`sync_documents` 只同步当前租约集中的路径，`release_instance`（含配置切换、标签关闭、保存为后重建）归还租约，最后一个租约归还时立即发送 `textDocument/didClose` 并清理该路径语言状态；同一路径的多个配置实例共享租约计数。全量 1932 passed / 0 failed / 2 ignored，fmt/clippy 零警告；重建二进制后 1150×1390 隔离 GUI 点击、输入变脏、`Ctrl+Z` 撤销回干净冒烟通过。仍未完成：`LspHost` 仍是挂在 `App` 上的宿主（租约已按配置实例追踪，但宿主本身未拆为多实例/按配置分区），egui 临时槽共享仍存在。
4. **参数契约与清理语义（P1，未完成）**：`7999ec4` + `abc4517` 为 `Parameter` 增加了显式 `ParameterKind`（`Switch` / `Range{step,decimals}`），只读/Helix/大纲走 switch，字号/缩放/字体走 range，配置弹窗按 kind 分区，加减步进、拖拽精度与小数位由 kind 驱动。仍未完成：`Parameter`/`ParamChange` 的值仍以 `f32` 存储；逐文件值、全局值、样板与壳字段分散在 `TabFile.values` 与 `App.config_values` 等多处；旧配置卸载/不再适用/载入失败/临时只读的清理动作需要按生命周期状态明确区分。
5. **验收纪律**：之后每个里程碑必须同时给出“旧权威入口已删除”的可机械检查证据（禁止旧字段/旧导入/旧调用），不以新增接口、测试绿灯或个别 GUI 冒烟替代结构验收。本文此前“完成/验收”表述按本节降级为“历史实现与局部回归记录”。

### 剩余反向依赖迁移清单（仅剩 `src/configure/plain/mod.rs` 的集中导出）

目标是把配置层需要的共享类型迁到中立模块（`crate::doc`、`crate::view`、`crate::text_edit` 等），让 `plain` 通过中立路径导入，然后从 `dependency_tests.rs` 的 `ALLOWED_REVERSE_DEPENDENCIES` 中删除最后一项。建议按依赖由内到外分三批，每批单独过质量门并更新允许清单：

- **2026-12-31 迁移进度**：批次 1（`744c061`）把 Doc/TextEdit/undo 等编辑模型与 job 移至 `src/doc_model`、`src/job.rs`；批次 2（本轮）把 `text_util`、`visual_width`、`wrap`、`wrap_map`、`viewer_metrics`、`viewer_cache`、`viewer_wheel` 移至 `src/view/`，旧 `app::view` 路径用 re-export 保持，质量门 1934 单测 + 9 集成全绿。下一批目标是把 Folds/Mapping 与仍依赖 `ViewSettings`/`Canvas` 的 viewer 模块一起移出 app；`row_width` 因引用 `viewer_xscroll`/`viewer_settings` 暂留 app。**批次 3（本轮）**：纯折叠核心（`fold_headings`/`fold_rule`/`fold_scan`/`fold_tags`/`Folds` 模型与测试）移至 `src/folds/`，app 侧只留 `folds.rs` 重导出与 `fold_gutter`/`folds_ops` 适配器；`mapping` 及测试移至 `src/view/mapping.rs`，`plain/mod.rs` 改从中立 `view::mapping` 导入。质量门 1934 单测 + 9 集成全绿，`cargo build` 后隔离 GUI 冒烟（输入/撤销）通过。剩余批目标：仍依赖 `ViewSettings`/`Canvas` 的 viewer 模块、`viewer_cues`/`viewer_settings`/`viewer_hit` 与 `context_menu` 适配器。**补充（同批）**：`viewer_ime` 移至 `src/view/viewer_ime.rs`（仅依赖 `Doc` 与 egui），`plain/mod.rs` 的 `viewer_cache`、`viewer_ime` 改为直接从中立 `crate::view` 导入；质量门 1934 单测 + 9 集成全绿。
- **批次 4（2026-12-31，context_menu 适配器注入）**：`configure/plain/pointer.rs` 不再引用 `crate::app::ui::context_menu`，只调用 `Frame.attach_menu(&egui::Response) -> Option<crate::Action>`；外壳在 `app/view/glide/viewer_input_frame.rs` 注入 `context_menu::attach`。`plain/mod.rs` 删除 `context_menu` 集中导出，剩下的 `crate::app` 显式导入只有 `viewer`、`viewer_hit`、`viewer_cues`、`viewer_settings` 四个（合并为 3 条 `use`）。质量门：fmt 干净、clippy 零警告、1934 单测 + 9 集成 + 2 ignored 全绿；重建二进制后隔离 GUI 冒烟（点击定位、输入变脏、Ctrl+Z 撤销回干净）通过。自动化右键仍受 CUA 原始指针事件限制，未在 GUI 中打开右键菜单；菜单挂接走同一注入函数并由现有菜单单测/帧级路径覆盖。

1. **文档模型**：`Doc`、`doc`（含 `multi`）、`Range`、`Mapping`、`TextEdit`（已在 `crate::text_edit`）。这批先迁出，`auto_indent`/`auto_pair` 随文档编辑语义一起移动或改为只依赖中立类型。
2. **视图几何与排版工具**：`viewer_hit`、`text_util`、`viewer`、`viewer_metrics`、`wrap_map`、`coords`、`visual_width`、`viewer_cache`、`viewer_cues`、`viewer_settings`、`job`。`viewer` 是 plain 绘制的主入口，迁移时要同步替换 `viewer_settings.rs` 对 `App` 字段的读取，改成显式输入结构。
3. **界面适配器**：`context_menu`、`viewer_ime::ime`、`auto_indent`/`auto_pair` 若仍留在外壳，则应通过窄接口（返回意图/回调）而不是类型别名注入，之后删除 `plain/mod.rs` 的 `crate::app` 与 `super` 隐式依赖。

每批完成后在 `src/configure` 生产代码里扫描 `crate::app` 与经 `super::` 取到的应用类型，确认直接与隐式依赖同步下降；只移动别名或让中立模块重导出 `crate::app` 不算完成。

此前单独记录的“LSP 补全独占”及后续 UI 切片（悬停高度稳定、右键菜单分组无快捷键提示、补全来源/手动自动标识、结构化补全列、语义着色重做、LSP 配置迁入 `settings.conf` 与默认配置浮层开关/齿轮面板）均已实现并完成测试与相应隔离 GUI 复核，详见 [ui-polish-backlog.md](ui-polish-backlog.md)、[lsp.md](lsp.md) 与对应提交；这些功能进展不改变上方结构与所有权缺口尚未完成的结论。

**2026-12-31 批次 5（viewer 外围纯视图迁移）**：`viewer_mixed`、`viewer_rtl`、`visual_row`（含测试）、`viewer_hit`、`viewer_cues`、`caret_blink` 已移至 `src/view/`；`viewer_hit` 通过 `src/view/canvas_settings.rs` 的 `CanvasSettings` 窄接口读取字体/滚动值，`viewer_cues` 通过 `CueSettings` 读取 caret/mapping/wrap，实现仍由 app 的 `ViewSettings` 提供，app 侧保留旧路径重导出。`configure/plain/mod.rs` 的 `crate::app` 显式依赖降到 `viewer` 与 `viewer_settings` 两个模块。质量门：fmt 干净、clippy 零警告；单线程 `cargo test --bin silens -- --test-threads=1` 为 1934 passed + 2 ignored（并行全量运行时 `settings_controls::dropdown_tests` 两项曾因已知的共享语言环境/时序脆弱点偶发失败，单独运行均通过；不是本批引入），9 个集成测试通过；重建二进制后隔离 GUI 点击定位、输入变脏、Ctrl+Z 撤销回干净通过。`viewer_hit` 测试随模块迁入后已改为中立路径，`viewer_cues` 的 truth 测试 include 路径已更新。

**2026-12-31 批次 6（下一批的共享基础）**：把 `ViewSettings` 强依赖的纯逻辑移出 app：`brackets`（含测试）移至 `src/view/brackets.rs`，`syntax_rows` 移至 `src/view/syntax_rows.rs`，`view_snapshot` 的数据结构 `Span/Line/Snapshot/Report`、JSON 序列化、`cursor_of/reach` 与测试移至 `src/view/view_snapshot.rs`；app 侧 `layout/view_snapshot.rs` 只保留 `capture`（读取 helix 选区与 document mapping）并通过 re-export 保持旧路径。`app::edit` 与 `app::view` 保留旧重导出；`brackets`/`syntax_rows` 的文档导入改走中立 `crate::doc_model::doc::Doc`。`viewer_settings` 仍留在 app，继续持有 `TabView`/`Action`/`WrapHold`/`RowWidth`/`complete::Popup` 等 app 契约，`viewer` 编排尚未迁移；`configure/plain/mod.rs` 的显式 `crate::app` 依赖仍是 `viewer` 与 `viewer_settings` 两项。

**2026-12-31 批次 6 补充**：内置补全模型 `complete.rs`（`Popup`/候选生成/接受应用，含 `complete_tests.rs`）移至 `src/view/complete.rs`，导入改为 `crate::doc_model::doc::Doc` 与 `crate::text_edit::TextEdit`；`app::ui` 保留旧重导出，所有旧路径调用不受影响。

**2026-12-31 批次 7（设置与换行核心迁移）**：`viewer_settings`（`ViewSettings`/`ViewInputs`/`TextPaint`/`ViewOutcome`）、`wrap_hold`（含测试）、`row_width`（含测试）、`viewer_xscroll` 迁入 `src/view/`；`assemble` 与 `CueSettings`（读取 `helix_state::caret`）留在 app 侧 `src/app/view/layout/view_settings_host.rs`，作为 `ViewSettings` 的外壳适配 impl，`viewer_settings_tests.rs` 也由该文件挂载。`configure/plain/mod.rs` 的显式 `crate::app` 依赖只剩 `viewer` 一个模块（绘制编排仍在外壳）；下一批需要继续拆 `viewer` 对 `viewer_input_frame`、`viewer_rows`、`viewer_lsp`、`viewer_anchor`、`viewer_caret`、`helix_state`/`helix_label`/`fold_gutter` 等外壳模块的依赖。
