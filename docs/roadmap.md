# 路线：横向拓展的六个方向

Markdown 页面的清单已经清空（见 [markdown-edit.md](markdown-edit.md)）。这份文件记的是**离开 Markdown
之后往哪走**：每一条都先写代码里的依据，再写要动哪里、代价多大，最后写我的判断。

结论先行：**编码、十六进制视图、CSV 单元格编辑、Markdown 方言第一档、普通模式的多光标都已落地
（2026-12-03/04）；跨文件替换也已落地（2026-12-04，`22b53e3`）；方言只补到「读得对」为止，不追新语法。**

## 一、保存保持原编码（**已完成**，2026-12-03，`42bb7b0`）

落地情况：`src/encoding.rs` 有了 `encode(text, label)`（UTF-8 / UTF-8 BOM / UTF-16 LE / UTF-16 BE / GBK），
`src/app/edit/save.rs` 的 `save()` 与 `save_as_to()` 都按读进来的 label 编回去，并在
`state.file.binary == Some(true)` 时拒绝写盘（以前二进制页的文本窗口是空的，`save` 会把文件写成 0 字节）。
下面保留原先的判断依据，作为这段历史与「为什么这样排第一」的记录。

现状：`src/app/edit/save.rs` 的 `save()` 只把行尾转成 `convert_line_endings(&text, line_ending_expanded)`，
然后 `std::fs::write(&path, written.as_bytes())`。`save_as_to()` 同样只转行尾。全仓库除了
`src/app/control/load_stream_tests.rs` 里的测试，**没有任何一处调用 `encode()` 或 `encode_from_utf8()`**。

后果：一个 GBK 文件打开、看一眼、按 Ctrl+S，编码就被永久改成 UTF-8；文件里原有的 GBK 内容从此对别的
程序是乱码。这是唯一一个「已经在损坏用户文件」的问题，所以排第一。

材料都是现成的：
- `src/encoding.rs` 的 `Decoded { text, label, binary }` 已经把识别结果带出来了（`"UTF-8 BOM"`、`"GBK"`）；
- `src/types/document/data.rs` 的 `TextData.encoding: &'static str` 一直存着它，`ensure_window` 里写入；
- `decode_with(bytes, encoding)` 的反方向就是 `encoding_rs` 的 `encode()`，`GB18030.encode(&text)` 一行。

要做的：`save()` 写盘前按 `doc.encoding()` 编回去（`"GBK"` → `GB18030.encode`，`"UTF-8 BOM"` → 补 BOM，
其余原样），编码失败（目标编码表示不了的字符）时**不许静默丢字符**——要么报错让读者另存为 UTF-8，要么
明确提示。验收：GBK 夹具打开、改一个字、保存、用 `iconv -f gbk` 读回，编码不变。

## 二、普通模式的多光标（**已完成**，2026-12-04，`19de134`）

原来的现状：多光标是**有的**，但只服务 Helix 键位——数据在 `helix.rs` 的 `Helix::others: Vec<Range>`，
编辑走 `helix_multi.rs` 与 `helix_insert.rs`，绘制在 `viewer_caret.rs:130`、`viewer_selection.rs::draw_others`；
闸门只有 `src/configure/plain/body.rs` 那一句 `helix_run::publish(ui.ctx(), key_mode == KeyMode::Helix)`，
所以默认模式既没有 `Ctrl+D` 也没有 `Ctrl+点击`。

落地情况：新文件 `src/configure/plain/keys/multi.rs` 把游标存在帧自己的临时数据里
（`Id::unique("just-open/multi-cursors")`，`extras`/`write`/`clear`/`publish`），**不碰 Helix 的私有状态**，
两边共用同一个绘制列表：`helix_run::others` 现在是「hx 的 others 加上普通模式的那一份」。
入口两个：`Ctrl+D`（`input.rs::keyboard` 里读每个键自带的 `spelled.command`，先选词再一次一个同词）与
`Ctrl+点击`（`input.rs::pointer` 里 `command && pressed_now`）。编辑走 `each`：把每个光标和主光标一起
**自底向上**改、再按位移把落点算回来，插入/Enter/Backspace/Delete 各一条。`Esc` 与普通点击都把多光标收回一个。

代价与遗留：粘贴（`Event::Paste`）仍只走单光标路径——多光标粘贴需要先按光标切分文本，不在这一版。

## 三、二进制 / 十六进制配置（**已完成**，2026-12-03，`f6ff49d`）

落地情况：`src/configure/hex.rs` 是一个独立文件加 `CONFIGURES` 里一行，`renders_binary()` 为真、不认
后缀；偏移列 + 16 组十六进制 + ASCII 列，按 `ScrollArea` 滚动读窗口（zip 成员也读得出）；二进制页
给了「十六进制查看 / 选择配置…」两个入口。下面保留原先的判断依据。


现状：`本项目.md` 第 49 行的「不是什么」表与第 233 行的「明确不做」都写着「不做二进制/十六进制视图」，
但那句话是产品决定，不是技术限制——通路全是通的：
- `RenderConfigure::renders_binary()` 已经是现成钩子，`src/configure/image.rs` 就是先例；
- `src/app/control/files.rs:93` 的 `let binary_page = binary && !CONFIGURES[config_index].renders_binary();`
  会在配置声明能渲染二进制时放行，不把它当「没有文本」；
- `View.doc.source()` 给得出 `Source`，`src/types/document/source.rs:61` 的 `read_range(offset, len)` 按页读字节；
- `View.scroll_offset` 与 `reached_end` 就是翻页接口，和 Markdown 页面用的是同一套。

要做的：新增 `src/configure/hex.rs`（一个文件，`CONFIGURES` 加一行，`admits` 不认后缀、只认
`renders_binary()`），画 16 字节一行 + 偏移 + ASCII 列，按 `scroll_offset` 读窗口。**只读**，不进编辑模式。
代价：小。它真正的价值不是十六进制本身，而是证明「一个格式一个文件、shell 不知道格式」这条架构承诺还成立。

## 四、CSV 单元格编辑（**已完成**，2026-12-03，`2253b8a`）

落地情况：双击单元格原地变单行输入，Enter 写回、Esc 取消，写的是**字节区间**
（`src/configure/csv_cells.rs::field_span` / `encode_field`：引号里的分隔符与换行不断行，需要时加引号
并双写 `"`），一次修改一次撤销；`Command::Edit` 的门从「Markdown 专用」改成
`side::can_write_through()`，否则表格的提交会被静默丢掉。下面保留原先的判断依据。


现状：`src/configure/csv.rs` 是只读渲染（`impl crate::configure::Configure for CsvConfigure {}` 是空的），
有 `MAX_ROWS = 5_000`、`HEADER_HEIGHT = 24.0`、表头点击排序、自带的引号/`""`/CRLF 解析器。

要做的：把 Markdown 表格那一套搬过来——单元格矩形 → 点中即把光标放到那段字节 → 打字即替换。
`flow_table.rs` 与 `page/hit.rs` 的 `cell` 字段是现成模板。
代价：大。CSV 的字节与显示不是一一对应（引号、转义、换行在引号里），「点哪改哪」需要一层
「显示列 ↔ 文件字节」的映射，这层在 Markdown 表格里是靠 `|` 分隔的简单规则做的，CSV 没这么简单。
所以排在后面，而且真做之前要先决定：**改一个格子是重写整行还是只替换那段字节**。

## 五、跨文件查找替换（**已完成**，2026-12-04，`22b53e3`）

原状：`src/app/control/folder_search.rs` 只有查找——`MAX_DEPTH = 12`、`MAX_FILE_BYTES = 1 MB`、
`MAX_HITS = 200`，每帧 `Walk::step(Duration::from_millis(6))` 分片，`SearchHit { path, line, text }`。

落地情况：搜索框下方多了一行替换框（`sidebar_replace_ui`），「全部替换」先**只做计划**——
`folder_replace::plan(paths, matcher, with, busy)` 数出每个文件几处、一共几个文件，一张
`egui::Modal` 卡片把「N 个文件里的 M 处」和逐文件计数摊开，再问要不要写。三条当初列出的难点这样处理：

- **确认**：卡片先列清单、可取消；超过 200 个文件就明说「只改前 200 个」。
- **撤销**：做不到整体撤销（undo 仍是单文档的 `Doc` 会话），所以卡片上直接写「写入后不能整体撤销」，
  并把**打开着且有未保存改动**的文件跳过、在卡片上点名——不拿读者没保存的编辑去赌。
- **编码**：`plan` 用 `crate::encoding::decode` 读、`encode(&text, label)` 写回，每个文件保持原编码；
  `binary` 直接跳过。顺带修掉一个更早的洞：`folder_search::visit` 原来 `str::from_utf8` 失败就 `return`，
  于是页面上看得见的 GBK 文件搜不到、替换也够不着——现在走同一个解码器。

`Matcher::ranges` 也重写了：原来把整段小写后取偏移，非 ASCII（如 `İ`）会切进字符中间；
现在大小写敏感比对原文，不敏感走逐字符 `to_lowercase` 匹配并累加 `len_utf8`。

## 六、Markdown 方言：只补到「读得对」为止

`src/configure/markdown/map.rs:118` 用的是 `Parser::new_ext(text, Options::all())`，**所有扩展都开着**；
但 `map.rs` 只给下面这些 Tag 建了块：`Heading`、`Paragraph`、`Item`、`TableCell`、`CodeBlock`、
`BlockQuote`，行内只有 `Strong`、`Emphasis`、`Strikethrough`、`Link`、`Image`、`Code`。
开了却没人接的扩展，结果是**内容直接消失**，而不是显示成原文。

### 6.1 实测：现在这些写法会画出什么

用 `map::blocks` 逐条跑过（探针已删）：

| 源码 | 页面画出 | 问题 |
|---|---|---|
| `He said "hi" and it's fine.` | `He said “hi” and it’s fine.` | 智能标点改写字符；光标映射仍正确（run 的 source 就是那个引号），但**看到的不是文件里的字符** |
| `Inline $x^2$ math.` | `Inline  math.` | 整个公式消失，且**点不到、改不了** |
| `A footnote here[^1].` + 定义 | `A footnote here.` + 定义行变成普通段落 | 引用标记消失；定义行的 `[^1]:` 前缀被吞 |
| `Term` / `: Definition` | **什么都不画** | 定义列表整段消失 |
| `Super^script` / `sub~script` | 原样字面 | 这两个扩展没开，反而正常 |
| `A [[wikilink]] here.` | `A wikilink here.` | 方括号被吞，且 `url` 是 `None`，点了没反应 |
| `---` / `title: hi` / `---` | 整段消失，只剩正文 | YAML front matter 被当成元数据丢掉 |

### 6.2 会引进来什么

- **消失的内容不可点**：`$x^2$` 的 run 根本不产生，页面上那块是空白，光标跳过去也没有落点。这和
  「页面就是文件」的契约冲突——文件里有、页面上没有，读者改不了。
- **字节与显示不再是 1:1**：智能标点最轻（1 字节 ↔ 1 字符），`[[wikilink]]` 最重（`[[` 与 `]]` 四个字节
  换成零个字符）。`select.rs::byte_of_char` 现在只对链接（`[` 开头、`](` 结尾）做了特判，再多几种就得
  变成一张表。
- **每种语法都要两套几何**：行内（进 `flow_draw` 的 run 排版）与块级（进 `flow.rs` 的 `Shape` 步长表）。
  数学还要一个排版器——这是唯一一个「引入一个新依赖」的选项（`katex` 类库在 Rust 里不成熟），
  或者只做「等宽原样显示」的降级。

### 6.3 分三档

- **第一档（半天）· 已完成**（2026-12-03，`b9f7a65`）：关掉 `ENABLE_SMART_PUNCTUATION`（一个 flag，让页面显示文件里的字符）；
  给所有「开了但没接」的事件一个兜底——`InlineMath`/`DisplayMath`/`FootnoteReference`/`Html`/
  `HtmlBlock`/`DefinitionList*`/`MetadataBlock` 一律按**原文**画成一个普通 run，而不是丢掉。
  结果：方言不再吞内容，只是有些地方显示成源码。这一档不需要任何新几何。

  实际落地：`src/configure/markdown/map_raw.rs`（`literal` 把一个字节区间按原文画成普通 run，并回答
  「画到哪了」好让里面的 Text 事件不重画；`footnote_prefix` 取 `[^1]: `、`definition_prefix` 取 `: `），
  `src/configure/markdown/map_emit.rs`（`alignment`/`push`/`rule`/`style_of`/`trim_ticks` 从 `map.rs` 搬出，
  给 350 行腾地方）；`map.rs` 里 `options()` 关智能标点，新块类型只复用现有 `Kind`（front matter 与
  原始 HTML 走 `Kind::Code`/`Kind::Paragraph`）；wikilink 按 `[[a]]` 原样画。八条测试在
  `map_raw.rs` 末尾（`inline_maths_is_drawn_as_it_was_written`、`a_footnote_keeps_its_label_and_its_note`、
  `a_definition_list_is_drawn_rather_than_dropped`、`front_matter_is_shown_as_the_text_it_is`、
  `a_wiki_link_is_drawn_with_its_brackets`、`raw_html_is_drawn_rather_than_swallowed`、
  `straight_quotes_are_not_curled`、`a_plain_paragraph_is_unchanged`）。
- **第二档（每项一到两天）**：脚注（块级 `Kind::Footnote` + 页脚区 + 引用上标可点跳转）、
  数学（只做等宽原样 + 一个「看起来是公式」的底色，不做真排版）。这两项是实际文档里最常见的。
- **第三档（看需求）**：定义列表、上标下标、wikilink（`[[a]]` 要指向另一个文件，需要跨文件跳转，
  这会牵出「打开相对路径」的策略，比看起来重）。

### 6.4 我的建议：停在第一档（照此执行）

理由：第一档解决的是**正确性**（内容不许消失），代价是半天；第二档起解决的是**好看**，而好看的部分
（公式真排版）恰恰是投入产出比最差、最容易引入依赖和几何 bug 的地方。第一档做完之后，读者看到 `$x^2$`
是源码，可以改；这比看到一片空白好得多，也不欠任何债。真有人抱怨公式不好看时再上第二档。

## 七、明确不做

| 方向 | 为什么不做 |
|---|---|
| 外部程序接管 | `本项目.md:161` 承诺「为某类文件配置外部程序」，但 Windows 资源管理器本来就有「打开方式」。内建进程启动收益小、风险大（任意路径启动进程），且与「只管纯文本」冲突。**那句承诺应当删掉，而不是实现它。** |
| 分屏 / 双栏 | 当前是单页 + 侧栏；分屏要改整个 `frame.rs` 的宽度分配，收益不确定。 |
| 插件市场 / 云同步 / 多端 | `本项目.md` 已明确不做，且与「一个纯 Rust 的小程序」的定位冲突。 |
| Office / PDF 渲染 | 同上。真需要时交给系统默认程序。 |
