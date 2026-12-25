# 真相源清单

每个概念只允许有一个真相源；其余表示层可以不同，但只能**读**它，不能各自维护一份状态。

这份文件是重构的验收清单：每完成一步，就在对应条目标上"已完成"，并写清真相源在哪、其余副本是什么身份。

## 1. 文档内容 —— 真相源：`Doc`（rope 或 mapping）

| 副本 | 身份 |
|---|---|
| `Data::Text.text`（窗口） | 只读预览用的切片；**不允许被编辑** |
| `Doc::Mapped` / 标签缓存的 `Arc<Mapped>` | 同一份字节的只读视图 |
| egui 控件的文本 | 只用于输入法/按键，**不允许持有可撤销的文档** |

状态：**已完成**。缩进与换行符切换都改为作用于模型：

- 缩进：`Doc::index_of` + `Doc::replace_range`，规则抽成纯函数 `indented()`；
- 换行符：**只翻转 `Data::Text.crlf` 标志**（rope 永远存 LF，保存时由
  `convert_line_endings` 展开），不再往文本里写 `\r`；
- 行尾风格进入 `Snapshot`：只切风格也算「已修改」，因为保存结果会不同。

顺手删掉的两处死代码：`TabState.caret_char`（旧的窗口光标缓存）与 `byte_of_char`。

## 2. 撤销/重做 —— 真相源：`Doc::undo` / `Doc::redo`

唯一入口 `App::undo_in_model`（GUI 快捷键、菜单、`--cmd undo/redo` 三处都走它）。
不再向控件合成 Ctrl+Z：那撤销的是控件自己的文本副本。

状态：**已完成**。断言：`an_undo_reports_a_change_so_the_mark_can_be_re_derived`、
`ctrl_z_undoes_the_document_and_clears_the_mark`、`ctrl_shift_z_puts_the_edit_back`
（后两条由 `src/runtime/key_tests.rs` 用**合成键盘事件**驱动真实 `handle_keys`）。

补记（第七轮发现）：**纯 Ctrl+Z 根本没有绑定**，按键直接落到文本控件上，控件撤销的是它
自己那份副本 —— 这才是「撤销完仍显示未保存」在 GUI 里的真正原因；同时 `clean` 分支会把
Ctrl+Shift+Z 一起吞掉，导致重做永不生效。两处都已修，并被上面两条测试钉住。

## 3. 已修改 —— 真相源：`Snapshot`（长度 + 哈希）+ `Snapshot::differs_from`

`dirty` 只有一处判定：`Snapshot::differs_from(doc)`。视图每帧的变更块与
`App::recompute_dirty` 都调它；保存、加载、撤销后各调用一次。

快照在**模型创建的那一刻**从模型取，不从窗口取 —— 窗口的 CRLF 与 rope 的 LF 长度不一致，
曾经让每个 CRLF 文件永远显示「未保存」。旧的四个字段（`baseline`、`baseline_len`、
`baseline_from_model`、`recheck_dirty`）已删除。

状态：**已完成**。断言：`a_snapshot_recognises_its_own_text_and_nothing_else`；
端到端：`--cmd insert` → `未保存` → `--cmd undo` → 干净。

## 4. 文件用哪个配置 —— 真相源：`startup::resolve_config` + `App::switch_config`

打开时只有一个决定者：`resolve_config(后缀, 大小, config_for)`，顺序是**大小优先**，
再是「按后缀记住的选择」，再是后缀默认。运行时只有一个切换入口 `App::switch_config`：
它负责重载、切换侧别（渲染配置切到 view 侧）、把配置写进标签、并持久化会话。

已删除的重复写入：`files.rs` 打开时直接写 `edit_config`/`view_config`、`session.rs`
恢复时直接写、`menu.rs` 选择器自己切 mode。`config_for` 只记录**用户点的那一项**
（大文件被改成只读时，记住的仍是点的那一项，大小规则会在下次打开时重新生效）。

顺带修掉的三处：

- `resolved_config` 不再用 `admits` 驳回手动选择，否则 `.txt` 切 Markdown 会被静默改回默认；
- `ensure_side` 改为问 `resolved_config`，而不是「有没有渲染配置承认这个后缀」；
- `tabs` 每行报告该标签自己的模式与配置，不再打印活动标签的答案，那会掩盖错误。

状态：**已完成**。端到端证据：`.txt` 手动切 Markdown → 新 `.txt` 沿用 Markdown；
40 MB `.txt`（记忆为 Markdown）→ 只读；退出重启 → 小文件 Markdown、大文件只读。

## 5. 提示 —— 真相源：`Notice { level, text }`（`src/app/ui/chrome/notice.rs`）

只有一个字段 `App.notice`。状态栏从它取文字，`--cmd` 从它的级别决定答复：
`Level::Error` → `error: …` 且退出码 1，`Level::Info` → `ok …`。规则只有一份：
`notice::answer_for`。

已删除：`App.status`（只剩一个写点 `describe(&doc)`、零个读点，直接删掉）、
`describe()`、以及 23 处 `self.hint = Some(...)` 的分叉写法（统一为
`notice_info` / `notice_error`）。状态栏里错误用 `theme::error()` 渲染。

状态：**已完成**。断言：`a_failed_save_is_a_failure_on_the_command_line_too`；
端到端：只读文件上保存 → `error: 保存失败：拒绝访问。 (os error 5)`，退出码 1，
状态栏显示同一句；去掉只读属性后 → `ok 已保存 …`，退出码 0。

## 6. 解码 —— 真相源：`src/text/layout/encoding.rs`（`decode` / `decode_with`）

解码模块搬到**库**里。原来它在 `app/encoding.rs`，而窗口路径在 `types` 里够不着，只好
自己写了一份。现在两条路径都调它：`app::encoding` 已删除，`data.rs::decode` 只保留
「窗口可能切在字符中间」这一件属于自己的事，其余全部委托。

三个入口，一套规则：`decode(bytes)`（BOM + UTF-8 + UTF-16 + GBK + 二进制判断）、
`decode_with(bytes, label)`（已知编码的后续窗口）、`normalise_endings`（只把孤立的 `\r`
换成 `\n`；`\r\n` 交给 rope 折叠）。

状态：**已完成**。断言：`a_window_and_the_model_agree_on_the_label_of_one_file`，
五种样本（utf8 / bom / gbk / utf16 / binary）窗口与模型的标签必须相同；原有 5 条编码
断言随模块迁入库测试，一条未减。端到端：9 字节 GBK 文件 → 状态栏 `GBK`，无替换字符。

## 7. 视图设置 —— 真相源：窗口默认值 + 每配置覆盖

`settings.font_size` / `settings.font` / `settings.wrap` 是**全局默认**；
每个配置的参数表（`config_values[index]`）只在被读者改过时覆盖对应项，默认值由
`configure::typography_parameters()` 给出。`App.font_size` / `App.wrap` 没有独立副本：
渲染、命中测试、缩放、面板、菜单、排版落盘都读同一套解析结果
（`configure/rendering/typography.rs` 与 `app/view/render/render.rs`）。

`persist` 不把窗口默认抄回配置参数；缩放（`Action::Zoom`）与菜单步进器只写解析后的那一处。
`--cmd typography [key value]` 观察和修改它们。状态栏的换行/编码胶囊也是可点的菜单，
改的是当前模型的对应状态（未修改的标签重读所选编码，已修改的只改下次保存编码）。

状态：**已完成**。断言：`every_configuration_carries_the_view_settings_it_needs`；
端到端：`--cmd typography size 20` → 对应配置参数落盘 → 重启后仍为 20。
## 8. 正则搜索的覆盖范围 —— 真相源：`find_regex::matches` 的回答

`Search { hits, whole }`：`whole == false` 表示这次只在预算（32 MB）里找过。调用方必须
把这件事说给读者（`notice`），否则「前 32 MB 里没有」会被读成「全文没有」。

分工是有意的：输入时查前缀（保持按键响应），回车 / `--cmd find` 查全文（`find.deep`）。
只读大文件走映射扫描，本来就是全文。

状态：**已完成**。断言：`a_limited_search_says_so_and_a_whole_one_reaches_the_end`；
端到端：40 MB 文件末尾放 `TAILNEEDLE`，`--cmd find TAILNEEDLE` → `matches 1`。
（受限提示的**显示**路径需要键盘输入，未做端到端验证，只覆盖了返回值。）
## 9. 「这行算不算匹配」 —— 真相源：`app::matcher`

查找栏的三个开关（区分大小写 / 正则 / 全词）是应用对「匹配」的定义。侧栏的文件夹搜索
以前完全忽略它们：把查询和每一行都转小写再 `contains`，于是同一个词，文件内搜索和
文件夹搜索给出不同答案。

现在 `Matcher::new(query, Options) -> Result<Matcher, String>` 编译一次，
`is_match(line)` 问很多次；侧栏通过 `App::find_options()` 拿到开关，不自己保存副本。
正则写错返回 `Err`（侧栏不开始搜索），不是「零结果」。

整词的边界规则与文档搜索一致（CJK 也算词字符），所以「中文」在「这是中文测试」里不是
全词匹配 —— 两个地方的答案必须一样，哪怕结论反直觉。

状态：**已完成**。断言：`the_three_switches_mean_one_thing_here`、
`ranges_and_is_match_agree`、`the_walk_honours_case_whole_word_and_regex`。
## 10. 命令清单 —— 真相源：`mcp_tools::TOOLS`

一条命令只在一处声明：名字、描述、参数、它拼出的控制行。三处读它 ——
`tools/list`（MCP schema）、`--cmd help`（终端帮助）、以及解析器的测试。

两条测试把三个方向钉住，缺一个方向就会漏：

- 表里每个工具拼出的行，`Command::parse` 必须接受（否则 MCP 能列出、CLI 却拒绝）；
- 解析器认识的每个动词，表里必须有（否则帮助和 MCP 都看不见它）。

补记：这一步发现 `undo` / `redo` / `typography` / `quit` 四个动词**只在解析器里有**，
表和帮助都没有 —— 已补进表，现在 MCP 也能调用 `undo`。`--cmd help` 不需要运行实例：
表是编译进二进制的。

状态：**已完成**。断言：`every_published_tool_is_a_command_the_parser_accepts`、
`every_tool_the_parser_knows_is_in_the_table`、`the_help_text_lists_every_tool_once`。
## 11. 视图位置与「已修改」的代价

三条规则，都关于「读者不该感觉到实现」：

- **保存不移动视图**：保存成功后把 `mtime`/`disk_len` 记为刚写出的文件，否则外部改动监视器
  会把我们自己的保存当成外部修改并重载标签，光标与滚动一起回到首行。
- **配置切换不丢位置**：`keep_caret` 存的是**可见位置** `(行, 字符列)`，不是字节偏移 ——
  rope 存 LF、映射存 CRLF，同一个字节偏移在 40 MB 文件上会偏约 1.1 万行。
- **哈希不阻塞界面**：长度不同即判定「已修改」；长度相同（撤销就是这样）交给工作线程，
  `poll_hash_jobs` 取回结果。150 MB 的撤销从约 420 ms 降到约 190 ms。

## 12. 大文件的自动载入 —— 真相源：`app::big_load`

大文件**先以只读打开**（首帧立即出现）；**首帧画完之后 350 ms** 才在工作线程上整篇读取——
读线程若在首帧期间抢磁盘，打开会比不读还慢（实测首帧 0.64 s → 1.6 s，推迟后回到 0.72 s）。
那 350 ms 是让「打开」这一下先落地：窗口里已经有内容、状态栏已经在报行数，读者开始看，
150 MB 的读取才开始。按任意键则立刻开始——想编辑的人不必等（`SETTLE` 在 `app/frame.rs`）。

自动读取与打开时间**无关**：它整个在工作线程上（读、解码、哈希、建绳都不碰 UI 线程）。
打开之所以曾经慢，是因为二进制检查读了整个文件（见下），不是因为自动载入。
代价是读取期间每帧略重：1 GB 文件实测 p50 11 ms / p95 55 ms（映射视图本身是 0.5 ms），
其中最大的一帧出现在建绳期间（约 100 ms）。试过给读线程每 4 MB 让 1 ms，p95 只从 55
降到 50 ms，却让读取多花 0.4 s/GB —— 不划算，已撤掉。

**文字只存在一份。** 读取不再「先攒成一个 String 再交给 rope」，而是读一块、解码一块、
归一化一块、Rope::push 一块、顺手哈希，然后丢掉这一块（app::load_stream）。1 GB 实测
整篇载入 2691 → 2508 ms，峰值内存从三份降到一份。块边界切开的字符、\r\n 与结尾的
\r 都有断言（a_streamed_file_reads_the_same_as_a_whole_one 用 1/2/3/5/7/8/16/64/4096 字节
的切片逐一对拍一次性解码）。

**这个请求属于标签，不属于窗口。** `TabView::pending_load` 是每个标签自己的时钟：连续打开
三个大文件，三个都会读，一次一个（**正在看的那页最先读**，其余按提出请求的先后排队；一次
一个是为了避免三个 worker 抢磁盘）；切回一个还没读的
标签会重新提出请求；读完的文档装进它自己的标签，即使你正在看另一个。曾经它是一个
`App::pending_load`，后打开的文件覆盖前一个，`finish_big_load` 还要求 `tab == active` 才装，
于是"只有最后打开的那个会被自动载入"。

**切页即抢占。** 正在读的文件如果不是眼前这一页，而眼前这页还在等，就读的让位：丢掉那个
后台任务（结果不再有人收），被放弃的标签保持只读，等它再被看见时重新提出请求（每次切页都会
问一次）。不打断的话，最坏情况是读者盯着一个 1 GB 的文件，等另一个没人看的文件读完。

**只读标签也有"文档"，但那是映射。** `viewer_body` 会给只读标签建一个 `Doc::from_mapped`，
所以 `state.edit.editor.is_some()` 并不能说明"全文已经在内存里"——判断这件事要看
`doc.mapped_arc().is_none()`（有绳才是读过的全文）。把它当成"已载入"会让切回来的大文件
永远停在只读：请求没被重新提出，因为 guard 以为它已经读完了。

打开路径本身**只读文件头 8 KB**（`files::read_head`）回答"是不是二进制"。曾经为了这个问题
`std::fs::read` 整个文件，1 GB 的文件因此多花约 0.9 s ——而 `looks_binary` 本来只看一个样本。
改后 1 GB 的 `open` 在应用内耗时 5 ms，命令往返 199 ms（都是空闲重绘的等待）。

整篇读取的四个阶段也都有打点（`big load read / decode / hash / rope`）：哈希改成一次混 8 字节
（`text_util::Hasher`，跨块携带半个字，所以绳和字符串算出同一个值），UTF-8 走 `decode_owned`
把 `Vec<u8>` 直接搬进 `String` 而不是再复制一份。500 MB：读 367 / 解码 32 / 哈希 131 / 建绳 639 ms。

进度显示在状态栏左下（读者一直看信息的地方）：一个转动的圆弧 + `载入整篇 150 MB · 83%`。
读完后装上文本、保留可见位置、切到「它本该用的配置」；想保持只读，选一次只读即可
（`config_for` 记住），或读一半时选只读——那会取消读取。

**解码、建 rope、算快照哈希都在工作线程里**（`install big load: 0 ms` 实测）：放在 UI 线程
时，150 MB 文件载入完成的那一刻会停顿约 0.5 s。

进度条是**画出来的**弧线而不是字形：字形要看读者的字体里有没有那个符号。

开关：`settings.conf` 里的 `auto_load_large`（默认 `true`），菜单「视图 → 大文件自动载入」
可切换；关掉时会**取消**正在进行的读取，之后大文件就停在只读视图。

`JUST_OPEN_LOAD_DELAY_MS` 会把读取放慢，用于截图验证（快盘上 40 MB 会在一帧内读完）。

## 13. 后台任务 —— 真相源：`app::job`（`Job` / `Batch`）

离开界面的工作只有两种形态，都在 `src/app/control/files/job.rs`：

| 形态 | 用途 | 交回方式 |
|---|---|---|
| `Job<T>` | 一次算一个答案：哈希、符号大纲、整篇载入 | `poll() -> Polled<T>`（`Done` / `Running` / `Lost`） |
| `Batch<T>` | 边走边报：折行索引、映射文件搜索 | 每帧 `drain(闭包)`，返回 `false` 表示工作线程结束 |

两者共用一个 `Progress`（`report` / `fraction` / `finish`），所以进度显示不需要各自实现；
`JUST_OPEN_TIMING` 下的 `[job] <名字> <毫秒>` 也只有一个出处。

**`Lost` 不能当成「还在跑」**：线程没给答案就消失时，标签必须停止等待并报错，否则那个标签
会永远停在「载入中」。三种结局（完成、仍在跑、线程消失）由 `job::Polled` 明确列出，调用处
必须分别处理。

迁移后 `src/` 里只剩 `job.rs` 自己用 `std::sync::mpsc`（另一处是 `runtime/control.rs` 的命令收件箱，
不是后台任务）。

## 14. 改状态的意图 —— 真相源：`app::op`（`Op` / `Reply` / `App::run`）

菜单、键盘、`--cmd`、MCP 适配器请求的是同一件事（"保存"、"跳到第 900000 行"、"折叠这块"）。
它们现在共用一份词表：

| 层 | 位置 | 职责 |
|---|---|---|
| `Op` | `src/app/control/protocol/op.rs` | 动词作为纯数据，没有 egui、没有字符串格式 |
| `App::run(op) -> Reply` | `src/app/control/protocol/op_run.rs` + `op_body.rs` | 唯一改状态的地方 |
| `Reply { text, failed }` | `src/app/control/protocol/op.rs` | 一份结果；GUI 取 `text` 出提示，命令行取 `to_line()` |

**查询不是 `Op`**：`status` / `tabs` / `find` / `outline` 不改状态，直接从活窗口回答
（`control_cmds::answer` 里保留），MCP resource 用的是同一批函数。

`Reply::failed` 是协议而不是装饰：它决定命令行是否加 `error:` 前缀、是否以非零码退出。
`--cmd save` 曾经在读不了文件时回答 `ok saved`，就是缺了这一层。

判断一个动作该不该进 `Op`：**命令行里有名字的才进**。拖拽选择、双击选词这类高频手势留在
界面层，它们没有远程调用者，也没有可诊断的一句话结果。

## 15. 设置文件 —— 真相源：`Settings`（`get` / `set` / `render` / `parse`）

设置只有一份文本形态，由 `Settings::render` 产生；`save` 写它，`--cmd settings` 打印它，
`Settings::parse` 读回它。以前"写文件"和"读命令"是两条各自拼字符串的路，键名能在一边存在
另一边不存在。

`get` / `set` 用的是文件里的键：`font_size`、`wrap`、`auto_load_large`、`theme`、
`font_file`、`sidebar_open`、`sidebar_width`、`last_path`、`tools`（菜单栏中部快捷工具，
逗号分隔的名字，未知名字保留但**不画**），以及三张表的
`<表>.<名字>`（`typography` / `config_for` / `syntax`），外加每后缀规则的
`rule.<后缀>.<参数>` 与按键绑定的 `key.<动作> = <组合键>`。空值删除表项，未知键返回
`None` / `false`——不猜、不建键。

按键只有一处解释：`app::keymap::Chord`。绑定动作名必须是 `BINDABLE` 里列出的那些（它们都
已经是菜单里的 `Action`），组合键必须能解析成「修饰键 + 一个键」，否则 `set` 直接拒绝——
宁可当场报错，也不留一个按了没反应的绑。`handle_keys` 先问绑定、再走内置快捷键，所以
「改绑」就是用一个同名动作把那个键接过来。

后缀的排版只有一个书写处：`rule.<后缀>.<参数>`，由 `switch_config` 在打开文件时取成
`TabState::values`。**规则属于标签，不属于配置表**：`rule.log.size = 16` 只让 `.log` 变 16，
同配置的 `.txt` 不变；`body_size` / `body_font` / `body_wrap` 先问标签再问配置表，
`App::set_parameter` 反着写回标签。只接受该配置声明过的参数键。
`mappings.conf` 仍然读（向后兼容），但它写的是配置表：**新规则写 settings，旧文件只为不打扰**。

`typography.<配置>` 只记读者真的改过的配置：三个值都等于 `typography_parameters()` 的默认值
时 `typography_lines()` 不写这一项。这条是修补出来的——以前每次保存都把七个配置整份写回，
于是文件慢慢变成默认值的快照，而一个谁也没选过的 `wrap = 1` 会在下次启动被当成决定
（断言 `an_untouched_install_writes_no_typography` / `only_the_configuration_that_changed_is_written`）。

分节（`[window]` / `[session]` / `[configuration]`）只是给人看的排版：`parse` 跳过
以 `[` 开头的行，所以旧的扁平文件与新的分节文件是同一份输入。

## 16. 什么文件上色 —— 真相源：`configure::grammars`

「这个文件要不要着色、用哪种语法」只有一张表回答：`SUFFIXES`（语法集自己的扩展名，568 项，
含 `Dockerfile` 这类无后缀文件名）、`BETTER`（语法集认错的后缀改判到合适的那门）与
`APPROXIMATE`（语法集没有的语言借近亲的语法）。`configure::syntax_hint(chosen, suffix, name)`
是唯一入口：读者的显式选择优先，其次后缀，最后文件名。

三条断言守着它：`every_extension_the_set_knows_is_listed`（表与语法集逐项相等且有序）、
`every_redirect_names_a_grammar_the_set_really_has`（改判目标必须真的存在）、
`a_file_with_no_suffix_is_coloured_by_its_name`。语法集升级后如果多了一门语言，第一条会失败，
提醒把新扩展名补进表里——不会出现"库认识、程序不上色"的静默缺口。

借来的语法不认识那门语言的关键字，词表另有出处：`app::highlight_overlay` 的
`MOJO_KEYWORDS` / `MOJO_KINDS` / `C0_KEYWORDS` / `C0_KINDS`，按**后缀**选（`for_token`）。只重涂
语法留在默认文字色的标识符，所以字符串与注释里的同名词不会被误伤；`script.py` 里的 `var` 仍是
普通名字（断言 `a_mojo_keyword_the_python_grammar_does_not_know_gets_a_colour`、
`a_word_inside_a_string_keeps_the_string_colour`、`python_files_are_left_alone`）。

## 17. 一行从哪里结束 —— 真相源：行尾的换行

高亮器按行解析，而一行是不是在它自己的换行处结束，决定了注释与字符串往不往下走：
`//` 没有换行就不会闭合，它会吞掉下面每一行。所以 `highlight::row_job` 总是带着换行解析
（行文本本身不带换行时补一个，追加时再摘掉），`Job` 与 `Batch` 的行链才接得上。
断言 `a_line_comment_stops_at_the_end_of_its_row`。

## 18. 快捷方式指向哪里 —— 真相源：`app::shortcut`

Windows 的 `.lnk` 不是符号链接，文件系统只会把它当普通文件返回。`App::open` 遇到 `.lnk`
先问 `shortcut::resolve`：目标存在就按目标打开（文件成为标签，文件夹成为侧栏根），
目标不存在或读不出来就给一句提示，绝不把快捷方式当二进制文件拒绝。
解析器只认标准头、LinkInfo、环境变量块与相对路径四种来源，任一可用即可；
断言见 `app::shortcut::tests` 的五条（目标、后缀拼接、变量展开、相对路径、非快捷方式）。
在侧栏树里，指向文件夹的快捷方式是文件夹：`shortcut::folder_target` 回答"这是不是文件夹"，
`Sidebar::list` 据此把它标成文件夹、展开时列出目标的内容（断言
`a_shortcut_to_a_folder_lists_as_that_folder`）。

## 19. 一个文件多长 —— 真相源：`limits_tests::BUDGET`

"每个 `.rs` ≤350 行"是设计规则：一屏读得完的文件才改得安心，写满就是该沿接缝拆分的信号。
它由 `every_source_file_stays_inside_the_line_budget` 守着——递归走 `src/`，超限就报文件与行数。
测试刚落地时立刻失败过一次（`main.rs` 装完挂载点变成 352 行），于是 `Action` 搬去
`src/runtime/action.rs`、`menu_row` 与最近打开子菜单各自成文件——这正是这条测试想要的提醒方式。

## 20. 一个标签的三半 —— 真相源：`app::tab_state`（`TabFile` / `TabEdit` / `TabView`）

标签状态曾经是 `TabState` 上并列的 38 个字段，谁都能改谁，读代码时看不出某个字段属于"文件"
还是"这一刻的绘制"。现在它们分成三块，按变化速度切：

| 块 | 装什么 | 什么时候变 |
|---|---|---|
| `TabFile` | 路径与去向、磁盘上的长度与修改时间、这份文件用哪个配置打开、`rule.*` 给它的参数 | 打开、保存、会话恢复 |
| `TabEdit` | 模型（`Doc`）、光标行列、`dirty`、保存时的快照、哈希任务、generation | 读者输入、撤销、保存 |
| `TabView` | 两个滚动偏移、行高、折行索引与折行任务、折叠、语法状态、大纲、渲染缓存 | 每一帧 |

规则：**字段只住在能改变它的那一块**。`state.view.folds` 这个名字本身就说明了"折起来的是画法，
不是文件内容"——保存不会碰它，重载会把它与新行数对账（`Folds::sync`）。三块都 `derive(Default)`，
所以新建标签就是 `TabState::default()` 加要设的那几个字段。

## 21. 配置层 —— 真相源：`layers`

一份预设（profile）是一段**和设置文件同语法**的文本，只写它关心的键。它不拥有自己的文件格式：
`%APPDATA%\silens\profiles\<名字>.conf` 是读者写的，`<exe 同目录>\packs\<名字>.conf` 是随程序
提供的（`shipped`）。设置文件里那行 `mount = a, b` 决定谁生效、以什么顺序生效。

| 东西 | 住在哪 | 谁写 |
|---|---|---|
| 读者的决定（字体、主题、`config_for.*`、`rule.*`、`key.*`） | 设置文件本体 | 读者手势、`settings set` |
| 挂载表 `mount` | 设置文件 `[session]` | `attach` / `detach` |
| 预设的值 | 只在内存里，加载时逐键 `set` 覆盖 | `layers::apply` |
| 每个键最后由谁给的 | `Settings::sources`（只读派生，从不写盘） | `layers::apply` |

三条规则，都有测试钉住：

1. **文件只记决定，不吸收别人的值。** `render()` 会用 `layers::strip` 把来自预设的键删掉，
   只留 `mount` 那一行；`render_effective()` 才是"现在实际生效的全文"。所以挂一个包、看一眼、
   卸掉，文件回到从前的样子（`the_readers_file_does_not_absorb_a_profiles_keys`）。
2. **后挂的覆盖先挂的，读者自己的同名包胜过随程序的。** 顺序就是 `mount` 的顺序，见
   `a_later_profile_corrects_an_earlier_one` 与 `the_readers_own_profile_wins_over_a_shipped_one`。
3. **来源只有一个问法。** `settings get <key>` 在值后面附一段 `\t<预设名>`；没有来源就不附，
   所以只取第一个字段的脚本不会因此改变行为。`sources` 不进设置文件——它是这一次加载的结论，
   不是读者的选择。

## 22. 语法从哪来 —— 真相源：`syntax_packs`

随程序的语法集（`two-face`）是**默认**，不是全部。读者放在 `%APPDATA%\silens\syntaxes`
与 exe 旁 `syntaxes` 里的 `.sublime-syntax` 也是语法，且优先于内置表：

| 问题 | 回答者 |
|---|---|
| 这个后缀要上色吗 | `configure::syntax_hint` → `syntax_packs::covers`（只读包文件，不建语法集）→ 内置 `SUFFIXES` → 近亲表 |
| 用哪门语法画 | `syntax_packs::set`（随程序集 + 所有能解析的包），再按后缀/名字/首行找 |

三条规则：包解析失败只丢自己（`a_pack_that_does_not_parse_costs_only_itself`）；`covers`
的答案与包文件同步（`a_pack_extension_is_known_without_building_the_whole_set`，所以它是
可丢弃的缓存而非快照）；`syntax.<后缀>` 仍是最高优先级，因为它是读者的显式意图。

**没有名字的文件问第一行。** 后缀与文件名都答不出时，`syntax_packs::first_line_hint` 读
`#!` 里的解释器（`python3` 按词干认作 `python`），再落到语法集自己的 `first_line_match`。
断言 `a_script_with_no_name_asks_its_first_line` 走完整条链路（真的打开一个无扩展名文件）。
## 23. 包 —— 真相源：`manifests/` 里的那份包

导入一个 `.justopen-pack` = 把它的文件写进 `profiles/`、`syntaxes/`，并把包本身存进
`manifests/<名字>.justopen-pack`。**清单就是记录**：

| 问 | 答 |
|---|---|
| 这个包里有什么 | `manifests/` 里的 JSON（不是去猜目录里哪些文件"看起来像"它带来的） |
| 删除它该删什么 | 清单里写过的文件，一个不多 |
| 它覆盖了随程序的什么 | 什么都不许覆盖：同名文件在 `<exe>/packs`、`<exe>/syntaxes` 里就拒绝导入 |
| 导出的是什么 | 当初导入的那份字节，所以 `import → export` 往返相同 |

断言见 `pack::pack_tests`：导入写下文件与清单、删除只带走自己的文件（`removing_a_pack_leaves_files_it_did_not_write`）、
导出回到原样、不存在的包报错。
## 24. 挂载 —— 真相源：`settings.conf` 的 `mount` 行

设置就是一个文本文件，`--setup`／「文件 → 打开设置文件…」把它交给编辑器打开，保存即
`reload_settings()`。挂载没有第二个真相源：读者看的那一行 `mount = a, b` 就是全部，
`--cmd profiles/attach/detach` 与它读写同一个列表（`layers_cmd::set_mount`）。
列表的语义如下（同名读者优先、后挂覆盖先挂）：

| 情况 | 结果 |
|---|---|
| 已挂载且仍被打勾 | 保持原相对顺序 |
| 新打勾 | 追加到末尾（因此覆盖先挂的） |
| 没打勾 | 从列表里消失，文件保留 |
| `mount` 里点名但文件已不存在 | 静默丢弃，不报错 |

## 25. 等一会儿 —— 真相源：`wrap_hold::Phase` 与 `App::active_load`

画面中央那张卡片只说一件事：现在在等什么。它有严格的两个来源，不自己判断：

- 整篇读取：`App::active_load()`，进度是已读字节 / 总字节；
- 折行索引：`TabView::wrap_phase`，由 `wrap_hold::step` 每帧返回 ——
  `Moving`（拖边中，旧索引还在用）、`Building { measured, rows }`（新索引正在量）、`Idle`；
- 拖边只在上一帧超过 16 ms 时才出卡片（`App::frame_ms`），流畅的窗口什么都看不见。

两条断言钉住语义：`a_fresh_index_reports_how_far_it_has_come`（Building 的分数与文字）
与 `a_width_change_keeps_the_row_at_the_top`（缩放前后顶部是同一行）。

## 26. 光标与选区 —— 真相源：`app::helix_state::selection`

Helix 模式下「光标在哪、哪些字节被选中」只有一个答案，来自
`helix_state::selection(ctx) -> Option<Selections>`（`primary` + `others`，方向由
`anchor`/`head` 携带）。所有读者都只读它，不各自推导：

| 读者 | 位置 |
|---|---|
| 选区色带 | `app::viewer_selection::draw` |
| 主光标色块 | `app::viewer_caret::caret`（经 `helix_state::caret`） |
| 额外选区/额外光标 | 同一函数里的 `sel.others` |
| `--cmd view` 的事实 | `app::view_snapshot::capture` |
| 插入模式的跟随 | `app::viewer_input` 帧末调用 `helix_run::publish_caret` |
| 滚动跟随、长行提示、IME 探针 | `app::view::viewer`、`viewer_input_frame`、`viewer_debug` |

文本缓冲自己的 caret/selection 是**镜像**，只为让 rope 能编辑；它不是第二个真相。
曾经的错误就是让它当真相：色带读镜像、色块读 Helix 状态，两者差一个字节时画面自相矛盾
（`$ T a` 的色块偏一格、插入时光标不动）。守卫：`src/gui/chrome/gui_band_tests.rs` 直接断言
「色带的左右边界 = 被选中字符的左右边界」。

**唯一允许碰缓冲 caret 的一处**：`app::helix_state::buffer_caret(doc)`，给「Helix 模式关闭」
的窗口用 —— 那时缓冲就是唯一真相。除了它，显示路径不许出现 `doc.caret()`：反向选区的两端
是不同的字符，`doc.caret()` 描述的是镜像在文档序上的那一端，于是色块会落到另一个格子上。

源代码级守卫：`src/configure/plain/keys/core/helix_truth_tests.rs` 用 `include_str!` 读这些显示文件，任何
一个出现 `doc.caret()` 就失败（`no_display_path_reads_the_buffer_caret`），并断言色带、色块、
`--cmd view` 分别读 `helix_state::selection` / `helix_state::caret` /
`helix_state::selection`（`the_band_the_block_and_the_report_share_one_reader`）。

例外并写明理由：`app::ui::status` 的 `reload_for_config` 里 `keep_caret` 仍读 `doc.caret()` ——
那一刻缓冲正在被替换，它只给重建后的滚动位置定锚，没有任何像素由它画出，Helix 选区会在
下一帧由 `sync` 重新落到新模型上。

## 27. 画在屏幕哪里 —— 只能量画出来的 galley，禁止用字符数乘步进

这是**禁止清单**里的一条，因为它已经犯过三次（括号下划线画到前面、多光标色块偏半格、
长行滚动后整块偏出视野）。规则：

- 任何一个 x 坐标都必须来自**这一帧真正画出来的排版结果**：
  `viewer_cues::caret_x`（内部走 `viewer_metrics::offset`，即行 galley 自己的
  `pos_from_cursor(...).left()`），或 `galley.pos_from_cursor(...)`；
- **不允许** `gutter + 字符列号 * advance` 这种估算当作落点。等宽字体下它也是错的：
  egui 每个字形位置独立取整，累加会漂 ~0.8 px；中文/制表符/组合符号则差一整格以上；
- 估算只允许用于**屏幕外**的粗定位（`caret_x` 的 `PLACE_CAP` 分支），不得用于可见区；
- 任何「装饰」（括号框、下划线、标签、色块）都必须遵守上一条；看不见的装饰不如没有，
  因为读者会把它读成选区。**当前没有任何括号装饰**：hx 不画，我们也不再画
  （`viewer.rs` 只留缩进引导线）。

守卫：`src/gui/chrome/gui_band_tests.rs::no_pair_underline_is_painted_while_helix_mode_is_on`
（画面上不允许出现 alpha=44 的填充或 2 px 的括号下划线）。

## 28. 鼠标指针的形状 —— 真相源：`viewer_input::dragging_text` 与画布几何

一个 pass 一份 `PlatformOutput`，谁也不保证这一 pass 画过正文；因此指针形状不能只在
「画正文的那一帧」里决定，否则拖选时 I 形与箭头会一帧一帧交替（m17923 报了两次）。

- 悬停：只认**几何**（`canvas.clip.contains(点)` 且不在行号槽），不要用
  `Response::contains_pointer()` —— 按钮抬起后的那一帧它会是 false，又是一次闪动；
- 拖选：按下落在文字上就记一个标记（`egui::Id::unique("silens/text-drag")`），直到
  松开都算拖选，不管指针跑到哪；
- 兜底：`frame_body` 结尾再问一次这个标记，命中就 `set_cursor_icon(Text)` —— 最后一次
  设置生效，所以任何跳过正文的 pass 也保持 I 形。

## 页面上的小控件要单独登记，不能靠外层 Response

Markdown 页面的正文块自己就是一个 `Sense::click()` 区域，任务框在它内部又登记了更小的
`ui.interact(...)`。egui 把点击交给**后登记的**那个区域，所以 `draw_block` 里外层的
`response.clicked()` 对「点在框上」是 false —— 只问外层，点方框永远没反应。

规则：块内的可点区域各自登记（id 用 `block.source.start` 之类稳定值，不用内容哈希），
命中判断用**几何**（`in_box` / `box_rect`），写操作不在绘制里做，而是给 shell 抛一个
`configure::Command`（如 `Command::ToggleTask(at)`），由 `App` 在 `doc.session(true/false)`
里改字节，从而一次点击恰好一步 undo。
