# 终端命令通道

窗口本身可以被命令行观察和驱动。用途不是代替界面，而是**让外部程序（脚本、AI 助手）能问出状态、也能改状态**，不必靠模拟键盘和看截图。

## 用法

```sh
just-open --cmd status          # 读窗口现在的状态
just-open --cmd goto 1200       # 跳到第 1200 行
just-open --cmd find TARGET     # 在当前文件里查找，读回命中行号与列
```

一条命令、若干行回复、制表符分隔；`error:` 开头表示失败，退出码非 0。

## 命令

| 命令 | 回复 |
|---|---|
| `status` | `<行>:<列>  ·  <总行数> 行  ·  <编码>  ·  <BOM/CRLF>  ·  <大小>` 后接一列文件事实 |
| `tabs` | 每个标签一行：`序号  脏/净  配置  路径` |
| `open <path>` | `ok <标签数>`；已打开的文件会切过去 |
| `goto <line>` | `ok line <n>`（1 基） |
| `find <text>` | `matches  <数量>[  搜索中]`，其后每行一个 `行号  列`（最多 50 条） |
| `matches` | 同上，但不重新搜索——长文件还在扫时用它接着问 |
| `select <start> <end>` | `ok selected <start>..<end>`（字节偏移，与 `find` 同一坐标系） |
| `insert <row> <column> <text>` | `ok inserted at <byte>, caret <byte>`；行号 1 基，列是字符列 |
| `replace <query> <text>` | `ok replaced <n>`（字面量替换全部） |
| `config <name>` | `ok <规范名>`；不认识的名字报 `error:` |
| `syntax <lang>` | `ok <后缀> -> <语言>`；空语言清除设置并回到自动 |
| `save` | `ok saved` |
| `fold [line]` | `ok folds <n> rows hidden <m>`；1 基行，省略用光标行，已折叠则该块展开。块的边界按后缀的规则算：Rust/JSON 数花括号，Python/YAML 按缩进，Ruby/Lua/Elixir 认 `def`…`end` |
| `unfold` | `ok unfolded <n>`（打开的折叠数） |
| `read [from] [to]` | 文本本身：从第 `from` 行（1 基）到第 `to` 行，省略就是读到末尾。一次最多 4000 行，截断时末行是 `[已截断：只给了第 a–b 行，共 n 行]`；越界报 `error: 没有第 n 行` |
| `tab <index>` | `ok tab <index>`；0 基，与 `tabs` 的序号一致，越界报 `error:` |
| `profiles` | 每个配置包一行：`名称  已挂载/可挂载  随程序提供/自己写的  键数  说明` |
| `attach <name>` | `mounted: a, b`（新挂的排最后，因此可覆盖先前挂的值），立即生效 |
| `detach <name>` | `mounted: …`；只从挂载表里去掉，文件保留 |
| `remove <name>` | `removed <name>`；删除自己写的配置包并卸载。随程序提供的只能 `detach` |
| `syntaxes` | 每个语法包一行：`语法名  随程序提供/自己放的  路径`；解析失败的名字是 `—` |
| `packs` | 每个导入过的配置包一行：`名字  说明  N profiles, M syntaxes`；没有就答 `no packs` |
| `pack import <路径>` | `imported <名字>: N profiles, M syntaxes`。配置落到 `profiles/`，语法落到 `syntaxes/`，包本身留在 `manifests/` 里作记录 |
| `pack export <名字> <路径>` | 把导入过的包原样写回一个文件，可以交给别人 |
| `pack remove <名字>` | 删掉这个包以及它放下的那些文件（只删它自己在清单里写过的） |
| `close` | `ok closed` |
| `quit` | `ok bye`，窗口在下一帧关闭（有未保存内容时照例先问） |
| `keys <spec>` | `ok <n>`：把 `spec` 排成的按键送进窗口，一帧一个，像读者亲手按。裸字符逐个输入（`4C` 是 `4` 再 `C`），组合键写 `C-x` `A-x` `S-x`，名字键写 `Enter` `Esc` `Tab` `Space` `Backspace` `Delete`；认不出的键报 `error:` |
| `view` | JSON：界面最近一帧画了什么——可见行的文字、被选中的列段（`sel`/`other_sel`）、主光标与其他光标所在的行列（`caret`/`other_caret`）。它和绘制用的是同一套映射，所以"实际对、显示错"这类问题可以直接断言 |

旧名字照常可用：`config 纯文本` 与 `config 高亮` 都落到「默认」。

`keys` 是为验收准备的：桌面自动化发不出大写字母、`(` `)` `&` 这些键，而 Helix 模式一半的
命令要靠它们。一帧一个键是刻意的——开提示行的键要独占一帧，下一个键才会落到提示行里，
和读者的手指一样。例：`just-open --cmd keys "x4C"` 让当前行被选中后往下复制四行。

## 实测输出

```
$ just-open --cmd status
1:1  ·  3 行  ·  UTF-8  ·  CRLF  ·  32 B
$ just-open --cmd goto 2
ok line 2
$ just-open --cmd status
2:1  ·  3 行  ·  UTF-8  ·  CRLF  ·  32 B
$ just-open --cmd find TARGET
matches	1
2	6
$ just-open --cmd insert 1 0 ">> "
ok inserted at 0, caret 2
$ just-open --cmd save
ok saved
$ just-open --cmd config 只读
ok 只读
$ just-open --cmd syntax rust
ok txt -> rust
```

## 失败路径

| 情况 | 输出 | 退出码 |
|---|---|---|
| 没有实例 | `没有正在运行的 just-open 实例（…\control.txt）`（stderr） | 2 |
| 端口已死 | `连接不上 just-open（端口 …）；实例可能已经退出` | 2 |
| 令牌不对 | 服务端回 `error: bad token` | 1 |
| 命令不认识 | `error: 不认识这条命令：…` | 1 |
| 窗口 20 s 未回答 | `error: the window did not answer` | 1 |
| 对只读大文件 `insert`/`replace` | `error: 这个文件是只读的（大文件）…` | 1 |

## 设计约束（为什么这样做）

- **窗口拥有状态**：网络线程从不碰 `App`；请求经 channel 进 UI 线程，在帧开头执行，回复再走回 channel。没有锁，也不会有锁被跨帧持有。
- **空闲也要能应答**：eframe 只在有人请求时才重绘，所以持有控制通道时每 120 ms 请求一次重绘 —— 否则命令要等下一次鼠标移动。
- **控制文件可被删除而自愈**：句柄文件被删掉时，下一帧会重新写出来；否则运行中的实例永远不可达。
- **只绑回环 + 令牌**：令牌写在 `%APPDATA%\just-open\control.txt`，本机其它程序必须先能读这个文件才能驱动编辑器。这不是安全边界，只是防止误触。
- **查找最多等 600 ms**：mapping 由 worker 扫描，而等待发生在 UI 线程；超时就先回答已有结果并标 `搜索中`，不让一个 CLI 命令冻结窗口两秒。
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
$ just-open --cmd settings set config_for.txt     # 空值删掉这条后缀规则
$ just-open --cmd settings set rule.log.size 16   # 所有 .log 用 16 号字
$ just-open --cmd settings get rule.log.size
16
$ just-open --cmd settings set key.wrap ctrl+shift+w   # 换行改用自己习惯的键
$ just-open --cmd settings get nope
error: 没有这个设置：nope     # 退出码 1
```

`set` 立即对当前窗口生效（字号重建字体、主题重绘、换行参数重排），并写入文件。
`rule.<后缀>.<参数>` 是后缀自己的排版规则，参数名与该配置面板上的键一致；写错参数名会被忽略。
`key.<动作> = <组合键>` 改绑一个已有动作的按键，写法如 `ctrl+shift+s`、`alt+left`、`f2`
（`ctrl` / `cmd` / `mod` 是同一个修饰键）；动作名见 `--cmd help` 里列出的那些。写错的动作名或
组合键会被 `set` 拒绝，不会留一个按了没反应的绑。自己绑的键先于内置快捷键判定，所以绑同键
就等于是把那个键从默认那里拿过来。

具体清单以 `just-open --cmd help` 为准：它由 `src/mcp_tools.rs` 的工具表生成，
与 MCP 的 `tools/list` 是同一张表（两条测试保证解析器、帮助、schema 三者一致）。
