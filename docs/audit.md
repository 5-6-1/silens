# 审查：性能口、架构口、同一信息的多个来源、隐含前提

日期 2026-12-10。基线 `0660fce`；工作树干净。三份审计（view / edit / markdown）与本文的结论合并在这里。

**每一行都标了可信度**，三种：

- **[读码]** 我逐行读过这段代码，路径与行号是当前的。
- **[实测]** 本机跑出来的数字，附复现命令。
- **[推断]** 没实测。给了验证方式，别当结论用。

复现性能数字：`JUST_OPEN_BENCH=1 ./target/release/just-open.exe`（headless，不开窗口，`src/app/control/bench.rs:41`）。

---

## 一、性能口

按「每帧成本 × 每帧次数」排。窗口不重绘时不跑绘制路径，下面的「每帧」都指**有重绘的帧**（滚动、打字、鼠标移动）。

### 1.1 只读文档每帧被整篇复制一次 [读码，成本按 bench 推算]

`src/app/view/render/renderer.rs:16`

```rust
.map(|doc| doc.text().into_owned())
```

`doc.text()`（`src/app/edit/doc.rs:66-73`）对 `Body::Mapped` 是
`String::from_utf8_lossy(&mapped.slice(0, mapped.len())).into_owned()`——整篇 mmap 走一遍解码再拷一份。
只读大文件（≥32 MiB 走 `READ_ONLY_CONFIG`，`src/main.rs:39`）每帧都付这一笔；`bench` 的「whole file ms」列给了量级：
1 MB 中文 579 ms、4 MB 代码 2540 ms、16 MB 长行 5958 ms **[实测]**——那是每次整篇处理的代价，不是每帧该付的。

顺带 `:29`：`self.config_values.get(config).cloned()` 每帧克隆整张参数表（小，但同属"每帧重建只读数据"）。

**修法**：`render_body` 只在该标签的文档版本变了时取一次 `String`，用 `Arc<str>`/版本号作键缓存到 `state`。
判据用一个单调递增的 `revision`（编辑/换缓冲时 +1），不要再用「长度变化」。

### 1.2 `view_snapshot::capture` 无开关，每帧为每可见行造一份 String [读码]

**修订（2026-12-10）：降级为「不做」。** 两条理由都有代码依据：（一）开关没有可靠的判据——`src/control.rs:128 fn start()` 在**每次启动**都 `bind` 一个本地端口（`src/main.rs:190`），`--cmd` 只是连到同一个交互实例的客户端（`src/control.rs:191-202`），所以「没有客户端就不 capture」会让第一次 `view` 拿到空快照；（二）量级不对——成本是每可见行一个小 `String`（几十字节）加一次 `chars().count()`，相对 1.9–4.0 ms 的帧是噪声（几十 µs），不是报告里说的「与绘制同阶」。为几十 µs 引入一个会破坏 `--cmd view` 的开关，不划算。

`src/app/view/viewer.rs:287` 无条件调用；`src/app/view/view_snapshot.rs:117-119`

```rust
let text = doc.line_text(line);
let text = text.strip_suffix('\n').unwrap_or(&text).to_owned();
let width = text.chars().count();
```

这个快照只服务 `--cmd view`（脚本读屏）。普通阅读时每帧为几十行各造一个 `String`、各数一遍字符，全部丢掉。
40 行的绘制整体是 1.9–4.0 ms **[实测]**，其中这一项没有被单独称过，但它与绘制同阶。

**修法**：`App` 上放一个 `snapshot_wanted: bool`，只在 `--cmd view` 或调试开关为真时置位；不置位就整段跳过。
收益：阅读时这一整块为零，脚本行为不变。

### 1.3 Markdown 页每帧整篇复制两次、可能三次 [读码]

`src/configure/markdown/source_text.rs:17` → `view.source.map(str::to_owned)`（第 1 次全文）
`src/configure/markdown/mod.rs:132` → `let blocks_of = markdown.clone();`（第 2 次全文）
`src/configure/markdown/mod.rs:136` → `resolve_relative_targets(&markdown, directory)`（命中相对图片时重建第 3 份）

同函数里 `:130` 的 `page_text` 与 `:141` 的 `outline(&markdown)` 也每帧走全文找标题。
在 842 KB 的 Markdown 上，会话内实测过 `[markdown] draw=440.0 ms runs=60000` 逐帧一致 **[实测，环境相关]**；
探针是现成的 `src/configure/markdown/page_frame.rs:16`（`ms > 8.0 && JUST_OPEN_TIMING` 才打印），复现：`JUST_OPEN_TIMING=1` 打开该文件滚动。

**修法**：`blocks_of` 与 `markdown` 合并为一份 `Arc<str>`；`resolve_relative_targets` 只在文档含 `](` 且目录存在时做，并把结果按 `(revision, directory)` 缓存；`outline` 按 `revision` 缓存（它现在每帧全扫）。

### 1.4 每次脏判定，只读文档做一次同步全文哈希 [读码]

`src/app/edit/dirty.rs:18-27` → `doc.spawn_hash()`；`src/app/edit/doc.rs:75-80` 对 `Mapped` 返回
`Job::ready("hash", self.hash())`，即**同步**在 UI 线程上把整篇哈希一遍。
调用点四个，都是用户动作而不是每帧：`src/app/ui/status.rs:60`（切 CRLF）、`src/app/ui/actions.rs:327`（undo）、
`src/app/ui/tab_keys.rs:98`、`src/app/edit/save.rs:255`。保存路径另有一次整篇 `text_hash`（`src/app/edit/save.rs:109`）与一次
`Snapshot::of` 全文哈希（`:208`）。

正确性上没问题（Mapped 不可编辑 ⇒ 内容不会变），但这笔钱**完全可以不花**：Mapped 的长度与内容在缓冲里是常量。

**修法**：`recompute_dirty` 开头 `if doc.mapped_arc().is_some() { /* 沿用上次 saved */ return; }`；`Doc::mapped_arc` 已存在（`src/app/edit/doc.rs:50`），只是没人用。

### 1.5 行 ↔ 视觉行解析，二分里套一层 fold 循环 [读码]

`src/app/find/mapping.rs:55-75` 的 `resolve` 每探测一次调 `visible_chunks_before` → `hidden_chunks_before`（`:112-124`），
后者遍历**所有** fold 区间。于是每个可见行每帧的代价是 `O(log rows × folds)`（`src/app/view/viewer_rows.rs:88` 每行调一次）。
折叠多、文件大时，fold 数是乘数。

**修法**：把每个 fold 隐藏的 chunk 数预计算成前缀和（fold 集合只在折叠/展开时变），让 `hidden_chunks_before` 变 `O(log folds)` 或 `O(1)`。

### 1.6 同一行文本被反复切出（多份实现） [读码]

同一件事——"取某行的第 a..b 个字符"——在至少四处各写一遍：`viewer_rows.rs:161-168` 的 `row_text.chars().skip().take().collect()`、
`viewer_rows.rs` 的 `slice_job`（`:275` 用两次 `char_indices().nth`）、`view_snapshot.rs:117-119`、`plain/apply.rs` 的列定位。
其中 `char_indices().nth(n)` 是 O(n)，被放在每帧每行的路径上。

**修法**：一个 `pub(crate) fn window(text: &str, from: usize, to: usize) -> &str`（char 下标 → 字节区间，走一次 `char_indices` 或利用已知的行首字节表），四处共用。这也是下面「二、可缩减」里的 A2。

### 1.7 每帧多次读环境变量 [读码]

`src/main.rs:254-258` 的 `timing()` 每次调用都 `env::var_os`，而它在打开路径与首帧被调用多次；`viewer_debug` 等同类。
`getenv` 不贵，但它出现在每帧路径上就不该每帧做。

**修法**：启动时读一次存进 `OnceLock<Flags>`。

### 1.8 主题/调色板每次取用走一次锁 [读码]

`src/theme/theme_packs.rs:226` `read(&SNAPSHOT)`、`:222` `read(&ACTIVE)`；`theme::active()` 在渲染路径上被多个模块各调一次。
返回的是 `&'static Palette`，所以锁只为一件事：换主题时替换指针。每帧每处取一次锁，属于"可以但没有理由"。
**修法**：换主题时把指针写进一个 `AtomicPtr`/`OnceLock` 的 `&'static`，读端零锁。**[推断]** 单次锁开销约几十 ns，收益小；列在这里是因为它一处改动、全局受益。

### 1.9 Hex 页与大文件：已知但已被窗口化 [读码]

`load_text_window` + `WINDOW_BYTES = 64 KB`（`src/app/control/`）与 `wrap_map` 的 `INDEX_BUDGET`/`LINE_CAP` 已在。
这两条不是缺口，记在这里是为了防止后来人重复"优化"——它们已经被优化过（`docs/bench-baseline.md`）。

---

## 二、架构口：让代码量可观缩减的替代结构

每一节：现在的形态 → 替代形态 → 预计净变化 → 风险与守卫。行数是估计，**不含测试**。

### 2.1 五份平行的几何结构 → 一份（净 −150 ~ −200 行）

同一组十几个字段写了五遍：`src/app/view/viewer_hit.rs:17 Canvas`、`src/app/view/viewer_input_frame.rs:14 Geometry`、
`src/app/view/viewer_caret.rs:10 Caret` + `:44 Follow`、`src/app/view/viewer_rows.rs:28 Rows`、`src/configure/plain/apply.rs:17 Frame`；
而 `src/app/view/text_util.rs:161` 又把 `geometry::{Place,row_y,visible_rows}` 二次导出，同一函数两条路径。

**替代**：一个 `struct Geometry { clip, gutter, row_h, first, last, offset, x_offset, top_pad, … }` 加少量方法；
`Frame`/`Rows` 变成它的别名或薄包装。**风险**：`src/limits_tests.rs:11` 的行数预算会因为合并而重新计算（这是好事）。
**守卫**：合并后 `cargo test` 的 1439 条二进制测试必须全绿——它们覆盖了 caret、选择、命中、滚动。

**已做**（`a7aeb0e`）：`Canvas` 成为唯一的一份——`Geometry`、`Caret`（含 `Follow`）删除，`Canvas` 补 `last`，一帧内先为输入建一次、输入落地后再建一次，指针、行、光标、标签、命中全读它；`hscroll` 的参数从 `Follow` 结构降成一个 `max_x`。净 −57 行（+64/−121），8 lib + 1423 bin 全绿。**顺带发现并修掉**：`Canvas.long` 从未赋值，超长行上的点击一直按第 0 列量；现在构建后写入。剩下的 `Rows` 是「借用束」（`ui`/`painter`/`doc`/`settings`），不是第二份几何，故保留。

### 2.2 三张 wide 表 / 三份 em 宽度常数 → 一份（净 −60 ~ −90 行）

`src/app/view/wrap.rs:42 is_wide`（`0x2E80..=0xA4CF` 一整段）与 `src/app/view/visual_width.rs:26 wide`（拆成多段且含 `0x2329..=0x232A`）
**是不同的表**；再加 `0.6` em 字宽常数出现在 `text_util.rs`、`viewer_xscroll.rs`、`wrap.rs`、`plain/apply.rs`，而 `viewer_hit.rs` 用 `0.5`。

**替代**：`src/app/view/width.rs`：一个 `wide(ch) -> u8`（0/1/2 单元格）与一个 `advance(font, em) -> f32`，
所有 em 估算与 wide 判定只从这两处来。**风险**：`0.5` 与 `0.6` 的差别会影响命中判定与滚动上限——必须选一个并写测试钉住。

### 2.3 死抽象（净 −60 行，零风险）

`src/configure/edit.rs:73 fn tools()`、`:77 fn strip()` 全工程**零实现、零调用**（`grep "\.tools()\|\.strip()" src/` 无命中），
配套的 `Tool`（`:16`）、`StripPiece`（`:24`）两个类型从无构造，`src/configure/mod.rs` 仍在导出它们。
同文件 `RenderConfigure::pos_of`（`src/configure/mod.rs:197`）文档自陈「No caller yet」。

**替代**：删。**收益**：直接缓解 350 行预算（`src/limits_tests.rs:11`），而这份预算正是下面 2.5 里重复形态的成因。

### 2.4 后缀/类型事实四份 → 一份（净 −40 行，消除一类漂移）

**修订（2026-12-10）：已做图片这一族。** `src/types/picture.rs::SUFFIXES` 成为唯一声明点，`src/configure/image.rs` 的 `suit()` 与 `src/types/kind.rs` 的二进制判定都读它；`csv` 那一支只补了 `.tab`（它本就是 csv 的既有成员，只是 `kind` 不认）。`icns`/`avif`/`heic` 仍留在 `kind` 的二进制组而**不进** `picture::SUFFIXES`，因为 `image` 的 features 里没有它们的解码器——「是二进制」与「能当图片显示」本来就是两件事，现在两处都不再声称对方。

见第三节 3.1。**替代**：`Identity::suit()` 是唯一声明点（`src/configure/mod.rs:213-222` 的默认 `admits` 已经这么用）；
`src/types/kind.rs` 的 Text/Binary 分组由它派生（或反过来，让 kind 成为唯一表、suit 从 kind 过滤）；
`src/text/syntax_packs.rs:103` 的 `covers` 也读同一张表。

### 2.5 `limits_tests` 的 350 行预算 → 按职责拆分文件，而不是把预算抬高

`src/limits_tests.rs:11 BUDGET = 350` 逼出了"因为超了就再拆一个文件"的形态（`src/configure/mod.rs` 就顶在 350）。
预算本身没错，错在它是对**文件**的约束而不是对**职责**的约束。**替代**：把 `configure/mod.rs` 按 `Identity`/`Render`/`Edit`/`Host` 四个 trait 拆成四个文件，
预算按"一个文件一个职责"重设；这比删 200 行更能止血。

### 2.6 `view` ↔ `configure` 双向依赖（`view`→`configure` 34 处、`configure`→`view` 22 处）

`src/configure/plain/apply.rs:56 fn place() -> crate::app::view::text_util::Place`、`:190 viewer_metrics::width`、
`src/configure/plain/input.rs:5 pub(crate) use crate::app::view::viewer_hit::Canvas`——两个模块互为底层。
**替代**：把纯几何/度量（`text_util`、`viewer_metrics`、`viewer_hit::Canvas`、`width`）抽到 `src/geometry/`，
谁都不依赖谁。**这是 2.1 的前置条件**：不先抽出去，合并几何结构只会把循环拉得更紧。

---

## 三、同一信息的多个来源

判定标准：同一个事实有两处及以上各自维护，且存在一组输入让它们给出**不同**结果。

### 3.1 一个后缀算不算"图片"——四张表，已分歧 [读码]

**修订（2026-12-10）：已修（漂移反例 `.jpe` 已消失）。** 现在的单一来源是 `src/types/picture.rs::SUFFIXES`（`png jpg jpeg jpe gif webp bmp ico tif tiff`）：`kind` 在分派前先按它返回 `Binary`，`image` 配置的 `suit()` 直接返回它。交叉测试：`src/configure/image.rs::every_suffix_in_the_shared_list_is_admitted_and_binary`（逐项断言 `suit()` 里每个后缀既被配置接受、又被 `kind` 判为 `Binary`）与 `a_jpe_file_opens_as_a_picture`（具名回归）。`x.tab` 的反例也已消除（`kind` 现在认 `tab`）。
另有一层是路由之外的：`egui_extras` 按后缀决定能不能解码，`image` 的表里没有 `jpe`，所以只改路由会让 `.jpe` 落到图片页却画红三角。`ImageRender::loader_uri` 现对这类后缀改走 `bytes://<名>.jpg` + `ctx.include_bytes`，解码器仍是同一个 JPEG 解码器。

| 来源 | 位置 | 内容 |
|---|---|---|
| A 类型表 | `src/types/kind.rs:99-103` | `png jpg jpeg **jpe** gif bmp ico **icns** webp **avif heic heif** tif tiff jxr psd xcf …` 全判 `Binary` |
| B 图片配置 | `src/configure/image.rs:22` | `png jpg jpeg gif webp bmp ico tif tiff`（**无** jpe/icns/avif/heic） |
| C csv 配置 | `src/configure/csv.rs:63` | `csv tsv **tab** psv` |
| D 语法包 | `src/text/syntax_packs.rs:103` | 从语法包文件读第四份 |

**漂移反例**（可复现）：`x.jpe`、`x.icns` → A 说是二进制图片，B 不认识 → `startup.rs:60-85` 的
`CONFIGURES.iter().position(|c| c.admits(..))` 落空 → 落到 `PLAIN_CONFIG`/`READ_ONLY_CONFIG`，于是**一张真图片被当只读文本页打开**。
反向：`x.tab` → C 认它，A 的表里**没有** `tab`（`grep '"tab"' src/types/kind.rs` 无命中）→ `Kind::from` 返回 `Unknown` 再按内容嗅探，
行为取决于文件内容而不取决于名字。

**全仓没有任何测试交叉校验这三张表**（`grep -rn "SUFFIXES" src/` 只命中定义处）。
**权威应是**：`Identity::suit()`；`kind.rs` 的 Text/Binary 分类与 `image.rs` 的 `SUFFIXES` 从它派生，并加一条测试：对每个 `suit()` 后缀，
`Kind::from` 不得与其配置的 `admits` 冲突。

### 3.2 字号默认值 13.0 写在五个地方 [读码]

`src/configure/markdown/mod.rs:124`（`unwrap_or(13.0)`）、`src/configure/hex.rs`、`src/configure/json.rs`、`src/configure/csv/draw.rs`、
以及 `src/configure/typography.rs` 的 `Parameter` 默认值（真来源）与 `src/app/view/render.rs` 的 `active_value`（读来源）。
**漂移条件**：把 `typography.rs` 的默认改成 14，上面四个 `unwrap_or` 仍是 13——页面在"配置没给 size"时按 13 画，而其余按 14。
**权威**：`render.rs:active_value("size")`；四处改成调它，不再各自 `unwrap_or`。

**修订（2026-12-10，提交 `dc19b28`）**：已落地。`src/configure/typography.rs` 新增 `SIZE_DEFAULT` / `SIZE_MIN` / `SIZE_MAX`，
`src/settings/settings.rs` 的默认值、`typography_parameters()` 的默认与范围、视图浮窗 `字号` 步进器的范围、
`appearance::set_body_size` 的 clamp、`src/configure/hex.rs` 与 `src/configure/json.rs` 的 `unwrap_or` 与基准比例全部改读这三者，
`the_size_parameter_and_the_settings_default_are_one_number` 钉住参数与设置默认相等。同一次提交还收掉两处同源：
一、**`App.font_file` 删除**（它手工镜像 `Settings.font_file`，`src/app/edit/documents.rs` 的 `persist()` 再拷回一次），字体现在只存 `Settings.font_file`，`appearance` 各处直接读它；`chosen_face()` 保留，因为 `src/software_shell.rs:50` 与 `src/text/renderer.rs:139` 在 `App` 之前就要装字体，那是启动时唯一的一次读盘而不是第二份状态。
二、**字体字样表与菜单行的行高/沟槽轴**改读 `src/app/ui/menu_row.rs` 的 `ROW_H`（26）与 `GUTTER_X`（`TEXT_INSET + SLOT/2` = 14），像素未变。**未做**：字样表的文字缩进 26 比菜单标签的 24 多 2 px 是刻意的（15 pt 字样要离沟槽更远才不会挤到对勾），合并会移动像素，因此保留并在 `family_row` 里写明理由。

### 3.3 「一个字符多宽」三个常数 [读码]

`0.6`（`text_util.rs`、`viewer_xscroll.rs`、`wrap.rs`、`plain/apply.rs`）与 `0.5`（`viewer_hit.rs`）。
**漂移条件**：窄字体（半角）下 0.5 与 0.6 相差 20%，落在光标的水平位置上就是几像素的错位——正是本会话修过的"光标不贴合字体"那类问题。
**权威**：`viewer_metrics` 实测的 advance；估算只允许在"未排版"时用，且常数只能有一个。

### 3.4 文档字节的「真相」在两个地方各建一次 [读码]

编辑侧 `src/app/control/files.rs:120-125` `state.edit.saved = Snapshot::of(&created.text(), crlf)`；
渲染侧 `src/app/view/buffer_seed.rs:11-43 ensure_buffer` 又 `Doc::load(path)` / `Doc::new(loaded)` 之后
`:40 state.edit.saved = Snapshot::of(&created.text(), crlf)`。两处同构、各自建立缓冲与基线。
**漂移条件**：一侧用 BOM 剥离后的文本建快照、另一侧用原始字节，会让"未修改"判定在同一次打开里翻面。
**权威**：`ensure_buffer` 一处；`files.rs` 调它。

**已做**（`bbc2d66`）：`src/app/edit/buffer.rs` 的 `build(path, loaded, crlf)` 是唯一构造——文件读成整篇 rope、无文件保留载入文本、基线一律 `Snapshot::of(&doc.text(), crlf)`；`ensure_buffer` 与 `files.rs` 都调它。还没有 buffer 的标签（大文件）用同文件的 `window_baseline()`，注释写明它是临时的、`ensure_buffer` 会用整篇替换，于是"窗口基线"与"整篇基线"的差别变成一处显式的、有名有姓的两个函数，而不是两份各写一遍的代码。`src/app/edit/buffer_tests.rs` 四条钉住。

### 3.5 光标/选区在 `Doc` 与 `App` 各有一份读法 [读码]

`src/app/edit/doc.rs` 持有 `caret/selection`；而 `src/app/view/view_snapshot.rs:100-110` 又用
`helix_state::buffer_caret(doc)` 重算一遍"主光标"。**漂移条件**： helix 模式下 `doc.caret()` 与 `buffer_caret(doc)` 不同步的任何时刻，快照与绘制会指向两个位置。
**权威**：`doc.caret()`；`buffer_caret` 只允许读它。

### 3.6 脏状态有三个入口各自重算 [读码]（已统一为 `note_edit_changed`）

`status.rs:60`、`actions.rs:327`、`tab_keys.rs:98`、`save.rs:255`。不是错，但"何时重算"这个知识有四份；
新增一种修改（比如未来的"外部文件变更")很容易漏一个。**权威**：一个 `App::note_edit_changed(reason)` 统一入口。

---

## 四、隐含前提：证明或反例

每条先写"代码默认它成立"，再给证据。**反例优先**——能举出反例的，就是当前的 bug 或潜在 bug。

| # | 前提 | 判定 | 证据 |
|---|---|---|---|
| 1 | 只读（Mapped）文档的内容不会变，所以可以安全地按长度判断"是否修改" | **成立但被误用** | `Mapped` 的 `insert/backspace` 是静默 no-op（`src/app/edit/doc.rs:122-138`），长度恒定 ⇒ `dirty.rs:18` 的 `len == saved.len` 恒真 ⇒ 每次脏判定都做全文哈希。结论正确、代价可省（见 1.4）。 |
| 2 | 缓存键用「长度 + 哈希」足够 | **反例存在** | `src/configure/markdown/blocks_cache.rs:33` 用 `(text.len(), digest(text))`——只喂了文本，**没喂**字体/字号。若将来块几何依赖字号，改字号会复用旧块。同目录 `src/app/view/viewer_cache.rs:27-29` 的注释记录了同类事故：只按 text 做键，换字体后复用旧 galley。 |
| 3 | 字节偏移可以直接当字符列用 | **反例存在** | 两个同名函数单位不同：`src/app/edit/editor_read.rs:58 Editor::line_col` 返回**字节**列（`offset_to_point` 的 column 是行内字节偏移），`src/app/edit/doc.rs:227 Doc::line_col` 返回**字符**列（注释：「the painter works in characters」）。`src/app/view/places.rs:222` 取的是字节那个，再装进按字符解释的 `Caret`；同一行含 CJK 时两者差 3 倍。CRLF/BOM 另有一次系统性偏移（`docs/invariants.md` 已记）。 |
| 4 | `clip_rect` 只裁绘制、不裁交互 | **反例，本会话已证** | 滚动条的拖动起初无效：`ui.interact` 的命中被裁到 `clip_rect`，条画出来了却抓不住。修法是临时 `set_clip_rect(clip.union(rect))`。egui 的 `Context::content_rect` 也参与，见 `src/configure/scroll_rail.rs`。 |
| 5 | 行高恒为 `1.5 × 字号` | **反例存在** | `src/app/view/text_util.rs:136` 硬编码 1.5；用户自选字体（`Custom`）的实际行高不同，`docs/` 里已记录过"换字体后行距不对"。 |
| 6 | 二分查找便宜 | **不完全成立** | `src/app/find/mapping.rs:55-75` 的二分每次探测走 `hidden_chunks_before`（`:112-124`）遍历所有 fold ⇒ `O(log rows × folds)`。fold 多时不再便宜（1.5）。 |
| 7 | `env::var_os` 便宜 | **成立，但不该在每帧** | `src/main.rs:254-258` 在打开与首帧多次调用；一次几十 ns，每帧多次仍属浪费（1.7）。 |
| 8 | `fs::write` 是原子替换 | **反例** | `src/app/edit/save.rs:120` 直接 `std::fs::write`；进程在写入中途死掉会留下截断的文件。`src/app/control/backup.rs:23` 的 `MAX_BYTES = 16 MiB` 之上根本不备份，雪上加霜。修法：写 tmp + `rename`。 |
| 9 | 哈希能代替比较（"内容相同 ⇔ 哈希相同"） | **成立（工程上）** | `text_hash` 是 FNV-1a（`src/app/edit/save.rs:109` 同族），非加密；碰撞概率对"判断自己刚写的文件"可忽略，但**不能**用于对外来文件判等。文档里已这么写。 |
| 10 | 「一个光标」= 一个 `usize` | **反例存在** | 多光标存在时"一个光标"不成立：`src/app/view/view_snapshot.rs:106-110` 要额外收集 `helix_run::others`，并把主光标与它们分开记。另外 `src/app/control/op_body.rs:27-29` 的 `snap(doc, at)` 承认外部来的字节偏移**可能落在字符中间**——一个 `usize` 不足以表达"能放光标的位置"。 |

### 4.1 复核（本轮逐条落地后）

| # | 复核结论 | 现在的位置 |
|---|---|---|
| 1 | **成立，且已按"代价可省"修掉**：映射体在脏判定里早退，不再整篇哈希 | `src/app/edit/dirty.rs:19-24`；测试 `a_mapped_body_is_never_unsaved_and_starts_no_hash` |
| 2 | **今天不成立（前提安全）**：`blocks_cache` 的键仍是 `(len, digest)`，但 `map::Block` 只装字节区间与 `kind`，不含任何像素几何——块的大小由每帧的 `flow` 按当帧宽度算，所以字体不进键不会复用错的块。若将来 Block 开始装宽度，必须同时把字体写进键 | `src/configure/markdown/blocks_cache.rs`、`src/configure/markdown/blocks.rs` |
| 3 | **核实为成立，并补了钉住**：`src/app/view/places.rs` 记的是 `Doc::line_col`（字符列），不是 `Editor` 的字节列——报告把两个同名函数看混了。新测试 `a_mapped_line_reports_character_columns_too` 钉住映射体也按字符算；同时修掉一个真实边角：行索引未就绪时 `line_start` 返回文件长度，列会算成 0，现在取 `min(index)` 保证切片合法 | `src/app/edit/doc_mapped.rs`（`line_col`/`index_of`，提交 `cd60c5f`） |
| 4 | **已证并已修**：`ui.interact` 的命中被 `clip_rect` 裁掉，滚动条画得出、抓不住；修法是临时并上条的矩形 | `src/configure/scroll_rail.rs`（`set_clip_rect(clip.union(rect))`） |
| 5 | **仍是反例，但不修**：行高 `1.5 × 字号` 是硬编码；按字体实测行高会改变所有页面的排版（行距、可见行数、点击落点），属于用户明确否决的「外观重排」 | `src/app/view/text_util.rs` 的 `row_height` |
| 6 | **已缓解**：折叠扫描从"每次探测全扫"改成"先 partition_point 定界"，并加了一张按行走一遍的对照测试 | `src/app/find/mapping.rs` 的 `hidden_chunks_before`；测试 `every_visual_line_agrees_with_a_row_by_row_walk` |
| 7 | **已修**：环境变量只在首帧读一次，存进 `OnceLock` | `src/main.rs` 的 `timing()` |
| 8 | **已修**：保存先写同目录临时名再 `rename`，崩溃只会留下旧文件或新文件；失败路径删掉临时名 | `src/app/edit/atomic.rs`；测试 `a_write_replaces_the_file_and_leaves_no_temporary_behind` |
| 9 | **成立（工程上）**：FNV-1a，只用于判定"是不是我刚写的那份"，不用于外来文件判等 | `src/app/edit/doc_hash.rs` / `save.rs` |
| 10 | **是设计边界，不是缺陷**：多光标时主光标与其余光标分开记（`view_snapshot` 收 `helix_run::others`），`snap(doc, at)` 明确接受「字节偏移可能落在字符中间」并按字符边界回退——两处都写明了这个前提，不需要改 | `src/app/view/view_snapshot.rs`、`src/app/control/op_body.rs` |

---

## 五、建议顺序

先做**能证明收益、且不动语义**的三件；再做结构性的两件。

| 序 | 动作 | 为什么先做 | 验收 |
|---|---|---|---|
| 1 | 1.2 `capture` 加开关、1.7 环境变量存 `OnceLock` | 两处各十几行，阅读路径直接省一块；不碰渲染结果 | 现有 1439 条测试全绿；`--cmd view` 行为不变（有测试） |
| 2 | 1.4 Mapped 跳过脏哈希 | 一处早退，去掉 UI 线程上的全文扫描 | 新增一条：只读大文件 undo/切 CRLF 不走哈希（可用 `Job` 计数断言） |
| 3 | 3.1 后缀事实合一 + 交叉测试 | 唯一一条**已经在产生错行为**的（`.jpe`/`.icns` 当文本打开） | 新测试覆盖 `suit()` × `Kind::from` 的每个后缀 |
| 4 | 2.3 删死抽象、2.2 合一 wide 表/em 常数 | 零运行时风险，缩 150 行，缓解行数预算 | `cargo test` 全绿；`limits_tests` 重算后仍绿 |
| 5 | 2.6 抽 `src/geometry/` → 2.1 合并五份几何 | 结构性收益最大，但必须先解耦，否则越合越紧 | 分两步提交，每步全绿；第二步用 `viewer_*` 测试兜底 |

**不做的**（本文写成时的判断，实际按用户裁定已全部执行，见第六节）：1.8（锁）收益小于风险面；2.4/2.5 属于重构节奏问题，等 3.1 落地后自然变小。

---

## 六、落地状态（本轮）

| 条目 | 提交 | 状态 |
|---|---|---|
| 1.6 一处切行 | `d57ea85` | 完成 |
| 1.3 Markdown 少一次复制 | `6ff1aac` | 完成（仍留 1 次 clone，理由写在提交里） |
| 1.1 只给读它的页复制文本 | `37ff7a3` | 完成 |
| 1.8 调色板去锁 | `522f691` | 完成 |
| 1.5 折叠扫描收敛 | `7fbb289` | 完成 |
| 3.5 光标读法 | — | **无需改**：`buffer_caret` 已是唯一门，`helix_truth_tests` 用 `include_str!` 钉住 |
| 3.6 脏状态入口 | `d303360` | 完成（统一为 `note_edit_changed`，并加源扫描测试） |
| 2.5 `configure/mod.rs` 拆分 | `35eb4fe` | 完成（341 → 103 行，`view.rs` / `traits.rs`） |
| 2.6 抽 `src/geometry/` | `48d85e7` | 完成（`configure` 不再经 `app::view` 拿几何） |
| 2.1 几何结构合一 | `f498329`、`a7aeb0e` | 完成：`Canvas` 是唯一几何，`Geometry`/`Caret`/`Follow` 已删 |
| 前提 8 保存原子性 | `a807d9d` | 完成 |
| 3.4 基线快照三处 | `bbc2d66` | 完成：`src/app/edit/buffer.rs::build` 是唯一构造 |

2.1 与 3.4 原先暂缓的理由（主流程上、测试网薄）已经解除：3.4 由 `buffer_tests.rs` 四条钉住「窗口基线 == 整篇基线」；2.1 由 `caret_tests`（块与带在任意滚动下同高）与 `viewer_hit` 的点击测试钉住，合并后 1424 条全绿。

---

## 附：本文的证据边界

- **[读码]** 的路径行号对应 `0660fce`；第六节的条目已按本轮提交重核。
- **[实测]** 的 bench 数字来自本机 release 构建，绝对值随机器变，**比例**可用于比较。
- 没做的：没有为 1.1／1.3 添加计时探针；1.3 的 440 ms 是会话内既有探针的历史输出，不是本次重测。要重测：`JUST_OPEN_TIMING=1` 打开 `%TEMP%\big8.md` 滚动一屏看 `[markdown] draw=` 行。

---
