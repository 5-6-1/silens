# 正文表面端口设计（草案）

> 状态：历史设计草案（正文表面端口已部分拆分但仍通过 `ViewHooks` 等回调控制外壳；本页“未实现”为当时状态）。当前差距与待办见 [独立审计与待办总表](config-refactor-audit.md)。
> 更高层原则见 `config-refactor-proposal.md`（配置只使用顶层提供的约定与工具，顶层不调用配置业务）与 `config-refactor-discussion.md`。

## 1. 现状与问题

外壳每帧调用 `Render::body` 时把整个 `App` 当作 `&mut dyn Host` 交出去（`src/app/view/render/render.rs` 的 `body_from_the_configuration`：先从实例槽位取出实例，再 `instance.render.body(ui, self, editable)`，返回 `false` 才退回页面路径 `render_body`）。

`Host`（`src/configure/dispatch/host.rs`）里仍有两个只为具体正文存在的具名入口：

| Host 入口 | 调用方 | App 实现 | 实际绘制代码 |
| --- | --- | --- | --- |
| `plain_text_body(ui)` | `configure/plain/render.rs:25`、`configure/markdown/mod.rs:79`（源码侧） | `app/view/layout/host.rs` → `App::viewer_body(self, ui, editable)` | `configure/plain/body.rs` 中的 `impl App`（约 350 行，直接操作 `App` 的 `tabs`、`state`、`settings`、`find`、`lsp` 等字段） |
| `settings_body(ui)` | `configure/dispatch/settings_config.rs:48` | `app/view/layout/host.rs` → `App::settings_page(ui, &ctx)` | `app/ui/settings_page/`（读写设置草稿，同样直接操作 `App` 字段） |

问题不是名字，而是所有权与依赖方向：

- `Host` 表面上是配置到外壳的端口，却带有按正文对象命名的能力，等于外壳仍知道"纯文本视图/设置表单"这两种具体正文。
- 真正绘制纯文本正文的 `viewer_body` 是 `impl App`，配置侧（`PlainRender`、`MarkdownRender`）只转调 `host.plain_text_body`；"配置决定何时画"只是形式，绘制状态与副作用仍归 `App` 方法。
- `viewer_body` 在一次调用里混合了模型建立、映射/换行缓存、折叠同步、按键模式发布、LSP 绘制输入、查找匹配、只读保护等多项副作用；`settings_page` 直接在页内修改设置草稿并落盘。两者都依赖 `&mut App`，测试只能用真实 `App` 或借助 `ctx` 临时数据，难以用假端口隔离。

按 `config-refactor-proposal.md` 的硬条件："临时适配必须绑定到具体迁移阶段，在该阶段结束连同旧旁路和旧入口一起删除；不能出现永久双轨、只为让旧调用继续工作的薄包装也算未完成。" 因此仅把两个方法改名、搬进第二个 trait 或包一层自由函数不算收口。目标状态是：**外壳只给通用工具与能力；配置自己拥有正文的布局与绘制过程；`Host` 不再出现 `plain_text_body`、`settings_body`。**

## 2. 目标形态

把两种正文视为**共享工具**，而不是外壳对配置的照顾：

- **文本视图工具（TextView）**：把一份已打开文档按行/折行/映射绘制成可滚动、可交互的文本正文。它不认识"默认配置"或"Markdown"；它只知道传入的文档、标签视图状态、只读与否、绘制输入（高亮、诊断、inlay、语义覆盖等）。默认配置与 Markdown 源码侧都调用它。
- **配置表单工具（ConfForm）**：把 `.conf` 文档呈现为可编辑的设置卡片（任意 `.conf` 文件，不只是程序的 `settings.conf`）。设置配置调用它。

外壳（`App`）负责构造一次正文调用的**输入与环境**：借用哪些文档/标签状态/只读参数，提供哪些外壳服务（打开、切标签、通知、切换配置等）。配置实例收到这个环境后，自己决定画哪部分、何时请求工具、把产生的外壳动作作为值交回。工具不回调配置，也不按配置名分支。

### 2.1 接口草图（不是最终签名）

```rust
/// 一次正文绘制所需的、互不重叠的借出集合，由外壳逐帧组装。
pub(crate) struct BodyEnv<'a> {
    pub host: &'a mut dyn Host,      // 只留通用外壳服务：打开、切标签、通知、参数、实例访问等
    pub text: Option<&'a mut TextViewFrame<'a>>, // 文本视图工具的当帧输入
    pub form: Option<&'a mut ConfFormFrame<'a>>, // 配置表单工具的当帧输入
}

impl Render for PlainRender {
    fn body(&mut self, ui: &mut egui::Ui, env: &mut BodyEnv<'_>, editable: bool) -> bool {
        if let Some(text) = env.text.as_deref_mut() {
            text.show(ui, editable); // 配置决定画文本正文；工具只画传入的正文
        }
        true
    }
}
```

关键约束：

1. **结构化借出不经过 `&mut App`**：`TextViewFrame`/`ConfFormFrame` 只拿到该正文需要的字段借用（文档、标签的视图/编辑状态、只读判定、绘制输入、查找视图等），由外壳用 Rust 字段级借用分别构造；不再像现在这样把整个 `App` 交给 `Host` 再由 `App::viewer_body` 自行取字段。若必须同时借两处，就把其中一处改为值拷贝（如 LSP 绘制输入已经是拷贝）。
2. **副作用变成返回值**：`viewer_body` 当前会切配置（二进制提示"十六进制"）、打开配置弹层、发布按键模式、推进完成状态等；`settings_page` 会写草稿、保存设置。迁移后工具把这些作为 `BodyIntent` 枚举或明确的工具输出返回，由外壳在实例还回去之后统一应用；绘制代码内部不直接调用 `Host::apply`/改 `App` 标志。
3. **只读与状态归属不变**：只读判定仍来自顶层标签状态（`App::read_only_for`）；`TextView` 只接收 `editable` 与是否画映射的结论，不再自己决定"只读"。
4. **没有按配置名的分支**：`TextView`/`ConfForm` 的代码中不得出现 `Plain`、`Markdown`、`Settings` 等配置标识；它们只知道通用输入。
5. **删除旧入口**：迁移完成的提交必须同时删除 `Host::plain_text_body`、`Host::settings_body`、`host.rs` 中的两个实现，以及 `body_from_the_configuration` 中只为它们存在的兜底；不允许保留旧 trait 方法作为兼容层。

## 3. 迁移顺序（与提案第 6 节一致：先纯文本，再特殊页面）

### 阶段 A：文本视图工具抽取（最大切片，先做）

目标：`PlainRender::body` 与 `MarkdownRender::body`（源码侧）不再经 `Host` 回调外壳，而是调用 `TextView` 工具；`App::viewer_body` 降为外壳对工具的一帧组装与结果应用，绘制逻辑迁入工具模块（可暂放 `src/configure/plain/view/` 或顶层工具目录，不新增 crate）。

拆分建议：

1. **盘点 `viewer_body` 的输入**：文档与 `Data::Text`、`state.view`/`state.edit`/`state.file`、`settings` 的缩进/Tab/键位/自动载入、`find` 视图、高亮语法与 overlay、主题调色板、LSP 绘制输入（经 `lsp/paint.rs` 的值拷贝）、`editable` 与 `read_only`。多数已是只读拷贝或互不重叠的字段。
2. **盘点副作用**：模型/映射建立与 wrap 缓存推进、折叠同步与恢复、`keep_caret` 恢复、`reveal` 应用、按键模式发布、`multi::publish`、`complete.yield_to_server`、二进制提示的配置切换/弹层、选区/结果上报等。逐项决定留在"外壳应用结果的函数"还是工具内部；对 `ctx` 数据的发布保留为显式调用，不在工具里读配置会话。
3. **建立 `TextViewFrame` 值结构**：构造时不持有 `&mut App`，只借用需要的字段；工具函数签名 `show(ui, &mut TextViewFrame, editable) -> Vec<BodyIntent>`（或等价结果结构）。
4. **接入调用方**：`Render::body` 签名改为接收 `BodyEnv`；`PlainRender`、`MarkdownRender` 的 `body` 去掉 `host.plain_text_body`；`body_from_the_configuration` 不再把 `self` 充当整段绘制期的 `Host`。
5. **移除旧入口**：删除 `Host::plain_text_body` 与 `App::viewer_body` 的旧包装（或其改为纯外壳组装函数），跑质量门并提交。

验收：`git grep "plain_text_body"` 为空；`PlainRender` 与 `MarkdownRender` 的正文测试通过；配置切换（含 Markdown 源码/页面侧、只读参数、大文件、归档成员）行为不变；设置页仍可用旧路径，但该旧路径必须在阶段 C 删除。

### 阶段 B：配置表单工具抽取

目标：`SettingsRender::body` 调用 `ConfForm` 工具而不是 `host.settings_body`。`ConfFormFrame` 借用 `.conf` 文档、草稿/编辑状态、设置页焦点与提交结果通道；动作（保存、应用、切换设置页组）以`FormIntent` 返回并由外壳执行。删除 `Host::settings_body` 与 `App::settings_page` 旧入口。

### 阶段 C：清理与验收

- 删除 `Host` 中两个具名入口及 `app/view/layout/host.rs` 的对应实现；`git grep "plain_text_body\|settings_body"` 只允许测试/文档中的反例断言。
- 增加架构测试：扫描 `src/configure/dispatch/host.rs` 的 trait 方法名，不含 `plain_text_body`、`settings_body`；扫描工具模块源码不含配置名（按现有测试布局的源码扫描方式实现）。
- 用真实 GUI 复验（见交接文档"真实 GUI"段），之后按提案完成剩余 `configure -> crate::app::*` 边界收口（缺口 2：`view`/`ui`/`helix_*` 等共享工具是否统一经工具接口调用）并跑最终验收。

## 4. 风险与回滚

- **借用冲突**：`viewer_body` 原本依赖 `&mut App` 一次性取用任意字段；拆成 `TextViewFrame` 时同一帧可能需要同时可变借用 `tabs[index]` 与 `state[index]`，但这两个容器同属 `App`。对策：先在一个临时提交里把 `tabs`/`state` 的取用点列清楚，必要时引入按标签拆分的结构体或先拆只读部分（只读绘制的输入全是拷贝，可先完成只读路径的迁移作为借出方案验证）。若拆分发现需要重建整个标签存储，单独定义"标签存储重组"任务，不与本设计混在一次提交。
- **副作用次序**：模型建立、wrap 缓存、折叠同步、按键发布、多光标发布、完成状态推进有先后依赖；迁移时必须保持调用次序，并用现有 `viewer_*`/`plain/*` 测试钉住。至少补一条"同一帧输入后模型与 fold/多光标状态"回归测试。
- **兼容层风险**：阶段 A 结束时不能留下 `host.plain_text_body` 的薄包装，否则就是双轨。回滚策略：每个阶段独立提交，失败时只回滚该阶段提交并把经验写回本文件；不以"保留旧入口方便后续"作为回滚方式。
- **行为回归面大**：纯文本视图是核心路径，任何改动都要跑完整 `cargo fmt`/`clippy --all-targets --locked -- -D warnings`/`cargo test --locked`（当前基线 1873 单元 + 9 集成，2 ignored），并做真实 GUI 冒烟（打开、输入、只读、大文件、切换配置）。

## 5. 本轮立即可做的下一步

1. 阶段 A 已完成（`237194f`）：`TextView` 工具与 `BodyEnv`/`TextView::show` 落地，`Host::plain_text_body` 与 `configure/plain/body.rs` 已删除。
2. 阶段 B 已完成（`9104beb`）：`ConfForm`/`ConfFormFrame`/`FormIntent`/`ConfFormOutcome` 工具落地于 `configure/dispatch/conf_form.rs`，`SettingsRender::body` 直接调用表单工具；`Host::settings_body` 与 `App::settings_page` 正文入口已删除，外壳改为 `take_conf_form`/`restore_conf_form` 并保留 `app.settings_page` 字段与 `SettingsPage` 别名；`settings_escape.rs` 删除，Escape 处理归工具并经 `FormIntent::Close` 返回。质量门 1888 单元 + 9 集成全绿，clippy 零警告；真实 GUI 冒烟（设置页显示 + 切换 wrap 出“未保存” + 不保存后磁盘不变）通过。
3. 剩余阶段 C：完成最终 GUI 复验（保存/取消/恢复默认、Escape 分层、目录收起、Markdown 链接/图片对话框、CSV/JSON/图片等页面切换与实例释放可观测行为）；继续 `configure -> crate::app::*` 边界收口（`conf_form.rs` 现在复用 `app::ui::settings_*` 的纯绘制/状态助手，`Doc` 作为共享编辑工具可接受；其余 37 个非测试源文件待逐项评估）并跑最终验收。最终验收通过前 `final-acceptance` 保持 active。

**进展（2026-12-30）**：已完成五块可编译切片——第一块把 `viewer_body` 中“建立/复用文本模型（只读映射或可写 rope）、在干净时拍快照、恢复交接光标与折叠”迁入 `src/configure/plain/model.rs` 的 `prepare_model(state, text, path, read_only)`，把编辑后的 dirty/generation/fold/syntax/wrap 维护迁入同文件的 `note_edit(state, crlf, rows_before, &mut next_gen)`；`body.rs` 只调用它们再借用模型绘制；`model_tests.rs` 4 条测试。第二块把映射换行索引的后台批处理推进迁入 `src/configure/plain/wrap_tail.rs` 的 `advance(state, wrap_on)`（启动/排空/释放 wrap 工作者），`body.rs` 只调用它，`wrap_tail_tests.rs` 3 条测试（夹具文件名改为含原子序号，避免并行测试互删临时文件）。第三块把 `view` 返回后的落账迁入 `src/configure/plain/frame.rs` 的 `settle(ui, state, path, crlf, rows_before, next_gen, outcome)`：快照记录、无障碍文档节点、`wrap_phase`、折叠点击、`note_edit`、offset/x_offset 写回、长行时清空 `wrap_cache`，并返回仅外壳能执行的 `Settled { menu, long_row, caret_anchor, pointer_hover }`；`frame_tests.rs` 2 条测试。第四块把 `view` 之前的准备迁入同一文件的 `begin(ui, state, FrameStart)`：叠加层登记、模型建立、wrap 工作者推进、主题切换时清空已排版行、按键表发布、待显示字节落点（先经 helix 解释器，失败则移动缓冲并清 `followed_caret`）、多光标登记与补全让位，返回编辑前行数；`FrameStart` 打包外壳传入的文本、路径、只读、换行、按键模式、可编辑、叠加层与补全状态；`frame_tests.rs` 增至 3 条测试。第五块把 `ViewSettings` 组装迁入 `src/app/view/viewer_input/viewer_settings.rs` 的 `ViewInputs` + `ViewSettings::assemble(&mut TabView, ViewInputs)`：`body.rs` 只读取外壳输入、构造 `ViewInputs`，再与借出的编辑模型一起调用 `view(...)`；`viewer_settings_tests.rs` 3 条测试。全量质量门 1886 单元 + 9 集成全绿（2 ignored），clippy 零警告。`Host::plain_text_body` / `settings_body` 尚未移除。`body.rs` 中仍留在 `impl App` 的部分：LSP 标记获取与 `set_semantic`、构造 `ViewInputs` 并调用 `view(...)`、锚点/悬停写回、右键菜单动作 `self.apply(action)`、长行回退/提示与 `self.notice_error`、overlays 绘制。

**阶段 A 收尾（2026-12-30，`237194f`）**：新增 `src/configure/plain/text_view.rs` 的 `TextView`（`TextViewFlags`/`TextViewOutcome`；`show` 内部组合 `frame::show` 与二进制正文选择），`ViewInputs`/`ViewSettings` 及 `TextPaint` 归视图工具；`Render::body` 改接 `BodyEnv { host, text }` 并新增 `wants_text_body`，`PlainRender`/`MarkdownRender` 不再回调外壳，`SettingsRender` 暂经 `env.host.settings_body` 在阶段 B 迁移。`src/app/view/render/body_dispatch.rs` 承担 `take_text_view`/`restore_text_view`/`finish_text_body` 与 `#[cfg(test)] viewer_body`，`src/configure/plain/body.rs`、`Host::plain_text_body` 已删除。质量门：1887 单元 + 9 集成全绿（2 ignored），fmt/clippy 零警告；真实 GUI 冒烟（隔离 profile，已清理）：smoke.md 以 Markdown 打开、切“默认”为纯文本、键入 z 出现未保存与 23 B、不保存关闭后磁盘仍 22 B；prefs.conf 以“设置”打开，window/font_size/wrap 表单正常。剩余：阶段 B（`Host::settings_body`/`App::settings_page` → ConfForm/FormIntent）、阶段 C（架构扫描测试、GUI 复验、边界收口与最终验收）。

在阶段 C 与最终验收完成前，`final-acceptance` 保持 active（未通过）。
