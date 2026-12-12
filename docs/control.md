# 终端命令通道

窗口本身可以被命令行观察和驱动。用途不是代替界面，而是**让外部程序（脚本、AI 助手）能问出状态、也能改状态**，不必靠模拟键盘和看截图。

## 用法

```sh
just-open --cmd status          # 读窗口现在的状态
just-open --cmd goto 1200       # 跳到第 1200 行
just-open --cmd find TARGET     # 在当前文件里查找，读回命中行号与列
```

一条命令、若干行回复、制表符分隔，每行以换行结尾；`error:` 开头表示失败，退出码非 0。
成功答复**没有** `ok` 前缀（本文件早期版本写成了 `ok …`，照它写脚本会匹配不到）。

## 命令

| 命令 | 回复 |
|---|---|
| `status` | 制表符分隔的字段：`status`、`<行>:<列>`（页面上没有行列时是 `表格`/`二进制`/`就绪`）、`<总行数> 行`、`LF` 或 `CRLF`、`<编码>`、`<字节> B`，模型与磁盘字节数不同时再跟 `磁盘 <字节> B`，最后是当前消息（载入进度、错误等）。字段之间只有制表符，界面状态栏里的 `·` 不会出现 |
| `tabs` | 每个标签一行：`序号\t脏/净\t配置\t路径`；当前标签的序号前面有一个 `*` |
| `open <path>` | `<标签数> tabs`；已打开的文件会切过去；路径不存在报 `error: 没有这个文件：…` |
| `goto <line>` | `line <n>`（1 基）；超出范围时给 `line <n>（<原值> 超出 1–<总行数> 行）`，n 是真正落到的行 |
| `find <text>` | `matches\t<数量>`（还在扫时后面多一列 `搜索中`），其后每行 `行号\t列`（最多 50 条） |
| `matches` | 同上（`matches\t<数量>` + 每行 `行号\t列`），但不重新搜索——长文件还在扫时用它接着问 |
| `select <start> <end>` | `selected <start>..<end>`（字节偏移，与 `find` 同一坐标系） |
| `insert <row> <column> <text>` | `inserted at <byte>, caret <byte>`；行号 1 基，列是字符列 |
| `replace <query> <text>` | `replaced <n>`（字面量替换全部） |
| `config [name]` | `<规范名>`；不带名字是查询当前配置；不认识的名字报 `error: 没有这个配置：…` |
| `syntax [lang]` | `<扩展名> -> <语言>`；不带语言是查询，`syntax 自动` 清除设置并回到自动 |
| `save` | `saved` |
| `fold [line]` | `folds <n> rows hidden <m>`；1 基行，省略用光标行，已折叠则该块展开。块的边界按后缀的规则算：Rust/JSON 数花括号，Python/YAML 按缩进，Ruby/Lua/Elixir 认 `def`…`end` |
| `unfold` | `unfolded <n>`（打开的折叠数） |
| `theme [name]` | 当前生效的调色板：每行 `名字\t#rrggbb`（半透明时是 `#rrggbbaa`），共 24 个名字；给名字只答那一项。名字与包文件（`docs/themes/*.json`）同一套拼写，`bg`/`panel`/`fg` 这几个旧别名照样认，所以读回来的名字可以直接写进包文件；不认识的报 `error: 没有这个颜色：…` |
| `icons` | 第一行 `icons\t<n>`，随后每行一个图标名（`undo`、`open-folder`、`syntax`…）：图标集合的正式拼写，讨论图标时用它，不要重造名字 |
| `read [from] [to]` | 文本本身：从第 `from` 行（1 基）到第 `to` 行，省略就是读到末尾。一次最多 4000 行，截断时末行是 `[已截断：只给了第 a–b 行，共 n 行]`；越界报 `error: 没有第 n 行` |
| `tab <index>` | `tab <index>`；0 基，与 `tabs` 的序号一致，越界报 `error:` |
| `profiles` | 每个预设一行：`名称\t已挂载/可挂载\t随程序提供/自己写的\t键数\t说明`；没有就答 `0\t没有预设` |
| `attach <name>` | `mounted: a, b`（新挂的排最后，因此可覆盖先前挂的值），立即生效 |
| `detach <name>` | `mounted: …`；只从挂载表里去掉，文件保留 |
| `remove <name>` | `removed <name>`；删除自己写的预设并卸载。随程序提供的只能 `detach` |
| `syntaxes` | 每个语法包一行：`语法名\t随程序提供/自己放的\t路径`；解析失败的名字是 `—`；没有就答 `0\t没有语法包` |
| `packs` | 每个导入过的包一行：`名字\t说明\tN presets, M syntaxes`（固定英语，给脚本看）；没有就答 `0\tno imported packs` |
| `pack import <路径>` | `pack-imported` 按界面语言作答。配置落到 `profiles/`，语法落到 `syntaxes/`，包本身留在 `manifests/` 里作记录 |
| `pack export <名字> <路径>` | 把导入过的包原样写回一个文件，可以交给别人 |
| `pack remove <名字>` | 删掉这个包以及它放下的那些文件（只删它自己在清单里写过的） |
| `undo` | `undo caret <字节> dirty`（或 `clean`） |
| `redo` | `redo caret <字节> dirty`（或 `clean`） |
| `typography` | `<配置名> size <数> wrap <数>`（不带参数时就是查询） |
| `typography <键> <值>` | 同上，改完再报一遍；键只有 `size`、`wrap`，其它报 `error: 没有这个参数：…` |
| `history [n]` | 每个通知一行 `error`/`info` + 制表符 + 文本；没有就答 `0\t还没有消息` |
| `outline` | 符号大纲，见下文「符号大纲」 |
| `settings` | 整个设置文件的文本（含各预设层叠加后的有效值）；末尾另附 `# 来自预设：` 注释段，逐行写 `# <键> 来自 <预设>`，说清哪些值是挂载层给的 |
| `settings get <键>` | `<值>`，值后面跟一个制表符与它来自哪里（哪个预设）；没有这个键报 `error:` |
| `settings set <键> <值>` | `<键> = <值>`；不带值就是清除；没有这个键报 `error: 没有这个设置：…` |
| `close` | `closed` |
| `quit` | `bye`，窗口在下一帧关闭（有未保存内容时照例先问） |
| `keys <spec>` | `<n>`：把 `spec` 排成的按键送进窗口，一帧一个，像读者亲手按。裸字符逐个输入（`4C` 是 `4` 再 `C`），组合键写 `C-x` `A-x` `S-x`，名字键写 `Enter` `Esc` `Tab` `Space` `Backspace` `Delete`；认不出的键报 `error:` |
| `view` | JSON：界面最近一帧画了什么——可见行的文字、被选中的列段（`sel`/`other_sel`）、主光标与其他光标所在的行列（`caret`/`other_caret`）。它和绘制用的是同一套映射，所以"实际对、显示错"这类问题可以直接断言 |

旧名字照常可用：`config 纯文本` 与 `config 高亮` 都落到「默认」。

`keys` 是为验收准备的：桌面自动化发不出大写字母、`(` `)` `&` 这些键，而 Helix 模式一半的
命令要靠它们。一帧一个键是刻意的——开提示行的键要独占一帧，下一个键才会落到提示行里，
和读者的手指一样。例：`just-open --cmd keys "x4C"` 让当前行被选中后往下复制四行。

这张表不是注释，是被测试钉住的：`src/control_tests.rs` 的
`every_documented_command_is_one_the_parser_knows` 会读这份文件，表里写的每个动词解析器都
必须认识，下面「实测输出」里的每条命令也必须解析得了。改动词忘了改文档（或反过来），
`cargo test` 就会红。

## 实测输出

```
$ just-open --cmd status
status	1:1	3 行	CRLF	UTF-8	32 B
$ just-open --cmd goto 2
line 2
$ just-open --cmd status
status	2:1	3 行	CRLF	UTF-8	32 B
$ just-open --cmd find TARGET
matches	1
2	6
$ just-open --cmd insert 1 0 ">> "
inserted at 0, caret 2
$ just-open --cmd save
saved
$ just-open --cmd config 只读
只读
$ just-open --cmd syntax rust
txt -> rust
```

## 失败路径

| 情况 | 输出 | 退出码 |
|---|---|---|
| 没有实例 | `没有正在运行的 just-open 实例（…\control.txt）`（stderr） | 2 |
| 端口已死 | `连接不上 just-open（端口 …）；实例可能已经退出` | 2 |
| 令牌不对 | 服务端回 `error: bad token` | 1 |
| 命令不认识 | `error: 不认识这条命令：…` | 1 |
| 命令认识、参数不对 | `error: <这个动词该怎么写>`，例如 `error: goto 需要一个从 1 起的行号：goto 12` | 1 |
| `view` 的标签不是文本 | `error: 这个标签不是文本，view 没有内容；用 tabs 或 status 看它是什么` | 1 |
| 窗口里开着系统对话框（打开/另存为/选文件夹） | `error: a system dialog is open in the window; answer it (or press Esc) and try again` —— **立刻**回答，不等 20 s：UI 线程正卡在对话框里，排队等它没有意义 | 1 |
| 窗口 20 s 未回答 | `error: the window did not answer` | 1 |
| 对只读大文件 `insert`/`replace` | `error: 这个文件是只读的（大文件）…` | 1 |

## 设计约束（为什么这样做）

- **窗口拥有状态**：网络线程从不碰 `App`；请求经 channel 进 UI 线程，在帧开头执行，回复再走回 channel。没有锁，也不会有锁被跨帧持有。
- **空闲也要能应答**：eframe 只在有人请求时才重绘，所以持有控制通道时每 120 ms 请求一次重绘 —— 否则命令要等下一次鼠标移动。
- **控制文件可被删除而自愈**：句柄文件被删掉时，下一帧会重新写出来；否则运行中的实例永远不可达。
- **只绑回环 + 令牌**：令牌写在 `%APPDATA%\just-open\control.txt`，本机其它程序必须先能读这个文件才能驱动编辑器。这不是安全边界，只是防止误触。
- **查找最多等 600 ms**：mapping 由 worker 扫描，而等待发生在 UI 线程；超时就先回答已有结果并标 `搜索中`，不让一个 CLI 命令冻结窗口两秒。
- **对话框期间不排队**：平台的文件对话框阻塞帧，控制线程转发请求只会等满超时。打开对话框的只有 `app/ui/file_dialog.rs` 一处，它置一个进程标志，accept 循环看到标志就直接回上面那句错误——比让读者等 20 s 再得到「没回答」诚实。对话框关掉后标志随之清除，通道立刻恢复。
## 符号大纲

大文件能读却不好找，而完整语法分析是一个这个项目不想要的依赖。所以大纲是**一次行扫描**：
识别 `fn`/`def`/`function`、`struct`/`enum`/`trait`/`class`/`type`/`mod`、`impl`、以及 Markdown 标题
（`#`..`######` 后跟空格）。注释行和 `#include` 不算。

它有明确上限：最多看 20 万行、保留 5000 项、每项文本 120 字符 —— 病态文件也不会变慢。

| 入口 | 行为 |
|---|---|
| 视图 → 符号大纲 | 右侧浮出列表，点一行跳到那一行 |
| `--cmd outline` | 读回 `outline <N>` + 每行 `行号  类型  文本` |
| `--cmd outline on\|off` | 显示/隐藏面板（面板本身也能被终端驱动，便于验证） |

面板的扫描在 worker 线程上跑（ropped 文档读前 32 MB，mapping 直接读文件），帧不等它。

实测：

```
$ just-open --cmd outline        # 当前文件是 src/app/outline.rs（可编辑侧）
outline	11
14	type	pub(crate) enum Kind {
21	impl	impl Kind {
22	fn	pub(crate) fn label(self) -> &'static str {
34	type	pub(crate) struct Entry {
48	fn	pub(crate) fn scan(text: &str) -> Vec<Entry> {
63	fn	fn classify(line: &str) -> Option<Kind> {
124	type	mod tests {
…

$ just-open --cmd outline        # 当前文件是 40 MB 的 .rs（只读侧）
outline	5000
1	fn	fn generated_0() { let x = 0; }
2	fn	fn generated_1() { let x = 1; }
…（5000 是上限）
```

## 设置文件

设置文件也能从终端读写，键就是文件里的键：

```
$ just-open --cmd settings            # 整个 settings.conf 的文本
$ just-open --cmd settings get wrap
false
$ just-open --cmd settings set theme dark
theme = dark
$ just-open --cmd settings set config_for.txt Markdown
$ just-open --cmd settings set config_for.txt     # 空值删掉这条扩展名规则
$ just-open --cmd settings set rule.log.size 16   # 所有 .log 用 16 号字（这里是「扩展名」）
$ just-open --cmd settings get rule.log.size
16
$ just-open --cmd settings set key.wrap ctrl+shift+w   # 换行改用自己习惯的键
$ just-open --cmd settings get nope
error: 没有这个设置：nope     # 退出码 1
```

`set` 立即对当前窗口生效（字号重建字体、主题重绘、换行参数重排），并写入文件。
`rule.<扩展名>.<参数>` 是这种扩展名自己的排版规则，参数名与该配置面板上的键一致；
写错参数名会被忽略，而扩展名里带句点（如 `rule.tar.gz.size`）会被当场拒绝并给出
正确的写法 —— 这里的「扩展名」指文件名的**最后一段**，`x.tar.gz` 的扩展名是 `gz`，
`config_for` 与 `syntax` 同样如此。
`key.<动作> = <组合键>` 改绑一个已有动作的按键，写法如 `ctrl+shift+s`、`alt+left`、`f2`
（`ctrl` / `cmd` / `mod` 是同一个修饰键）；动作名见 `--cmd help` 里列出的那些。写错的动作名或
组合键会被 `set` 拒绝，不会留一个按了没反应的绑。自己绑的键先于内置快捷键判定，所以绑同键
就等于是把那个键从默认那里拿过来。

具体清单以 `just-open --cmd help` 为准：它由 `src/mcp_tools.rs` 的工具表生成，
与 MCP 的 `tools/list` 是同一张表（两条测试保证解析器、帮助、schema 三者一致）。
