# CPUI 迁移计划：就地重写 silens

状态：方法再次纠正后执行中（2027-01-03）。目标：把 silens 的全部界面换成 CPUI 0.5.0，
保留 silens 的框架、功能与可验证逻辑；`eframe`、`egui`、`egui_extras`、`egui-winit`、
`winit`、`softbuffer` 与自带的 egui 呈现后端全部移除。

## 硬约束（用户明确要求，2027-01-03）

1. **不做任何非 silens 的 CPUI 成品**：不存在独立的 CPUI 编辑器、示范壳、精简窗口或旁路入口；
   所有 CPUI 代码都在 silens 原有模块、原有 trait、原有帧顺序与原有配置注册表内。
2. **不保留旧依赖**：egui/eframe 等旧 UI 依赖从 `Cargo.toml` 删除，Cargo feature 双轨取消；
   旧代码在改写时删除或替换，不用 `cfg` 长期并存。
3. **不另起新炉灶**：不在 `src/` 下新增一套平行 UI 框架；`Render`、`RenderConfigure`、
   `Host`、`Command`、`App` 帧管线都在原文件里改类型、改实现。
4. **允许长期编译不过，但逻辑必须可验证**：迁移期间树可能长期红；纯逻辑与可保留的测试不放宽。
   只有确实尚未适配的功能才允许暂时不可用，且必须是显式、可见的（不得静默假装正常）。
5. **不拿 CPUI 瞎写**：每处重写对齐被替换的 egui 行为；组件替换若改变视觉、交互或键位，
   先登记到 `docs/cpui-component-suggestions.md` 并征求用户同意。

## 冻结的参考版本

- Git tag：`egui-reference` → `8822fbb`（egui 默认可用的最后一个版本）。
- 可执行文件：`D:\CS\Rust\silens-egui-reference.exe`（release 构建，20,337,152 字节）。
- 用途：只作行为与视觉对照；主工作树不再包含 egui 前端。

## 就地迁移顺序

1. **切断旧栈（本轮已做）**：`Cargo.toml` 移除 eframe/egui/egui_extras/egui-winit/winit/
   softbuffer/hdrshot-egui-backend 与 `[patch.crates-io]`；`cpui = "=0.5.0"` 成为唯一 UI 依赖，
   删除 `[features] cpui`；删除 `vendor/epaint` 与 `vendor/hdrshot-egui-backend`；删除双轨契约
   `configure/dispatch/cpui.rs`、`configure/json/cpui.rs`、`configure/json/cpui_tests.rs`、
   `theme/cpui_palette.rs` 以及 `cpui_render` 钩子。
2. **在原文件内换类型与契约**：
   - `theme/`：`Palette` 从 `egui::Color32` 改为 CPUI 颜色，主题包/主题目录随之改写。
   - `configure/input/`：删除 `egui_bridge.rs`；`input_facts.rs` 直接消费 `cpui::Input`，
     `cpui_bridge.rs` 的采集逻辑并入 `input_facts`（原 `Backend::Egui` 删除）。
   - `configure/dispatch/traits.rs`、`view.rs`：`Render` 的 `ui: &mut egui::Ui`、
     `overlays: &egui::Context`、`View` 的 egui 几何/绘制字段改为 CPUI 类型或中性几何；
     `Host`、`Command`、`RenderConfigure` 同步改。配置注册表八项与分发方式不变。
   - `app/` 帧管线：`egui::Context` 换成 CPUI 帧上下文/`Ui`，`App` 实现 `cpui::App`；
     `app/ui/`、`app/view/` 及 `Host` 实现就地重写。
3. **逐配置重写正文**（在各自现有 `configure/*` 文件内）：默认文本（含编辑、选择、光标、
   滚动、补全）、JSON、Markdown、CSV、SVG、图片、设置、十六进制。统一走
   `RenderConfigure::render`，不新增并行渲染器 trait。
4. **外壳与浮层**：标签条、主菜单、配置胶囊、侧栏/大纲、状态行、未保存确认、通知、右键菜单、
   设置面板、字体面板、LSP 悬停/补全/诊断浮窗，逐一按原版行为迁移。
5. **清理与验收**：`cargo tree` 中不再有 egui/eframe/egui_extras/egui-winit/hdrshot/epaint
   （`winit`/`softbuffer` 若作为 `cpui` 的传递依赖存在则允许，但 silens 不得直接依赖）；`fmt`、
   `clippy --all-targets -- -D warnings`、`cargo test`；用真实窗口对照参考 exe 冒烟
   （打开、编辑、中文输入、复制粘贴、主题、八类视图、LSP）；更新 `docs/memory.md` 实测。

## 当前进展（2027-01-03 00:52）

- 已完成参考冻结与步骤 1 的依赖/双轨文件删除，提交 `4de00c8`（分支 `cpui-inplace`，`main`
  仍停在参考 `8822fbb`）。`cargo check` 在依赖切断后为 2231 个错误，全部来自尚未改写的
  egui 调用点，属于预期的红树阶段。
- 步骤 2 已开始：`src/theme/` 全部改用 `cpui::Color`（`Palette`、主题包、字段表、可读性、
  表面层级、亮度、tailless 测试同步改写），`Palette::cpui_theme()` 从当前调色板生成 CPUI
  `Theme`；`use_theme`/`use_choice` 不再收 `egui::Context`，删除了 egui 的 `apply(ctx)` 与
  egui `Frame` 构建器（`floating`/`chip`/`paint_surface`/`paint_chip`）。
- `src/configure/input/`：删除 `egui_bridge.rs`；`input_facts.rs` 直接消费 `cpui::Input`
  （经同目录 `cpui_bridge.rs` 的 `CpuiInputCapture`，不再有 `Backend::Egui`）；
  删除 `input_facts_backend.rs`；`input_facts_claims.rs` 只在保留快照上认领并排队复制文本，
  由 CPUI 壳调用 `Ui::copy_text` 转发。
- 已改写文件通过 `rustfmt --edition 2024` 语法校验；整树仍红，尚未恢复 `cargo check` 通过。
- 分发契约开始原地改型：`Render::draw/document_tools/overlays` 改收 `&mut cpui::Ui<'_>`，
  `take_chords` 去掉 egui 上下文，`byte_at` 改收中性 `Point`；`View::font` 改 `cpui::Font`；
  `Host::paste/fold` 去掉 egui 上下文，由 `App` 既有 `paste_from_clipboard`/`fold_op` 直接应答；
  `typography::Family` 改为映射 `FontKind`（等宽=Mono、无衬线=Ui、衬线=Custom(0)、
  自定义=Custom(1)，后两个字体栈待启动时注册）；`render_body` 改收 `&mut cpui::Ui<'_>`。
  八类配置正文与 `app/ui` 仍待逐一改写。
- 配置正文开始原地改写：`rendering/zoom_row.rs`（图片/SVG 缩放行，改 `ui.row().pl().gap()` +
  `text/button` 与 `.tooltip()`）与 `rendering/centred.rs`（居中块布局，改
  `ui.column().w_fill().items_center()` + 定宽 `.w(width).h_fill()` 内列）已改为 CPUI，
  `cargo check` 对这两个文件无报错；`fit/left` 纯函数测试保留。
- `rendering/scroll_look.rs` 去 egui：`Look::update` 改收中性 `InputFacts` 与 `cpui::Rect`，
  指针位置来自已捕获的输入快照（不再自行抓 egui 上下文）；判定函数与测试改用中性 `Point`。
  全树仅 `scroll_rail.rs` 调用它，该文件迁 CPUI 时一并改传入快照。

## 失败模式与回滚

- 长期红树导致无法用测试回归 → 每个模块改写时先保证纯逻辑函数与不依赖 egui 类型的测试
  可运行；核心模型（`text`、`doc_model`、`folds`、`settings`、`i18n`、`lsp` 逻辑）不重写。
- 框架接不通或行为漂移 → 以 `egui-reference`（8822fbb）与参考 exe 对照，按原文件回退。
- CPUI 能力缺口（自绘文本、IME、剪贴板、字体、无障碍）→ 在对应配置/壳层的 CPUI 实现内
  用 `cpui` 的 canvas/painter 补足并登记；不引入第二套 UI 框架。
- 回滚：`git tag egui-reference` 与 `D:\CS\Rust\silens-egui-reference.exe` 是完整参考。

## 测试策略

- 保留并迁移既有约 2000 个测试；纯逻辑测试随模块改写修订类型，不删除断言。
- CPUI 帧级测试使用 `cpui` 无头帧；真实窗口冒烟对照参考 exe。
- 一切未适配功能必须明确暴露为不可用（显式提示），不得以空实现伪装通过。
