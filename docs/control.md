# 终端命令通道

窗口本身可以被命令行观察和驱动。用途不是代替界面，而是**让外部程序（脚本、AI 助手）能问出状态、也能改状态**，不必靠模拟键盘和看截图。

## 用法

```sh
silens --cmd status          # 读窗口现在的状态
silens --cmd goto 1200       # 跳到第 1200 行
silens --cmd find TARGET     # 在当前文件里查找，读回命中行号与列
```

一条命令、一行或若干行回复，字段用制表符分隔，每行以换行结尾；以 `error:` 开头表示失败，退出码非 0。控制通道的**固定头和失败句子都是英文**，不随界面语言改变；配置名、消息和部分用户可见文本仍按界面语言作答。成功答复没有统一的 `ok` 前缀，只有 `keys` 回 `ok<TAB><n>`。

下面的 `<TAB>` 表示一个真正的制表符，不是四个字母。窗口里的状态栏会用 `·` 分隔事实，`status` 则把同样的事实拆成制表符字段。

## 命令

| 命令 | 回复 |
|---|---|
| `status` | 制表符字段：`status`，位置（`1:1`；页面上没有行列时是页面名，如 `Markdown`/`Table`/`Archive`/`Image`）、行数（如 `3 lines`）、`LF`/`CRLF`、事实列（大小 `24 B`、字数 `4 chars`、是否未保存、只读/二进制/多标签/RTL 等），模型与磁盘字节数不同时再跟 `On disk <n> B`。没有编码字段，也没有消息文本；字段固定英文，供脚本解析 |
| `tabs` | 每个标签一行：`序号<TAB>dirty/clean<TAB>配置<TAB>路径`；当前标签序号前有 `*`；没有标签时是 `0<TAB>no open tab` |
| `open <path>` | `<标签数> tabs`；路径不存在回 `error: no such file: …` |
| `goto <line>` | `line <n>`（1 基）；超出范围时是 `line <n> (<原值> is outside 1–<总行数>)`，<n> 是真正落到的行 |
| `find <text>` | `matches<TAB><数量>`（还在扫时多一列 `searching`），其后最多 50 行 `行号<TAB>列`（行 1 基、列 0 基） |
| `matches` | 与 `find` 同形，但不重新搜索 |
| `select <start> <end>` | `selected <start>..<end>`（字节偏移，端点会吸附到字符边界） |
| `insert <row> <column> <text>` | `inserted at <byte>, caret <byte>`；行号 1 基，列是字符列 |
| `replace <query> <text>` | `replaced <n>`（字面量替换全部） |
| `config [name]` | `<规范名>`；不带名字是查询，不认识的配置回 `error: no such configuration: …` |
| `syntax [lang]` | `<扩展名> -> <语言或 auto>`；不带语言是查询，`syntax clear` 清掉该扩展名的固定高亮并回到自动 |
| `outline` | `outline<TAB><总数>`，其后最多 200 行 `行号<TAB>类型<TAB>文本`（符号大纲，见下文） |
| `outline on`／`outline off` | 显示或隐藏符号大纲面板，回 `outline on` 或 `outline off` |
| `lsp` | 语言服务的当前状态，供验收读取：`enabled<TAB>true/false`、`server<TAB>状态<TAB>语言<TAB>命令<TAB>项目<TAB>进度`、`activity<TAB>行<TAB>级别<TAB>消息`、`inlay<TAB>字节<TAB>文本<TAB>类型<TAB>左内边距<TAB>右内边距`、`signature<TAB>活动重载<TAB>重载数<TAB>标签`、`popup<TAB>类型<TAB>项数<TAB>查询<TAB>选中项` 与 `popup_item` 行；最近的提示（`notice<TAB>是否错误<TAB>文本`）；没有启用的服务或弹窗时只回 `enabled<TAB>false` 等现有状态行 |
| `history [n]` | 每条消息一行 `error` 或 `info` 加制表符再加文本，最新在前（默认 20 条）；没有消息时是 `0<TAB>no messages yet` |
| `lang <code>` | `lang = <当前语言代码>`；`auto` 跟随系统，可用代码见 `silens --cmd lang` |
| `settings` | 整个设置文件的文本（含预设层叠加后的有效值）；末尾另附 `# from presets:` 注释段，逐行写 `# <键> from <预设>` |
| `settings get <key>` | `<值>`；值由预设给出时再跟一个制表符和预设名；没有这个键回 `error: no such setting: …` |
| `settings set <key> <value>` | `<key> = <value>`；不带值就是清除；非法值回 `error: that value will not do: …`，不存在的键回 `error: no such setting: …` |
| `theme [name]` | 当前调色板：每行 `名字<TAB>#rrggbb`（半透明时是 `#rrggbbaa`），共 24 个名字；给名字只答那一项。名字与包文件（`docs/themes/*.conf`）同一套拼写，`bg`/`panel`/`fg` 旧别名也认；不认识的回 `error: no such colour: …` |
| `icons` | 第一行 `icons<TAB><n>`，随后每行一个图标名 |
| `undo` | `undo caret <字节> dirty`（或 `clean`） |
| `redo` | `redo caret <字节> dirty`（或 `clean`） |
| `typography` | `<配置名> size <数> wrap <0|1>` |
| `typography <key> <value>` | 同上；可改 `size`、`font`、`wrap`，其它键回 `error: no such parameter: …` |
| `save` | `saved`；被外部修改确认拦下或文件不可写时回 `error: …` |
| `close` | `closed`；未保存回 `error: this tab has unsaved changes; save before closing`，没有标签回 `error: no open tab` |
| `fold [line]` | `folds <n> rows hidden <m>`；1 基行，省略用光标行，已折叠则该块展开 |
| `unfold` | `unfolded <n>`（展开的折叠数） |
| `read [from] [to]` | 文本本身：1 基闭区间行号；省略就是读到末尾。一次最多 4000 行 |
| `tab <index>` | `tab <index>`；0 基，与 `tabs` 一致；越界回 `error: there is no tab <index> (there are <n>)` |
| `profiles` | 每个预设一行：`名称<TAB>已挂载/可挂载<TAB>随程序提供/自己写的<TAB>键数<TAB>说明`；没有就答 `0<TAB>no presets` |
| `attach <name>` | `mounted: a, b`（新挂的排最后，因此可覆盖先前挂的值），立即生效 |
| `detach <name>` | `mounted: …`；只从挂载表里去掉，文件保留 |
| `remove <name>` | `removed <name>`；删除自己写的预设并卸载。随程序提供的只能 `detach` |
| `syntaxes` | 每个语法包一行：`语法名<TAB>随程序提供/自己放的<TAB>路径`；解析失败的名字是 `—` |
| `packs` | 每个导入过的包一行：`名字<TAB>说明<TAB>N presets, M syntaxes`；没有就答 `0<TAB>no imported packs` |
| `pack import <路径>` | 导入包；配置落到 `profiles/`，语法落到 `syntaxes/`，包本身留在 `manifests/` 里作记录 |
| `pack export <名字> <路径>` | 把导入过的包原样写回一个文件，可以交给别人 |
| `pack remove <名字>` | 删掉这个包以及它放下的那些文件（只删它自己在清单里写过的） |
| `quit` | `bye`，窗口在下一帧关闭（有未保存内容时照例先问） |
| `keys <spec>` | `ok<TAB><n>`：把 `spec` 排成的按键送进窗口，一帧一个，像读者亲手按。裸字符逐个输入（`4C` 是 `4` 再 `C`），组合键写 `C-x` `A-x` `S-x`，名字键写 `Enter` `Esc` `Tab` `Space` `Backspace` `Delete` 等 |
| `view` | JSON：界面最近一帧画了什么——可见行的文字、被选中的列段（`sel`/`other_sel`）、主光标与其他光标所在的行列（`caret`/`other_caret`） |

旧名字照常可用：`config 纯文本` 与 `config 高亮` 都落到「默认」。

`keys` 是为验收准备的：桌面自动化发不出大写字母、`(` `)` `&` 这些键，而 Helix 模式一半的命令要靠它们。一帧一个键是刻意的——开提示行的键要独占一帧，下一个键才会落到提示行里，和读者的手指一样。例：`silens --cmd keys "x4C"` 让当前行被选中后往下复制四行。

`close` 和 `quit` 不会替你回答未保存确认卡：控制调用者没有窗口可点，`close` 直接拒绝有未保存改动的标签，`quit` 仍走窗口自己的确认路径。

这张表不是注释，是被测试钉住的：`src/runtime/control_tests.rs` 的
`every_documented_command_is_one_the_parser_knows` 会读这份文件，表里写的每个动词解析器都必须认识，下面「实测输出」里的每条命令也必须解析得了。改动词忘了改文档（或反过来），`cargo test` 就会红。

## 实测输出

下面的 `\t` 和 `<TAB>` 都表示制表符；实际输出里是真正的制表符。

```
$ silens --cmd status
status<TAB>1:1<TAB>3 lines<TAB>LF<TAB>24 B<TAB>4 chars
$ silens --cmd goto 2
line 2
$ silens --cmd status
status<TAB>2:1<TAB>3 lines<TAB>LF<TAB>24 B<TAB>4 chars
$ silens --cmd find TARGET
matches<TAB>1
2<TAB>6
$ silens --cmd insert 1 0 ">> "
inserted at 0, caret 2
$ silens --cmd save
saved
$ silens --cmd config 只读
只读
$ silens --cmd syntax rust
txt -> rust
```

## 失败路径

| 情况 | 输出 | 退出码 |
|---|---|---|
| 没有实例 | `no running silens instance (<control.txt 的路径>)`（stderr） | 2 |
| 端口已死 | `cannot reach silens (port …); the instance may have exited`（stderr） | 2 |
| 令牌不对 | 服务端回 `error: bad token` | 1 |
| 命令不认识 | `error: unknown command: <整行>` | 1 |
| 命令认识、参数不对 | `error: <这个动词该怎么写>`，例如 `error: goto needs a line number from 1: goto 12` | 1 |
| `view` 的标签不是文本 | `error: this tab is not text, so view has nothing to show; use tabs or status to see what it is` | 1 |
| 窗口里开着系统对话框（打开/另存为/选文件夹） | `error: a system dialog is open in the window; answer it (or press Esc) and try again` —— **立刻**回答，不等 20 s | 1 |
| 窗口 20 s 未回答 | `error: the window did not answer` | 1 |
| 对只读大文件 `insert`/`replace` | `error: this file is read-only (large file); insert is not available`（或 `replace is not available`） | 1 |

## 设计约束（为什么这样做）

- **窗口拥有状态**：网络线程从不碰 `App`；请求经 channel 进 UI 线程，在帧开头执行，回复再走回 channel。没有锁，也不会有锁被跨帧持有。
- **空闲不空转**：控制线程收到请求时唤醒窗口并请求一帧，回答完就停；没有命令、没有输入时窗口不因控制通道而每 120 ms 重绘。
- **控制文件可被删除而自愈**：句柄文件被删掉时，下一帧会重新写出来；否则运行中的实例永远不可达。
- **只绑回环 + 令牌**：令牌写在 `%APPDATA%\silens\control.txt`，本机其它程序必须先能读这个文件才能驱动编辑器。这不是安全边界，只是防止误触。
- **查找最多等 600 ms**：mapping 由 worker 扫描，而等待发生在 UI 线程；超时就先回答已有结果并标 `searching`，不让一个 CLI 命令冻结窗口两秒。
- **对话框期间不排队**：平台的文件对话框阻塞帧，控制线程转发请求只会等满超时。打开对话框的只有 `app/ui/launch/file_dialog.rs` 一处，它置一个进程标志，accept 循环看到标志就直接回上面那句错误——比让读者等 20 s 再得到「没回答」诚实。对话框关掉后标志随之清除，通道立刻恢复。

## 符号大纲

大文件能读却不好找，而完整语法分析是一个这个项目不想要的依赖。所以大纲是**一次行扫描**：
识别 `fn`/`def`/`function`、`struct`/`enum`/`trait`/`class`/`type`/`mod`、`impl`、以及 Markdown 标题
（`#`..`######` 后跟空格）。注释行和 `#include` 不算。

它有明确上限：最多看 20 万行、保留 5000 项、每项文本 120 字符 —— 病态文件也不会变慢。
`--cmd outline` 只列前 200 项。

| 入口 | 行为 |
|---|---|
| 视图 → 符号大纲 | 右侧浮出列表，点一行跳到那一行 |
| `--cmd outline` | 读回 `outline<TAB><N>` + 每行 `行号<TAB>类型<TAB>文本` |
| `--cmd outline on` / `outline off` | 显示/隐藏面板 |

面板的扫描在 worker 线程上跑（映射视图读前 32 MB，其他模式直接读文件），帧不等它。

实测：

```
$ silens --cmd outline
outline<TAB>3
1<TAB>fn<TAB>fn main() {
4<TAB>struct<TAB>struct Config {
9<TAB>mod<TAB>mod tests {
```

## 设置文件

设置文件也能从终端读写，键就是文件里的键：

```
$ silens --cmd settings            # 整个 settings.conf 的文本
$ silens --cmd settings get wrap
false
$ silens --cmd settings set theme dark
theme = dark
$ silens --cmd settings set config_for.txt Markdown
$ silens --cmd settings set config_for.txt     # 空值删掉这条扩展名规则
$ silens --cmd settings set rule.log.size 16   # 所有 .log 用 16 号字（这里是「扩展名」）
$ silens --cmd settings get rule.log.size
16
$ silens --cmd settings set key.wrap ctrl+shift+w   # 换行改用自己习惯的键
$ silens --cmd settings get nope
error: no such setting: nope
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

具体清单以 `silens --cmd help` 为准：它由 `src/mcp/mcp_tools.rs` 的工具表生成，
与 MCP 的 `tools/list` 是同一张表（两条测试保证解析器、帮助、schema 三者一致）。
