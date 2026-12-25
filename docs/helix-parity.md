# Helix keys in silens

`key.mode = helix` (or `视图 → 键位 → Helix`) makes the editor read keys the way
[Helix](https://helix-editor.com) does. This file says what matches `hx 25.07.1`, what is
simplified, and what is deliberately absent, section by section against `hx --tutor`.

The rule used throughout: the cursor in normal mode **is** a one-character selection, `w`/`b`/`e`
extend that selection, and `d`/`c`/`y` act on it. A key that only moves a bare caret would be
wrong here even if it looks familiar from vim.

## Matches hx

| tutor | keys | notes |
|---|---|---|
| 1.1 | `h` `j` `k` `l` | moving collapses the selection back to one character; `j`/`k` aim by DISPLAY cells, not characters (`src/app/view/wrap/visual_width.rs`), and a short line passed through keeps the goal column, the way hx's `move_vertically` keeps `old_visual_position` |
| 1.2–1.4 | `x` `d` | `x` takes the whole line through its line break (hx's linewise range, marked on the range); `<n>x` takes `n` lines, and a second press grows the block instead of starting over; `c` on such a range deletes it and opens a line above, so `x c` leaves an empty line and not a joined one |
| 1.5 | `i` `a` `I` `A` `o` `O` `Esc` | `Esc` returns to normal mode |
| 2.1 | `w` `b` `e` | word motions extend from the anchor (`extend_word_impl` puts the head on the word motion's cursor, so `b` from mid-word still covers the character under the cursor); `W` `B` `E` use WORDs (whitespace only) |
| 3.x | digits, `;`, `X`, `v` | counts, collapse onto the selection's cursor, select mode; `X` is the whole lines the selection touches (`extend_to_line_bounds`), not an upward extension; `v` only switches mode — hx's normal mode is already one character wide, so this port gives an empty range that one character and leaves a range that already covers text alone |
| 4.1 | `u` `U` `Alt-u` `Alt-U` | undo / redo; one command and the typing it starts are ONE step (`c…Esc`, `o…Esc`, `A…Esc`), because the insert session opens before the command edits rather than after; `Alt-u` / `Alt-U` are hx's `earlier` / `later` and say `Already at oldest change` / `Already at newest change` when they run out |
| 4.2 | `y` `p` `P` | yank keeps the selection; `p` pastes after it |
| 6.x | `f` `F` `t` `T` | in-line find; the selection runs from where the cursor was through the character it found, and `t` stops before it |
| — | `Alt-.` | runs the last motion again; hx only stores the motions it registers, so here that is `f` / `t` — word moves are not repeatable |
| — | `_` | trims the blanks off both ends of every selection (`trim_selections`); a range that is empty or all blanks is dropped, a reversed selection stays reversed, and the primary lands on the trimmed range that still covers the old one (else the last) |
| 7.x | `J` `>` `<` | join lines, indent / dedent the lines the selection covers |
| 8.1 | `"` | picks the register the next command writes or reads, and opens hx's "Select register" card |
| 9.x | `gg` `G` `gh` `gl` `gs` `gn` `gp` | file start / end, line start / end, first non-blank, next / previous buffer; `<n>gg` is goto-line, the way hx's `goto_file_start_impl` hands a count to `goto_line_impl` |
| 10.x | `%` | whole file |
| — | `R` | write the yank over the selection, then select what was written |
| — | `~` `` ` `` | switch the case of the selection / make it lowercase, touching no other character |
| 10.x | `/` `?` `n` `N` | search forward / backward with a regex on the prompt row, smart case; `n` repeats, `N` reverses; in select mode `n` appends the match as another selection (hx's `Movement::Extend`) instead of moving the set |
| — | `Ctrl-a` `Ctrl-x` | bump the digit the cursor sits on by `1`, `Ctrl-x` the other way; a count multiplies the step |
| — | `Ctrl-b` `Ctrl-f` `Ctrl-u` `Ctrl-d` | move the cursor a page up / down, or half a page |
| — | `Alt-;` `Alt-:` `Alt-,` `Alt--` `Alt-_` | flip a selection, make it point forward, drop the primary one, merge them all, merge the touching ones |
| — | `Alt-x` `Alt-C` `Alt-J` `` Alt-` `` `Alt-d` `Alt-c` | shrink a selection to whole lines, copy it a line up, join the lines it covers with spaces, upper-case it, delete / change it without yanking |
| — | `Alt-*` | puts the selection into the search register, escaped, and says so on the prompt row; `n` then finds the next one |
| — | `Alt-(` `Alt-)` | hand each selection the text of its neighbour, so a column of selections rotates what it holds; `Alt-)` gives each selection the next one's text (hx's forward rotate) and `Alt-(` the previous one's |
| — | `(` `)` | hand the primary role to the next / previous selection; the text and the ranges do not move |
| — | `&` | pad each column of selections so their heads line up; a selection that spans rows is refused |
| — | `Ctrl-o` `Ctrl-i` | walk the jumplist back to where the last jump started, and forward again |
| — | `z c` `z o` `z a` `z M` `z R` | close / open / toggle the fold on the caret's line, then close or open every fold in the file; the caret stays put, and a block folded inside another comes back folded when the outer one is opened |
| — | `Ctrl-c` | comments out the lines the selections cover, or takes the comments back |
| — | `Q` `q` | `Q` records the keys that follow into the register the `"` prefix named (`@` when there is none), `q` replays that register's text; a recording keeps the text typed in insert mode and the `Esc` that ends it, so a replayed `c …` types the same text and leaves insert mode where the recording did |
| — | `r` | replaces every character the selection covers with the one typed next, then selects what it wrote; `r` on a whole line turns the line break over too |
| — | `.` | types the last inserted text again where the cursor is, one insert session at a time, so `A!Escj.` gives a second `!` |
| — | `mi` `ma` | delete the range inside the brackets around the cursor, or the range including them (`helix_match.rs` reuses hx's pair table) |
| — | `ms` | surround the selection with a pair; the key after `ms` picks it (`(`, `[`, `"`, …) |
| — | `C` `,` | `C` copies the selection onto the next line and keeps both; `,` drops every selection but the primary |
| — | `s` | selects every match of the pattern — hx's regex, compiled the way hx compiles it — inside the selection; the prompt row says `select:` |
| — | `K` `A-K` | keep / remove the selections whose own text matches the pattern typed after `keep:` / `remove:` |
| — | `S` `A-s` | splits every selection on the pattern typed after `split:`; an empty pattern is a no-op, as in hx; `A-s` splits on the line endings with no prompt |
| — | `Space` | opens the prefix card (open file, switch tab, save, undo, redo); the key printed on a row picks it |
| — | `:` | names a command for the whole editor (`:w`, `:wq`, `:q`, `:q!`, `:qa`, `:wa`, `:open`), with a completion card |

## 状态栏与提示行

hx 的状态栏是两行：一行说状态，一行放还没凑齐的按键。抄的是这个结构，但上下位置按读者要求调过：
**输入/提示行在状态栏之上**，中间留一条缝（`theme::PROMPT_GAP`），状态栏在最底下，计数缓冲区放在状态栏的
中间。

- 模式写成三字母代号 `NOR` / `SEL` / `INS`，中文名放在悬停提示里（`src/configure/plain/strip.rs`）。
- 右侧数选区，写法照抄 hx 的 `render_selections`（`helix-term/src/ui/statusline.rs:333-347`）：
  只有一个选区时写 `1 sel`，多个时写 `主序号/总数 sels`（例如 `CC` 之后是 `3/3 sels`）。主序号是
  把主选区和 `others` 按文档顺序排回去后的位置，所以 `,`（只留主选区）会回到 `1 sel`。
- 还没凑齐的按键（计数 `3`、计数加前缀 `2g`、`m`/`ms`、`"`）画在**状态栏中间**（`status_strip.rs` 的
  `painter().text(status.center(), …)`，用强调色）；输入行本身（`:`、`/`、`?`、`select:`、`split:`、
  `keep:`、`remove:`、`file:`）画在状态栏上方那一行的左边缘（`src/configure/plain/hints.rs`），提示句子右对齐。
  这一行空着时也保留（`theme::PROMPT_H` + `PROMPT_GAP`），否则打字中途出现会把正文顶一下；两张条带合起来
  的高度是 `theme::STRIPS_H`，卡片就贴着它上面画。
- 前缀不能吞掉计数：`2g` 要一直等到第二个键才把它交给命令（`Helix::pending_text`、`Helix::feed` 里的 `count` 保留）。
- **一帧只认一次按键**：一帧里可能挤进好几个字符（键比重绘快，或者键盘同时送来键事件和它的文本），
  hx 一次按键查一次表，所以这里也一次只解析一个（`src/configure/plain/keys/chords/helix_burst.rs`），剩下的留给下一趟。
  不分趟时 `m` 后紧跟的 `i` 会绕过"前缀拥有它后面那个键"的规矩，直接把同一帧里的 `i` 当 `insert`——
  `mi[` 实测会进插入模式、把 `[` 打进正文。同理 `gw` 的第二个字母也不会被 `document_keys` 抢走。
- 选区类提示（`select:` / `split:` / `keep:` / `remove:`）和 `:`、`search:`、`file:`、`"` 一样都
  落在这一行，同一时刻只有一个活着（`src/configure/plain/keys/core/helix_gate.rs` 的 `prompt_line`）；卡片（`Space`、
  寄存器、`:` 补全、文件选择器）则停在这两行的正上方，和 hx 的 autoinfo 卡贴着状态栏一样。
- 有意的不同：位置读数（`行:列 · N 行`）仍在左边，hx 在右边；`--cmd status` 的输出保持原样，免得命令行和 MCP 的答复跟着界面一起变。

## 写入类命令把光标留在写进去的文本上

实测（hx 25.07.1，tmux 里送键、`capture-pane` 读状态栏、`:wq` 后用 `od -c` 读缓冲区）：

| text | keys | 之后 | status | 结论 |
|---|---|---|---|---|
| `abc def` | `ywp` | `abc adef` | `1:5` | `p` 之后选中的是自己粘进去的 `a` |
| `abc def` | `yP` | `aabc def` | `1:1` | `P` 同理，落在插入处 |
| `ab` | `lyhR` | `bb` | `1:1` | `R` 覆盖一个字符（选区宽度），写完选中的是写入的文本 |
| `abc def` | `~` | `Abc def` | `1:1` | 只动选区的第一个字符 |
| `abc def` | `vl~` | `ABc def` | `1:2` | 选区宽度不变 |
| `ABc def` | `` ` `` | `aBc def` | `1:1` | 只改选区，不是整行 |

所以 `p`/`P`/`R` 之后的范围是"写进去的那段文本"，不是它后面的位置——差一列就会让紧跟着的 `d`
多删一个字符。

## 查找：`/` `?` `n` `N`

实测（hx 25.07.1，tmux 100x20 里送键，状态栏第 19 行、提示行第 20 行；回车后再按 `d`，用 `od -c`
读缓冲区，删掉的字节就是命中的范围）：

| text | keys | status | 按 `d` 之后 | 结论 |
|---|---|---|---|---|
| `one two one` | `/two` ⏎ | `1:7` | `one  one` | 从光标往后找，`two` 是 4..7 |
| `one two one` | `/one` ⏎ | `1:11` | `one two ` | 不落在光标下的那个，跳到第二个 `one` |
| `one two one` | `llllllll` `/one` ⏎ | `1:3` | ` two one` | 后面没有就绕回开头，并在提示行说 `Wrapped around document` |
| `one two one` | `?one` ⏎ | `1:11` | `one two ` | `?` 从光标往前找，前面没有就绕到最后一个 |
| `one two one` | `/ONE` ⏎ | `1:1` | `ne two one` | 查询里有一个大写字母就整词区分大小写（smart case），没命中就原地不动、提示行为空 |
| `a b a b` | `/a` ⏎ `n` | `1:1` | ` b a b` | `n` 沿上次的方向再来一次，跑到头就绕回 |
| `a b a b` | `/a` ⏎ `N` | `1:1` | ` b a b` | `N` 反向再来一次 |

查询是**正则**，和 hx 一样：hx 的 `/` 走 `ui::raw_regex_prompt`（`helix-term/src/ui/mod.rs`），
用 `case_insensitive(smart_case)` 与 `multi_line(true)` 建 `rope::Regex`，命中交回
`search_impl`（`commands.rs:2133`）——从主选区 `to()` 的下一个字符往后找，`?` 从 `from()` 的前一个
字符往前找，找不到就绕回另一端并在提示行说明；模式编译不过时 hx 弹 `invalid-regex` 并把选区还原，
这版把编译错误原文写在提示行、选区不动。

命中的那一格会落在页面中间：hx 搜完把命中拉到视口中部，这版在 src/configure/plain/keys/core/helix_centre.rs 里挂一个
一次性请求，由 viewer_follow::scroll_to_caret 的 centre 分支取走。
所以 `\d+`、`\w+`、`o.e` 都是模式；`(?m)` 让 `^`/`$` 落在每一行的边界上，`^` 在文档最开头产生的
空命中会被丢掉（hx 的 `end == 0` 分支）。smart case 由 `src/configure/plain/keys/text/helix_regex.rs` 的 `compile` 决定：
查询里只要有一个大写字母就是区分大小写的。

实现落在 `src/configure/plain/keys/text/helix_search.rs`（`scan` / `target` / `submit`）和 `src/configure/plain/keys/core/helix_run.rs`
（提示行接管按键、`n`/`N` 的重放），表里的每个用例都在 `src/configure/plain/keys/text/helix_search_tests.rs` 与
`src/gui/commands/gui_command_tests.rs`（正则与坏模式两条）里有对应的一条。

## 重复上一个运动：`Alt-.`

hx 把 `A-.` 绑在 `repeat_last_motion` 上（`helix-term/src/keymap/default.rs:20`），
`Editor::repeat_last_motion` 把上一次 `apply_motion` 存下的动作再跑一次，按计数跑几遍
（`helix-view/src/editor.rs:1273-1285`）。关键点：只有走 `apply_motion` 的命令会被存下来，
`w`/`b`/`e` 的 `move_word_impl` 直接 `set_selection`，所以词移动重复不了；本项目映射到的键里
只有 `f`/`t` 会存（`src/configure/plain/keys/chords/helix_repeat.rs`）。

同时量了 `f` 的选区宽度：hx 的选择从原光标一直含到落点那个字符，`t` 不含。实测（pty，
`d` 删掉的范围就是选区的宽度）：

| text | keys | 之后 | 结论 |
|---|---|---|---|
| `abc.def` | `f . d` | `def` | `f.` 选中 `abc.`（0..4），连落点一起 |
| `abc.def` | `t . d` | `.def` | `t.` 选中 `abc`（0..3），不含落点 |
| `a.b.c` | `f . A-. d` | `ac` | 重复从上次的落点继续找，选中 `.b.`（1..4） |

真键盘上 `A-.` 会同时送来两件事：带 Alt 的 `Key::Period`（`helix_chords` 读成重复命令）和一条
`Text(".")` 文本事件。早先文本收集器不看修饰键，于是重复命令跑完又被补上一个 `.`，看起来和普通
`.` 一模一样。现在字符收集只收不带 Alt 的文本（`src/configure/plain/keys/core/helix_run.rs`），并有帧测试
`gui_strip_tests::alt_period_does_not_type_a_dot` 守住这条。
| `a.b.c` | `f . A-. A-. d` | `ac` | 再往后没有点，原地不动 |

## 数字加减：`Ctrl-a` `Ctrl-x`

hx 把这两个键绑在 `increment` / `decrement` 上（`helix-term/src/keymap/default.rs:337-338`）。
实测（hx 25.07.1，`v 1234` / `v 41` / `v 9` 等，光标位置逐个试）：

| text | 光标在 | keys | 之后 | status |
|---|---|---|---|---|
| `v 1234` | `1` | `Ctrl-a` | `v 2234` | `1:3` |
| `v 1234` | `2` | `Ctrl-a` | `v 1334` | `1:4` |
| `v 41` | `1` | `Ctrl-x` | `v 40` | `1:4` |
| `v 9` | `9` | `Ctrl-a` | `v 10` | `1:4` |
| `v 0` | `0` | `Ctrl-x` | `v -1` | `1:4` |
| `v 1` | `1` | `9` `Ctrl-a` | `v 10` | `1:4` |
| `v 5` | `5` | `7` `Ctrl-x` | `v -2` | `1:4` |
| `v a9` | `a` | `Ctrl-a` | 不变 | `1:3` |
| `v -5` | `-` | `Ctrl-a` | 不变 | `1:3` |

读出来的规矩：动的只是光标所在的那**一个**数字，不是它所属的整数（`1234` 在 `2` 上按一下是
`1334`，不是 `1235`）；替换的是那一个字符，所以 `9`+1 变成两字符的 `10`、`0`-1 变成 `-1`，光标落在
写进去的最后一个字符上（列号因此停在 `1:4`）；光标不在 ASCII 数字上（包括负号）就什么都不做；
前面的计数乘进这一步（`7` 之后 `Ctrl-x` 在 `5` 上是 `-2`）。

实现落在 `src/configure/plain/keys/navigation/helix_number.rs`（`bump`），由 `helix_run::keys` 在 `Event::Key` 上接管
Ctrl-A / Ctrl-X——它们不携带文本，翻译器的字符表看不到，所以必须在收集按键的那一层拦。表里的每条
都在 `src/configure/plain/keys/navigation/helix_number_tests.rs`（纯函数）和 `src/gui/chrome/gui_status_tests.rs`（整帧）里各有一条断言。

一处平台层面的坑（`src/configure/plain/keys/chords/helix_chords.rs`、`src/gui/commands/gui_shortcut_tests.rs`）：真实的 `Ctrl-x` / `Ctrl-c`
根本到不了按键层。egui-winit 在 `is_cut_command` / `is_copy_command` 里把"Ctrl 且**不带** Shift"的
`X`/`C`/`V` 直接改写成 `Event::Cut` / `Event::Copy` / `Event::Paste`，键事件不再产生——所以
`Ctrl-x` 看上去毫无反应，而 `Ctrl-Shift-X` 却能把数字减一（它带 Shift，不匹配那条改写规则，
以普通键事件到达）。现在这两类事件也进 chord 表：`Event::Cut` 是 `Ctrl-x`，`Event::Copy` 是
`Ctrl-c`。

同一件事的另一半：经典编辑器的 Ctrl 快捷键表在 helix 模式下不再整行关闭，而是逐键让出
（`src/app/ui/menus/actions.rs::handle_keys` 的 `classic(...)` 问 `src/configure/plain/keys/helix_owns.rs`）。
hx 自己绑定过的键归 hx——`C-f`/`C-b` 翻页、`C-u`/`C-d` 半页、`C-o`/`C-i` 跳转表、`C-a`/`C-x` 数字、
`C-c` 注释，插入态另有 `C-w`/`C-d`/`C-r` 一组——其余的保存、快速打开、新建、重命名、关闭、撤销
照常生效。整行关掉的那段时间里 helix 用户连保存键都没有，保存、打开、新标签只能走 `:` 与菜单，
那是陷阱不是模式。

唯一被两边共用的是 `Ctrl-S`：hx 的 `save_selection` 仍然把当前选区压进跳转表，窗口的保存同时
发生——一个只记位置，一个只写字节，不会互相破坏。`C-o` 因此仍能回到 `gg`、`G`、`:行` 推入的点。

两处刻意的取舍：

- 提示行和"打了一半的命令"共用状态栏下那一行——hx 也是同一行，所以 `/` 的查询、`2g`、`Wrapped
  around document` 这类消息不会互相抢位置，也不需要第二个横条。
- 消息文本照抄 hx 的英文原文（`Wrapped around document`、`No more matches`），因为它们是提示行
  的内容而不是界面文案；一次查找不算修改，不会把文件标脏。

## 翻页：`Ctrl-b` `Ctrl-f` `Ctrl-u` `Ctrl-d`

hx 把它们绑在 `page_up` / `page_down` / `page_cursor_half_up` / `page_cursor_half_down` 上
（`helix-term/src/commands.rs:1920`、`:1926`、`:1956`、`:1962`），四个都走同一个
`scroll(cx, offset, direction, sync_cursor)`：`C-b`/`C-f` 传 `view.inner_height()` 且
`sync_cursor = false`，`C-u`/`C-d` 传 `inner_height() / 2` 且 `sync_cursor = true`。`false` 的那两个
只滚视图，然后才把光标拉进视图（向下取 `anchor` 行 + `scrolloff`，默认 `scrolloff = 5`）。

实测（hx 25.07.1，100 行 `l001…l100`，pty 20 行高的窗口 → 正文 18 行；按完键再 `i Z Esc` 写一个 `Z`，
落地行就是带 `Z` 的那行）：

| keys | 落地行 |
|---|---|
| `C-f` | 24 = 1 + 18 + 5 |
| `C-f` `C-f` | 42 = 1 + 2×18 + 5 |
| `C-f` `C-f` `C-f` | 60 = 1 + 3×18 + 5 |
| `C-d` | 10 = 1 + 18/2 |
| `C-u`（已在首行） | 1 |
| `C-b`（已在首行） | 1 |

读出来的规矩：`C-f`/`C-b` 滚一屏，光标只在掉出视图时被拉到"顶行 + scrolloff"；`C-u`/`C-d` 光标自己走
半屏，视图跟着走。已经在顶/底的时候什么都不做。

实现落在 `src/configure/plain/keys/navigation/helix_page.rs`（`keys`），由 `viewer_input::keyboard` 在普通模式下、
`helix_run::keys` 之后接管——它们同样不携带文本，只能在收集 `Event::Key` 的那一层拦：

- hx 滚视图、再按 `scrolloff` 把光标拉回来；这里没有 `scrolloff` 这个配置，也没有"读者滚走了"的状态，
  所以直接把光标按一屏的行数搬。落在同一屏的同一列上，读起来是同一个动作，省略的是那 5 行偏移。
- hx 数的是**视觉行**（折行也算一行），这里数的是文档行；只有折行的文件才看得出差别，已在
  `src/configure/plain/keys/navigation/helix_page.rs` 的文件头注明。

## 光标跟随：`j` 一格就是一格

普通的一段 `j` 不该像翻页。hx 的 `ensure_cursor_in_view` 只在光标出视图时把视图推到"光标刚好进来"
的位置，所以越过下边缘的那一步只滚一行。这里以前把光标拉到视口上三分之一处（`top - viewport_h / 3`），
越过下边缘时看起来是一次翻页；现在按 hx 的做法只滚到"底边 + 一行"或"顶边 - 一行"
（`src/app/view/viewer_input/viewer_follow.rs::scroll_to_caret`，回归用例在 `src/app/view/viewer_input/viewer_follow_tests.rs`）。

撤销、重做之后光标也要跟到改动点：`Editor::undo` 本身会让 `follow_change` 把文档光标放到刚改动的
范围，但 `Step::Undo` 早先又把 helix 选区重新钉回撤销前的偏移（`Range::point(helix.range.cursor(doc))`），
于是画出来的光标留在原处。现在 `u`/`U` 改完只同步到文档光标（`helix.range = Range::point(doc.caret())`，
并清掉附加选区），与 hx "光标跟着改动走"一致。

## 上下移动按"格"走，不按字符数

hx 的 `move_vertically`（`helix-core/src/movement.rs:106`）读的是显示列：`visual_offset_from_block` 给出
`(行, 列)`，同一串垂直移动沿用 `old_visual_position` 记住的目标列，再用 `char_idx_at_visual_block_offset`
把目标列映回字符下标。所以一行十二个汉字上的光标按 `j` 到 ASCII 行时落在第 24 格（列 24），不是第 12 个
字符；穿过一行太短的行也不丢目标列。

这里的实现同理：`src/app/view/wrap/visual_width.rs` 给出 `width`（`str` 有多少格）和 `index`（第 N 格落在哪个字符
上），`helix_motion::vertical` 用它换算，`Range.goal` 保留目标列。宽字符按 EaWidth W/F 记两格，制表符记
`TAB_CELLS = 4` 格，组合记号记零格。用例 `src/gui/pages/gui_vertical_tests.rs` 用的是 hx 25.07.1 实测的三组期望：
`中文测试` + `l l l` 再 `j` 落在 `abcdefgh` 的第 6 格；穿过 `ab` 那一行后仍回到第 6 格；`j 6 l k` 回到
`中文测试` 的第 4 个字符。

撤销的粒度也是这一轮定下的：`u` 一次要收回"整个命令"，包括它打开的插入会话。`src/configure/plain/keys/editing/helix_apply.rs`
早先先删/先开行、再 `doc.session(true)`，于是 `c…Esc` 变成两步；现在 `Change`/`ChangeNoyank` 与
`Step::Insert` 都在动手之前开段（`Editor::session(open)` 幂等，重复开无副作用），用例在
`src/gui/editing/gui_edit_group_tests.rs`。

## 跳转列表：`Ctrl-o` `Ctrl-i`

hx 的列表在 `helix-view/src/view.rs:30`（`JumpList { jumps: VecDeque<Jump>, current: usize }`）：
`push_impl` 先 `truncate(current)`（往前跳会丢掉当前项之后的历史），新项与最新项相同就不压，
满 `JUMP_LIST_CAPACITY = 100` 时从头部掉出；`backward` 在 `current == len`（刚开始、还没站到列表里）
时先把当前位置压进去，这样 `C-i` 才回得来，然后退一格，并且"跳到当前位置"时再退一格躲开；
`forward` 越界就什么都不做。只有四处 `push_jump`：`goto_file_start_impl`（`:1280`）、
`goto_file_end_impl`（`:1301`）、`goto_line_impl` 且带 count（`:3782`）、`save_selection`（`:5578`）——
所以 `/` `?` `n` **不**进列表，这点最容易写错。

这版落在 `src/configure/plain/keys/navigation/helix_jump.rs`：`Jumps { entries: Vec<(usize, Range)>, current }`，`push` 照抄
`push_impl`，`remember` 只认 `Motion::FileStart` / `FileEnd` / `GotoLine(_)` 的 `Step::Move`/`Extend`，
`keys` 照抄 `forward`/`backward`。差异只有两处，都写在文件头：hx 的列表是每个视图一份、项里存文档 id，
这里的翻译器只看得见当前文档，所以窗口每帧把活动标签页的序号交给 `set_tab`，跳进别的标签页时用
`take_tab` 把请求交回 `viewer_body`；另外这里没有 hx 的初始项（打开文件时列表是空的，第一次 `C-o`
什么都不做）。

第四处 `push_jump` 就是 `C-s`（`save_selection`，`:5578`）：它不动光标，只把当前选区记成一个跳转点，
所以没有 `gg`/`ge`/带 count 的 `G` 时 `Ctrl-o` 也能回到存过的地方。这一版把它接成 `chords.save_selection`
→ `helix_jump::save`，提示行说 `Selection saved to jumplist`。

整帧用例在 `src/gui/chrome/gui_chord_tests.rs::control_o_goes_back_to_where_a_jump_started_and_control_i_forward_again`
（`2G` 跳到第 2 行，`Ctrl-o` 回到第 1 行，`Ctrl-i` 再过去）与
`src/gui/editing/gui_macro_tests.rs::control_s_saves_the_selection_to_the_jumplist`（`j`、`C-s`、`j`、`C-o`
回到存档点），列表本身的行为在 `src/configure/plain/keys/navigation/helix_jump_tests.rs`。

## 宏：`Q` `q`

hx 25.07.1 把宏绑成 `"Q" => record_macro`、`"q" => replay_macro`（`helix-term/src/keymap/
default.rs:158-159`，这两行上下还留着旧写法的注释）。`record_macro`（`helix-term/src/
commands.rs:6555`）是个开关：第一次按下时按 `cx.register` 给的名字开始记，寄存器名仍旧先由 `"` 之类
给出；再按一次就把记录存进寄存器，并且**丢掉结束记录的那一次按键**。`replay_macro`（`:6584`）读出
寄存器里的按键序列，逐个喂回编辑器——所以回放到什么就发生什么，包括它自己的副作用。

这版落在 `src/configure/plain/keys/chords/helix_macro.rs`，规矩照抄——**名字来自 `"` 前缀，不是 `Q` 之后的字符**：

- `"bQ` 记进寄存器 `b`，裸 `Q` 记进无名寄存器 `@`（hx 的 `cx.register.take().unwrap_or('@')`）；
- 记录期间按下的字符既被记下、也照常执行（hx 记录的同时也在跑这些键）；
- 再按一次 `Q` 结束记录，把宏**以文本写进那个寄存器**（命名键写成 `<Esc>`），提示行留一句
  `Recorded to register [b]`；记录中状态栏显示 `recording @b`；
- `"bq` 回放 `b`，裸 `q` 回放 `@`；回放把寄存器里的文本解析回按键，走翻译器的 `feed` + `apply`，
  所以选区和文本的变化与手打完全一致；
- 寄存器为空时什么都不做，提示行说 `Register [b] empty`；同一个寄存器正在回放时拒绝递归并说明原因。

因为宏就存在寄存器里，`"bp` 粘出来的就是这段宏文本，和 hx 一致，不存在「宏表和寄存器抢名字」的问题。
唯一舍掉的是记录期间按下的 `Ctrl-`/`Alt-` 组合键（hx 记的是按键名，这里只记翻译器看得见的字符与
`Esc`）。

补记一个曾经漏掉的入口：补全列表打开时，`Escape` 被列表先从这一帧里取走（`complete_keys::take_keys`），
翻译器根本看不到它，于是**记录里少了 `Esc`、编辑会话也没收尾**——回放停在插入模式，而后面那次输入并进
了同一个撤销步，一次 `u` 会同时撤回两处。现在那条路径也会把 `Esc` 写进记录并
`doc.session(false)`（`src/app/view/glide/viewer_input_frame.rs`）。

用例：`src/configure/plain/keys/chords/helix_macro_tests.rs`（无名寄存器、`"b` 前缀、回放、未录过、命名寄存器只认自己的名字）
与 `src/gui/editing/gui_macro_tests.rs`（整帧的记录/回放、`"b` 前缀、`C-s` 存档跳转点）。

## 轮转选区内容：`Alt-(` `Alt-)`

hx 的实现在 `helix-term/src/commands.rs:5320` 的 `reorder_selection_contents`：它把每个选区的内容
取成一段 `fragments`，按 `count`（缺省是全部）分组，`RotateForward` 对每组做 `rotate_right(1)`、
`RotateBackward` 做 `rotate_left(1)`，然后把每段写回它原本所在的选区。于是"向前"是内容往下走一行
（最后一个绕回第一个），"向后"是往上走。

实测（`one\ntwo\nthree` 三行三光标，用 `i Z Esc` 看每个光标处的字符）：`C C A-)` → `Ztne\nZowo\n
Zthree`，即第一行拿到第二行的 `t`、第二行拿到第三行的 `t`、第三行拿到第一行的 `o`；`C C A-(` →
`Ztne\nZtwo\nZohree`，方向反过来。只有一格选区时轮转等于原样。

这版在 `src/configure/plain/keys/editing/helix_shape.rs` 的 `rotate`：同样按顺序排好选区、取文本、按 `count` 分组
（`group = count.unwrap_or(len)`，与 hx 的 `count.unwrap_or(fragments.len())` 一致，用完把
`helix.count` 清掉）、按方向重排（向前 = `rotate_right(1)`）、从后往前写回（这样前面的偏移不会因为
长度变化而失效）。

重建选区时必须**沿着宽度变化累加**：第 i 段拿到的新文本长度减去它原来的长度，就是第 i+1 段起点的
位移。早期版本直接用旧的 `from` 加上新宽度，于是长度相同的词（`through`/`water`/`know` 不一样长）
第一次轮转看着对、第二次就写到了错的字节上——`A-)` 连按两次文本会碎成
` --> Jumping ow,` / ` the knough.` 那样。`src/configure/plain/keys/editing/helix_shape_tests.rs` 里
`rotating_texts_of_different_lengths_keeps_every_range_on_its_own_bytes` 连转三次要求回到原文，
`a_count_is_the_size_of_the_group_that_rotates` 钉住计数分组。

## 注释：`Ctrl-c`

hx 的 `toggle_comments` 在 `helix-term/src/commands.rs:5169`（`toggle_comments_impl`）：行注释符取自
语言配置 `comment_tokens` 的第一项，块注释符取自 `block_comment_tokens`；只有行注释符的语言直接走
`comment::toggle_line_comments`（`helix-core/src/comment.rs:82`），否则先按行拆开、再按
`find_block_comments` 判断是块注释还是行注释。`find_line_comment`（`comment.rs:40`）的规矩：

- 行选中范围是每个选区 `line_range` 覆盖的行，并用 `min_next_line` 夹住重叠的选区；
- 整行只有空白的不参与（`first_non_whitespace_char` 把 `\n` 当空白，所以空行没有字符）；
- 只要有**一行**的非空白字节不是注释符，整块就按"未注释"处理——半注释的块会被再注释一遍；
- 注释符插在每行第一个非空白字符前；取消注释时，若每一行的注释符后面都跟了空格，就连那个空格一起删
  （`margin = 1`），否则只删注释符；
- 未知扩展名回落到 `DEFAULT_COMMENT_TOKEN = "#"`。

这版不知道语言配置，所以 `src/configure/plain/keys/editing/helix_comment.rs` 用一张按扩展名的小表给出行注释符
（`rs`/`c`/`js`/`ts`/`go`/`css`/… → `//`，`toml`/`sh`/`py`/`yaml`/… → `#`，`lua`/`sql` → `--`，
其余回落 `#`），`toggle_line` 逐条照抄上面五条。两处差异都写在文件头：表里只有行注释符，所以
`Ctrl-c`（Toggle）与 `Alt-c`（Line）在这里同路——hx 的 `toggle_comments` 在 `block_tokens` 为 `None`
时也走同一分支；另外 hx 在 select 模式下把 `c` / `Alt-c` 也绑成注释，这版的 `c` 仍是 change。

窗口每帧在 `viewer_body` 一开头把活动标签页的路径换成注释符交给 `helix_comment::publish`，因为
`helix_run::keys` 只看得到文档、看不到文件名；没有路径（未命名的标签页）时什么也不写，只在提示行留一句
`no comment token for this file`。

用例：`src/configure/plain/keys/editing/helix_comment_tests.rs`（七条行规则加两条 `keys` 路径）、
`src/gui/chrome/gui_chord_tests.rs::control_c_comments_the_line_the_selection_covers`。

## 缩进：`>` `<`

hx 把它们绑在 `indent` / `unindent` 上（`helix-term/src/commands.rs:4856`、`:4879`）。`get_lines`
先把每个选区折成它 `line_range` 覆盖的行（`from` 所在行到 `to` 所在行，每行一次）；`indent` 在每行
行首插入 `indent_style` 重复 `count` 次，整行空白的跳过；`unindent` 按 tab-width 量掉行首空白，
直到够 `count` 个缩进宽度，tab 算到下一个制表位。两者都退出 select 模式。

实测（hx 25.07.1，pty）：

| text | keys | 之后 |
|---|---|---|
| `a\nb\n` | `>j` | `\ta\nb\n` |
| `a\n` | `2>` | `\t\ta\n` |
| `a\nb\n` | `v j >` | 两行都推一级 |
| `a\n\nb\n` | `v j >` | 空行保持空 |
| `  a` | `<` | `a`（tab-width 4，两个空格一次量掉） |
| `\ta` | `<` | `a` |
| `    a` | `<` | `a` |

两处刻意不同：

- hx 的 `>` 是等动作的 operator（`>>` 才是整行）；这个编辑器没有 operator-pending 模型，`>` 对当前
  选区覆盖的行立即生效，等价于 hx 的 `>>` 落在空选区上。
- 缩进单位按扩展名取（`src/configure/plain/keys/editing/helix_indent.rs::unit_for`）：`rs py java kt cs php` 四空格，`go c h
  cc cpp hpp mk` 一个 tab，`js ts jsx tsx json css scss html xml yml yaml toml md lua sql` 两空格，
  **其余一律一个空格**。hx 用的是每种语言的 `indent_style`，这里没有语言配置，用一张小表代替；散文
  因此拿到一个空格，而不是以前硬编码的 tab。
- hx 的 `indent` 会 `exit_select_mode` 但保留选区范围；这里同样**不坍缩**：`xxx>>>` 连按三次缩进
  同一批行，因为 `shift_lines` 返回映射后的 `Range`（而不是光标点）。

实现在 `src/configure/plain/keys/editing/helix_indent.rs`（`shift_lines`），由 `helix_run::keys` 在收集到的字符里认出 `>` /
`<` 并吃掉前面的计数；纯函数用例在 `src/configure/plain/keys/editing/helix_indent_tests.rs`，整帧用例在
`src/gui/chrome/gui_status_tests.rs`。

## 包围与配对：`m`

hx 的 `m` 是 match mode 的前缀，`ms` 绑在 `surround_add`（`helix-term/src/commands.rs:6011`）：下一个键
用 `match_brackets::get_pair` 折成一对（`(` `)`、`[` `]`、`{` `}`、`<` `>` 各自配对，别的字符两边用同一个），
在选区起点插开、终点插收，然后把整段包围起来的文本留在选区里——宽了两个字符，方向不变。

实测（hx 25.07.1，pty；最后一列是紧接一个 `d` 之后的缓冲区，用来确认选区是什么）：

| text | 光标 | keys | 之后 | `d` 之后 |
|---|---|---|---|---|
| `abc` | `a` | `ms(` | `(a)bc`，status `1:3`，选区 `(a)` | `bc` |
| `abc` | `a` | `ms"` | `"a"bc` | `bc` |
| `abc` | `b` | `ms(` | `a(b)c` | `ac` |
| `abc` | `a` | `v l ms [` | `[ab]c` | `c` |
| `(abc)` | `a` | `ms[` | `([a]bc)`（可以嵌套） | — |

同一张卡上还有 `mm`（`match_brackets`，`commands.rs:5509`）、`md`（`surround_delete`，`:6133`）、`mr`
（`surround_replace`，`:6062`）。实测（同上，光标位置写在"光标"列）：

| text | 光标 | keys | 之后 |
|---|---|---|---|
| `(abc) def` | `(` | `mm d` | `(abc def`（`mm` 把光标挪到 `)`，`d` 删掉它） |
| `(abc) def` | `b` | `mm d` | `(ac) def`（光标不在括号上，`mm` 什么都不做） |
| `(abc) def` | `b` | `md m` | `abc def`（`m` = 最近的那对） |
| `(abc) def` | `b` | `md (` | `abc def`（也可以点名要哪一对） |
| `(abc) def` | `(` | `md m` | 不变（括号本身不算"被这对包围"） |
| `(abc) def` | `b` | `mr m [` | `[abc] def`（先问哪一对，再问换成什么） |
| `((a)) b` | `a` | `md m` | `(a) b`（`md` 只动最近的那一对） |

取舍：

- `md` / `mr` 的第二个键就是"选哪一对"：`m` 取最近的一对，别的字符点名要哪一种括号；`mr` 还有第三个键
  （换成什么）。hx 用 autoinfo 卡把这些键列出来，这里用提示行显示 `m` / `ms` / `md` / `mr`。
- `mm` 只在光标正好压在括号上时才动，这一点是照抄 hx 的 `find_matching_bracket_plaintext`（只看光标下
  的那个字符，不找"包住光标的括号"）。`md` / `mr` 才用 `find_nth_closest_pairs_plain` 找包住选区的
  那一对，而且要求整段选区都被包住。
- 括号表用 hx 的 `match_brackets::BRACKETS`（含 `‘’`、`“”`、`«»`、`「」`、`（）`），引号/反引号这类
  "两边同字"的配对只在 `md` / `mr` 里能找，`mm` 找不到——这也是 hx 的行为。
- 这种编辑器里的光标可能还是空区间（还没移动过），此时 `ms` 包围光标下的那个字符——hx 的普通模式选区
  本来就至少一个字符宽。
- hx 会弹一个 autoinfo 小卡说明可用的键；这里沿用状态栏下那一行，显示 `m` / `ms`。

实现在 `src/configure/plain/keys/editing/helix_surround.rs`（`pair` / `add` / `delete` / `swap`）、`src/configure/plain/keys/text/helix_pairs.rs`
（`matching` / `closest` / `named` / `open_pair` / `close_pair`），等待按键的阶段在
`src/configure/plain/keys/text/helix_match.rs`；纯函数用例在 `src/configure/plain/keys/editing/helix_surround_tests.rs`、`src/configure/plain/keys/text/helix_pairs_tests.rs`
和 `src/configure/plain/keys/text/helix_match_tests.rs`，整帧用例在 `src/gui/chrome/gui_status_tests.rs`。

## 多选：`C` `,`

hx 的 `C` 是 `copy_selection_on_next_line`：把当前选区原样复制到下一行同样的列，两份都留着；
再按一次 `C` 就把已有的每一份都再复制一份，所以连按会一行一行往下长。`,` 是
`keep_primary_selection`，只留主选区。

复制之后**主选区是复制出来的那一份**：hx 的 `copy_selection_on_line` 在复制循环里把
`primary_index` 指向主选区的副本，所以光标跟着往下走，`A-,` 删掉的也是最后一行那个选区。
（`C ,` 实测把 `Z` 留在第二行，`C C A-,` 留下前两行的 `Z`。）

pty 实测（`/home/someone/hxpty.py`，`one\ntwo\nthree\n`）：`C` 本身不动文本；`C d` 得到
`ne\nwo\nthree\n`（两个光标各删一个字符）；`C C d` 得到 `ne\nwo\nhree\n`（三个光标）；
`v l C d` 得到 `e\no\nthree\n`（两字符的选区被复制下去，一起删）。

这版的写法：主选区是 `Helix::range`，其余的放在 `Helix::others`（`src/configure/plain/keys/interface/helix_multi.rs`）；
一个步骤先按字节位置**从下往上**应用到每个选区，上面一处的编辑因此不会挪动下面还没用到的偏移；
`d` `x` `c` `~` `R` `p` 以及各种移动都对每个选区生效，状态栏的 `N sel` 数的是这些。
`y` 也按选区收集：hx 把每个选区的片段各写成寄存器里的一个值，这版照做（见「寄存器」一节）。

`C` 也吃计数：hx 的 `copy_selection_on_next_line` 读 `cx.count()`，`4C` 与连按四次 `C` 得到同样的
五个光标；这版在 `src/configure/plain/keys/interface/helix_multi.rs` 里按计数重复复制。

**追加选区时会合并重叠的那几份**，这一步是 hx 的 `Selection::push` 里顺带做的 `normalize`
（`helix-core/src/selection.rs`）：`push` 先 `self.ranges.push(range)`，再按 `Range::from` 排序、
用 `dedup_by` 把 `overlaps` 的两份 `merge` 成一份，最后重算 `primary_index`。所以同一个匹配被
追加两次在 hx 里只是一份。这版以前直接 `others.push(...)` 不合并，于是 `n` 多按一次、或绕回
第一个匹配时，两份选区盖着同样的字节：`c` 会删两次（第二次用的是已经挪过的偏移），打字也插两次，
文本看起来就是"随机被揉成一团"。现在 `src/configure/plain/keys/interface/helix_multi.rs::merge_overlapping` 照 `normalize`
写：主选区和其余的放在一起排序、重叠就并（两个反向选区取交集，其余取并集）、原来谁是主选区合并后
还是主选区，`n`/`N` 的追加与 `C` 的复制都走它。`src/gui/editing/gui_insert_tests.rs` 里
`an_extra_n_past_the_last_match_does_not_edit_twice` 是这道保险：去掉合并时它得到的正是
`one cat cattcatwocat` 这种拼接，而不是 `one cat two cat`。

## 选区顺序与对齐：`(` `)` `&`

hx 的 `(` / `)` 是 `rotate_selections_backward` / `_forward`（`helix-term/src/commands.rs:5280`）：
只挪 `primary_index`——前向 `(index + count) % len`，后向 `(index + len - count % len) % len`——
选区和文本都不动，作用是换一个主选区。这版译成 `helix_shape::rotate_order`：主选区换人，
其余顺序不变，光标跟着新的主选区走。

`&` 是 `align_selections`（`commands.rs:1050`）：按每个选区**头**所在的列分组，同一行里相邻的选区
依次进下一列；一组里最靠右的那一列决定别人补多少空格，补在选区起点（`range.from()`）。
跨行的选区直接报 `align cannot work with multi line selections`，一个字也不写。
这版按字节列算（hx 按 tab 展开后的可视列），写法与重映射在 `helix_shape::align`。

## 光标与选区怎么画

hx 的块状光标只有一个样子：选中一个字符时，那块就是光标，字符反色显示。这版因此把**主光标**
画成不透明强调色、再用卡片底色把字符画回去（`src/app/view/glide/viewer_caret.rs`），有没有选区都一样显眼；
`Helix::others` 的每一处画成**淡一些**的块（`accent.gamma_multiply(0.4)` 填、`0.6` 描边）。
这些选区覆盖的文本同时由 `src/app/view/viewer_input/viewer_selection.rs::draw_others` 铺一层更淡的选区底色，
所以 `Cw`、`s` 找出的多处匹配之后，每处都同时有块光标和选区底。

状态栏的选区计数已经照 hx 写成 `5/5 sels`（主序号 / 总数），单选区时写 `1 sel`——见上文布局那节。

插入模式的光标是**细竖条**（`palette.text`，1.5 px），普通/选择模式才是块；这与 hx 一致，也避免了
"块光标盖住一个字符、看起来像被选中"。插入模式的光标位置读的是**文档光标**（`doc.caret()`），因为
单选区打字走的是经典编辑路径、不会更新 helix 选区——早先读 helix 选区时，画出来的光标停在进入插入
的位置不动，而字符却按真实位置落进去了（`src/configure/plain/keys/core/helix_run.rs::cursor_at`）。

## 选区形状：`Alt-;` `Alt-:` `Alt-,` `Alt--` `Alt-_`

这五个键只改选区，不动文本。hx 的实现在 `helix-term/src/commands.rs`：
`flip_selections` 对每个范围调 `Range::flip`（交换 anchor/head），`ensure_selections_forward`
把反向的范围翻正，`remove_primary_selection` 删掉主选区（只剩一个时报
`no selections remaining`），`merge_selections` 并成一个跨所有选区的范围，
`merge_consecutive_selections` 只并 `prev.to() == curr.from()` 的相邻选区。

实测（`/home/someone/hxpty.py`；`i Z Esc` 会在每个光标处写一个 `Z`，所以从存盘内容就能看出有几个选区）：

| text | keys | 之后 |
|---|---|---|
| `aaa\nbbb\nccc` | `C C i Z Esc` | `Zaaa\nZbbb\nZccc`——三个选区 |
| `aaa\nbbb\nccc` | `C C A-, i Z Esc` | `Zaaa\nZbbb\nccc`——被删掉的是最后一行（主选区是 `C` 复制出来的那份） |
| `aaa\nbbb\nccc` | `C C A-- i Z Esc` | `Zaaa\nbbb\nccc`——并成一个跨三行的范围 |
| `aaa\nbbb\nccc` | `C C A-_ i Z Esc` | `Zaaa\nZbbb\nZccc`——三行互不相邻，没有可并的 |
| `one two three` | `w ;` | `oneZ two three`——光标在 3 |
| `one two three` | `w A-; ;` | `Zone two three`——翻转后光标落在范围另一端 |
| `one two three` | `w A-; A-: ;` | 回到 `oneZ two three` |

这版没有 `Selection` 类型：主选区就是画块状光标的那一处，其余在 `Helix::others`，
所以「主选区」这个信息带不到别处，也无法像 hx 那样让 `A-,` 删掉中间的选区后由
`primary_index` 指向下一个——这版删完让主选区落在原位置或最后一项，位置差一格时以
`src/configure/plain/keys/editing/helix_shape_tests.rs` 里的期望为准。
键位的读法在 `src/configure/plain/keys/chords/helix_chords.rs`：egui 的 `Key` 有独立的 `Semicolon` / `Colon` /
`Comma` / `Minus`，而 `A-_` 是 `Minus` 加 Shift（美式键盘没有独立的 `_` 物理键）。
纯函数用例在 `src/configure/plain/keys/editing/helix_shape_tests.rs` 与 `src/configure/plain/keys/chords/helix_chords_tests.rs`，整帧用例是
`src/gui/chrome/gui_chord_tests.rs::alt_semicolon_flips_the_selection_so_collapse_ends_where_hx_ends`
和 `::alt_comma_drops_the_primary_so_d_acts_at_the_two_left`。

## 选区上的文本动作：`Alt-x` `Alt-C` `Alt-J` `` Alt-` `` `Alt-d` `Alt-c`

前五个改选区，后三个直接改文本。hx 的实现在 `helix-term/src/commands.rs`：
`shrink_to_line_bounds`（`:2801`，跨行时把首行不满的部分切掉、末行不满的部分切到下一行行首）、
`copy_selection_on_line`（`Alt-C` 往上一行复制，复制出的那份成为主选区）、
`join_selections_impl`（`:4986`，`Alt-J` 用空格而不是空串）、
`switch_to_uppercase`（`Alt-`` 走 `to_uppercase`）、
`delete_selection_noyank` / `change_selection_noyank`（`:2950`/`:2958`，`YankAction::NoYank`）。

实测（同一 pty 脚本；改文本的用例直接读存盘内容）：

| text | keys | 之后 |
|---|---|---|
| `one\ntwo\nthree` | `j A-C i Z Esc` | `Zone\nZtwo\nthree`——复制到上一行 |
| `one\ntwo\nthree` | `j A-C d` | `ne\nwo\nthree`——两个光标各删一个字符 |
| `one\ntwo\nthree` | `x j A-J` | `one\ntwo three`——把选区覆盖的两行用空格连接 |
| `one\ntwo\nthree` | `x A-d` | `two\nthree`——删行，寄存器不拿东西 |
| `one\ntwo\nthree` | `x A-d p` | `two\nthree`——没有可粘的内容 |
| `abc\ndef` | `x A-c` | `\ndef`——行文本删掉、行尾保留，插入模式停在空行 |
| `abc` | `` A-` `` | `Abc`——光标下那个字符大写 |
| `one\ntwo\nthree` | ``x A-` `` | `ONE\ntwo\nthree`——整行选区整体大写 |
| `one\ntwo\nthree` | `x j A-x` | 原样——选区已经是整行 |
| `one\ntwo\nthree` | `% A-x d` | 整篇——`%` 的选区本来就跨整篇，`A-x` 不动它 |

这版的写法：`Alt-x` `Alt-C` `Alt-J` 在 `src/configure/plain/keys/editing/helix_shape.rs`（`shrink_to_line_bounds`）
与 `src/configure/plain/keys/interface/helix_multi.rs`（`copy_onto_line`、`Shift`）里；`Alt-J` 的连接走
`src/configure/plain/keys/editing/helix_apply.rs` 的自由函数 `joined_lines`（首段 `trim_end`、其余 `trim`、空段不加空格）；
`` Alt-` `` 与 `Alt-d`/`Alt-c` 是 `Step::UpperCase` / `Step::DeleteNoyank` / `Step::ChangeNoyank`。
键位都在 `src/configure/plain/keys/chords/helix_chords.rs`：`Alt-C` 是 `Alt` + `Shift` + `C`（hx 写的是大写 C），
`Alt-_` 同理是 `Minus` + `Shift`。

顺带订正了一处旧行为：`c` 作用在整行选区上时以前会把行尾一起吃掉，现在保留行尾，
所以插入模式停在空行上——hx 的 `x A-c` 存盘是 `\ndef`。

整帧用例在 `src/gui/chrome/gui_chord_tests.rs`（该文件从 `src/gui/editing/gui_helix_tests.rs` 里拆出来，
因为它把行数推过了 350 的限制）。

`Alt-*` 单独说一句：hx 的 `search_selection` 把选区的文本 `regex::escape` 之后写成搜索寄存器
`/`，多个选区去重后用 `|` 连接，状态栏留一句 `register '/' set to '<pattern>'`；它**不移动光标**。
这版在 `src/configure/plain/keys/text/helix_search.rs`：`selection_regex` 做转义与去重，`chord` 把结果放进
`State::search`（方向向前）并 `set_message` 出同一句。之后 `n` 就是一次普通的重复查找。
`Alt-*` 在美式键盘上是 `Alt-Shift-8`，egui 没有 `Asterisk` 键，所以键位读的是 `Num8` 加 Shift。
用例：`src/configure/plain/keys/text/helix_search_tests.rs::the_selection_becomes_an_escaped_search_pattern` 与
`src/gui/chrome/gui_chord_tests.rs::alt_star_fills_the_search_register_from_the_selection`。

`*` 是同一件事的另一个键，也是教程 9.1 让你按的那个：hx 里 `"*" => search_selection_detect_word_boundaries`，
`"A-*" => search_selection`。区别只在"要不要加词边界"——`search_selection_impl(cx, detect)` 对每个选区
先问 `is_at_word_start(from)` 与 `is_at_word_end(to)`，为真就补 `\b`，然后把 `regex::escape`
过的片段拼在这个前后缀里。于是选中整个 `horse` 得到 `\bhorse\b`，只选中 `orse` 得到 `orse\b`
（选区中段没有左边界）。这版在 `src/configure/plain/keys/text/helix_search.rs::selection_regex(doc, helix, boundaries)`，
两个判定照抄 hx 的 `is_at_word_start`/`is_at_word_end`（文档两端一律不加）。
`*` 走的是 `Event::Text("*")` 而不是按键，所以它在 `src/configure/plain/keys/core/helix.rs` 的单字符分支里：
`'*' => Some(Step::SearchSelectionWord)`，与 `Alt-*` 共用 `chord`。
用例：`src/configure/plain/keys/text/helix_search_tests.rs::a_whole_word_selection_gets_word_boundaries` 与
教程 9.1 的整帧用例（`src/gui/commands/gui_tutor_b_tests.rs`，键位 `we* n d` 与 `we* n n d`——两条都写明
删掉的是哪一个 "horse"，所以 `*` 不干活时必红）。

## 跳字：`gw`

教程 9.4 让读者按 `gw`，屏幕上每个词的词首被两个高亮字符替换，再敲这两个字符就跳到那个词，
`Esc` 丢掉标签。hx 里是 `"w" => goto_word`（`keymap_default.rs:62`，`g` 的 trie 里），
实现是 `jump_to_word` + `jump_to_label`（`helix-term/src/commands.rs:6632-6825`）：候选只取
视口内的行（`doc.view_offset(view.id).anchor` 到 `estimate_last_doc_line`），数量上限
`alphabet.len() * alphabet.len()`，从光标交替用 `move_next_word_end` / `move_prev_word_start`
向两边走，只有词首/词尾的字符全是 `char_is_word` 才算候选（`=<` 这种不算词），光标自己所在的词被排除；
标签是两条 virtual text，画在 `range.from()` 与它后面那个字素边界上。

一条容易被漏掉的规则：**单个字母的词不挂标签**。hx 在每个候选上都算
`text.slice(..head).graphemes_rev().take(2).take_while(|g| g.chars().all(char_is_word)).count() == 2`，
两个字符不都是词字符就不要这个候选——所以 `A`、`is`、`a` 这类短词在屏幕上不会被替换。
这版把同样的判断放在扫描里（`candidates` 只在连续两个以上词字符的一段结束时收候选），
单元用例 `a_one_letter_word_gets_no_label` 钉住它。

这版在 `src/configure/plain/keys/targets/helix_label.rs`：`gw` 由 `Pending::Goto` 的 `'w'` 接住（`Step::GotoWord`），
`open` 只置一个"等标签"的状态，候选在**画这一帧时**按可见行算出来（`label_rows` 用
`settings.mapping().resolve(first/last)`，所以只标屏幕上看得见的行，和 hx 一样），
`keys` 收两个字母、按前缀筛，全中一个就 `helix.range = Range::point(词首)` 并 `sync`，
提示行走 `helix_gate::prompt_query` 显示 `gw:ab`，`Esc` 关掉标签且不动光标。

标签打开时**所有键都归它**：`helix_run` 用 `helix_label::is_open` 跳过 `helix_gate::keys` 与
`document_keys`，否则标签的第二字母若是 `s` / `m` / `K`（`as`、`ms`、`Ks` 这类配对）就会被
`select` / 匹配 / 等键那些提示先吃掉，跳转永远不生效。这曾是 `jj gw as d` 用例不动的真实原因，
而现在 9.4 的用例正是 `as`。

一处刻意的偏差：hx 的标签是插入正文前面的 virtual text（`doc.set_jump_labels` →
`helix-view/src/view.rs:447` 的 `text_annotations.add_overlay`，行内文字整体右移），这版不插字，
而是**就地把词首两个字素换成标签字符**：用 `viewer_cues::caret_x` 量出那个格子的左右边界，
先用该行自己的底色（正文 `palette.card`，光标所在行 `theme::line_band()`）盖掉原字，
再用 `viewer_cache::glyph`（与行同一个 `line_height`）在同一个起点画标签字符，所以基线与正文
一致、行的宽度不变、`n`/`N` 的光标列也不受影响。原因：这版的行是从缓存 galley 里画的，
每敲一个键都往每行插两个字符会把整屏的 shaping 重做一遍。跳转结果、标签字母、配色、
`Esc` 行为都与 hx 一致。
用例：`src/configure/plain/keys/targets/helix_label.rs` 的两条单元（标签配对、单字母词不挂标签）、`src/gui/files/gui_label_tests.rs`
六条整帧用例（跳转、排除光标自己的词、`Esc`、无此标签、提示行、每个词都画了标签），
以及教程 9.4 的整帧用例（键位 `jj gw as d`——`as` 的第二字母是 `s`，正好守住上面那条）。

## 选匹配：`s`

hx 的 `s` 是 `select_regex`：它在**每个现有选区内部**跑一次正则，把每个命中变成一个新选区，
所以平时要先 `%` 把整篇选上。模式就是 hx 的正则：`helix-term/src/ui/mod.rs` 的
`raw_regex_prompt` 用 `RegexBuilder::new().syntax(Config::new().case_insensitive(smart).multi_line(true))`
编译，本项目的 `src/configure/plain/keys/text/helix_regex.rs::compile` 照抄这两条旗标（内联写成 `(?m)` / `(?i)`），
`smart = 模式里没有大写字母`。命中规则照抄 `helix-core/src/selection.rs`：一个命中一个选区，
第一个是主选区，其余的进 `Helix::others`，之后的 `d` `x` `c` `~` `R` 就对每一处生效；
落在选区末尾的零宽命中（`$` 的位置）按 hx 的写法丢掉。
提示行上的模式每敲一个字符就在当前选区上重算一次（hx 的 `PromptEvent::Update`），`Esc` 把
选区还原成打开提示时的样子（hx 的 `snapshot`），非法正则则保留选区并在同一行给出 `regex` 的报错。

pty 实测（`/home/someone/hxpty.py`，键之间用空格分开，回车写作 `Enter`）：

| text | keys | 之后 |
|---|---|---|
| `a b a b` | `% s a Enter d` | ` b  b`（两个 `a` 各删一次） |
| `a b a b` | `s a Enter d` | ` b a b`（默认一字符选区只搜了光标下那一个字符，所以只剩一处） |

提示行上先是 `select:`，键入后是 `select:a`，和 `/` `?` 共用同一行；`s` 只认 `pending_text()`
为空时的单个 `s`，所以 `gs` 仍然到达翻译器。正则的四条变换在 `src/configure/plain/keys/text/helix_regex.rs`，用例在
`src/configure/plain/keys/text/helix_regex_tests.rs`（含 `$` 的零宽命中、CRLF 在此模型里只剩 LF 这一点）；提示行部分在
`src/configure/plain/keys/navigation/helix_select_tests.rs`，
整帧用例是 `src/gui/editing/gui_helix_tests.rs::s_selects_every_match_and_d_acts_at_each`。

`K`（`keep_selections`）和 `A-K`（`remove_selections`）问的是同一个问题的两面：把同一套正则
跑在**选区自己的文本**上，`K` 留下命中的、`A-K` 去掉命中的。提示行分别是 `keep:` 和 `remove:`。

| text | keys | 之后 |
|---|---|---|
| `one\ntwo\nthree` | `C C K t Enter d` | `one\nwo\nhree`（留下两个 `t`，各删一次） |
| `one\ntwo\nthree` | `C C A-K t Enter d` | `ne\ntwo\nthree`（去掉两个 `t`，只剩 `o`） |

有意的一处不同：hx 在一条都不剩时把选区清空并提示 `no selections remaining`；这里没有"空选区"
这种状态，所以保留主选区，只在提示行说一句。另外 `C` 连按时，复制到已有选区所在位置的副本会被
丢掉——hx 也是这样，三行按两次 `C` 是三个光标而不是四个。

`S`（`split_selection`）问的是 `split:`，把每个选区按正则切开，分隔符本身不属于任何一片。
空模式是**什么都不做**（`raw_regex_prompt` 在 `input.is_empty()` 时直接返回），pty 实测
`% S Enter d` 缓冲区不变；要按行切就写 `\n`：`aa\nbb\ncc\n` 上 `% S \ n Enter d` 得到 `\n\n\n`
（三行文字各删一次，换行留下）；`ab\nab\n` 上 `% S b Enter d` 得到 `bb\n`（切成 `a`、`\na`、`\na`）。
`A-s`（`split_selection_on_newline`）是同一件事的快捷方式：不问模式，直接按行尾切。

## 寄存器：`"`

hx 的 `"` 绑在 `select_register`（`helix-term/src/commands.rs:5687`）：它弹一张 `Select register` 的卡，
下一个按键就是寄存器名，选中的名字被下一条命令用掉（`cx.register.take()`）。寄存器本体在
`helix-view/src/register.rs`：`_` 是黑洞、`#` `.` `%` 是算出来的只读寄存器、`+` `*` 是真剪贴板，
其余是按名字存的字符串。hx 没有"大写字母追加"的规则——写 `A` 就只是存在 `A` 里。

实测（hx 25.07.1，pty；最后一列是保存后的缓冲区）：

| text | keys | 之后 |
|---|---|---|
| `one two three` | `w " a y p` | 不变——具名 yank 不动无名寄存器，所以 `p` 没东西可贴 |
| `one two three` | `w " a y " a p` | `one one two three` |
| `one two` | `" a d w` `" a p` | `one two`（删除进 `a`，再从 `a` 贴回来） |
| `one two` | `% " . p` | `one two\none two`——`.` 是选区内容 |
| `one two` | `% " # p` | `one two\n1`——`#` 是选区序号 |
| `one\ntwo\nthree` | `C C " # p` | `o1ne\nt2wo\nt3hree`——每个选区取一个值 |
| `one two` | `% " % p` | `one two\n/tmp/hxpty.txt`——`%` 是文件名 |

取舍：

- `#` `.` `%` 是算出来的只读寄存器，按 hx 的规则拒写（`Register # does not support writing`）；
  `+` `*` 读系统剪贴板（`arboard`），写它们同时写剪贴板。卡片照 hx 的顺序列出这六个名字再列具名的，
  行文用 hx 的原话（`<empty>`、`<selection indices>`…）。
- `#` 和 `.` 是"一个选区一个值"：贴的时候按文档顺序给每个选区下一个值，值用完了就重复最后一个
  （hx 的 `paste_impl` 用 `chain(repeat(last))`）。只读一次、单个选区的场合和 hx 完全一致。
- 反过来也一样：`y` 或 `d`/`c` 覆盖几个选区就往寄存器里存几个值（hx 的 `yank_impl` 逐个 append），
  所以 `C C y p` 在 `one\ntwo\nthree` 上得到 `oone\nttwo\ntthree`。
- `p` 贴在光标字符之后、`P` 在之前。hx 的普通模式选区总有一格宽，所以这里用 `min_width_1` 算位置：
  `y l l p` 在 `xyz` 上是 `xyzx`，不是 `xyxz`。
- 卡片只在"等名字"时画，和 hx 一样。
- 卡片的行只显示每个寄存器的第一行（`iter_preview` 的做法）。
- 选中名字后它属于下一条命令——中间插一个移动键就把它用掉了，这也是 hx 的行为（实测 `" a w y` 之后
  寄存器是空的）。
- 前缀本身显示在提示行（`"`），和 `m`、`2g` 共用那一行。

实现在 `src/configure/plain/keys/interface/helix_register.rs`（`Registers` 的存读、`keys` 取名字、`show` 画卡片）；纯函数用例在
`src/configure/plain/keys/interface/helix_register_tests.rs`，整帧用例在 `src/gui/chrome/gui_status_tests.rs`。

## 命令：`:`

hx 的 `:` 不是"退出"的快捷键，而是整个编辑器的命令行：屏幕上打一个 `:`，底部提示行变成输入行，上方
弹出候选命令列表和一张说明卡（实测 `:` 之后列出 quit、write、write-quit、open、buffer-previous……，
说明卡写的是 "Write changes to disk. Accepts an optional path (:write some/path.txt) / Aliases: w /
Flags: --no-format skip auto-formatting"）。回车执行，Esc 放弃；打进来的词不是命令时，hx 在提示行下面
回一句 `unknown command`，并不执行。

这一版能诚实地跑的命令只有 7 行（`src/configure/plain/keys/chords/helix_command.rs` 的 `TABLE`）：

| 命令 | 别名 | 做什么 |
|---|---|---|
| `write` | `w` | 保存当前标签页 |
| `write-quit` | `wq` | 保存并关掉当前标签页 |
| `quit` | `q` | 关掉当前标签页（有改动时会问） |
| `quit!` | | 直接关掉，不问 |
| `quit-all` | `qa` | 关整个窗口（有改动时走同一个确认） |
| `write-all` | `wa` | 保存所有有改动的标签页 |
| `new` | `n` | 开一个空标签页 |
| `buffer-next` | `bn` | 切到下一个标签页 |
| `buffer-previous` | `bp` | 切到上一个标签页 |
| `buffer-close` | `bc` | 关掉当前标签页（有改动时会问） |
| `open` | `o` `e` `edit` | `:open <path>` 打开路径；只有 `:open` 打开选择框 |

取舍：

- 提示行、候选卡、说明卡都在状态栏上方那一行/那一块，和 `search:`、`m`、`2g`、`"` 共用——hx 也是
  一根提示行，只是它把候选卡画在上一行。
- 回车只把命令**登记**下来，真正执行在 `src/configure/plain/keys/chords/helix_command_run.rs`：它调用的是菜单和快捷键已经在
  用的那些 `App` 入口（`save`、`request_close`、`close`、`finish_pending`、`open`），所以 `:q` 和点菜单
  的"关闭"走同一条路，包括那条"有未保存的修改"的确认。
- 没做的：`:lsp-*`、`:theme`、`:buffer-*`、`:earlier`/`:later`、`:sh`、`:pipe`、`:format` 这些要么要语言
  服务器，要么要把编辑器状态暴露成可写的脚本接口，这一版都没有；`:w <path>` 也暂不支持另存。
- `:write-all` 只写有改动且有文件名的标签页，未命名的标签页不会被批量弹保存框。

实测参考：`:` 打开候选卡与 `unknown command` 的提示形状来自 `helix-term/src/ui/prompt.rs` 与
`hxscreen.py` 的屏幕读取（不保存文件，只抓屏）。实现在 `src/configure/plain/keys/chords/helix_command.rs`（解析、候选、卡片）
与 `src/configure/plain/keys/chords/helix_command_run.rs`（执行）；纯函数用例在 `src/configure/plain/keys/chords/helix_command_tests.rs`，整帧用例在
`src/gui/commands/gui_command_tests.rs`。

## 前缀卡：`Space` `g`

hx 的前缀键会弹一张 bordered 卡片，列出"还能按哪些键"，每行是键 + 一句话；`helix-term/src/ui/menu.rs`
负责排表，`popup.rs` 负责边框和右下角重复的前缀。这里的 `src/configure/plain/keys/interface/helix_menu.rs` 做的是同一件事。

实测（pty，`Space` 与 `Space w`）：`Space` 的卡有 18 行，`f`/`F` 文件选择器、`b` 标签选择器、
`j` 跳转列表、`s`/`S` 符号、`d`/`D` 诊断、`g` 改动文件、`a` code action、`w` 窗口、`y`/`Y`/`p` 剪贴板；
`Space w` 再弹一张窗口卡（`v`/`s` 分屏、`q` 关、`o` 只留当前、`h/j/k/l` 切、`H/J/K/L` 换位、`n` 新草稿）。

这一版只列能做实的行：

| 卡 | 行 | 做什么 |
|---|---|---|
| `Space` | `f` | 文件选择器（见下） |
| `Space` | `b` | 切换标签页…（再弹一张每标签一行的卡，回车切过去） |
| `Space` | `y` `p` | 把选区写进系统剪贴板、把剪贴板贴到光标处 |
| `Space` | `Esc` | 关掉卡片 |
| `g` | `g` `e` `h` `l` `s` | 文件首/尾、行首/尾、第一个非空白字符 |
| `g` | `n` `p` | 下一个/上一个缓冲区（这版里缓冲区就是标签页，走到头会绕回来） |
| `m` | `m` `s` `d` `r` `i` `a` | 跳到配对括号、加/删/换包围、选中括号里面/连括号一起选中（键仍交给翻译器，见「跳字」与包围两节） |

**没有保存行**：hx 的 `Space w` 是窗口子菜单，不是保存；它保存要打 `:w`。这一版也一样——`Ctrl-s`
在 helix 模式里是 hx 的 `save_selection`（把这个位置压进跳转列表），保存只走 `:w`。

**`ge` 是末行；`G` 是 `goto_line`，前面必须有计数**：官方 keymap 里 `G` 是 `goto_line`，
裸按什么都不做（实测在 hx 25.07.1 上确实无动作，`D:\helix-learn\tutorial.md` 记的就是这一条）。
这里 `2G` 跳第 2 行，裸 `G` 停在原地；`ge` 是 `goto_last_line`。
`ge` 落在**最后一行有字的那一行**的行首——文件以换行结尾时文本模型里还多一个空行，hx 不停在那儿
（实测 `1⏎2⏎3⏎` 上 `ge` 再 `xd` 剩 `1⏎2⏎`）。这一版照此实现（`helix_motion.rs::last_line_start`）。

取舍：

- 卡片里的键就是选择它：`Space` 之后按 `b` 直接进标签卡，不必先按方向键再回车（hx 的菜单也是这样读键）。
  只有 `g` 卡例外——那里的键仍交给翻译器，`gg` 才能真的跳到文件开头。
- 卡本身不占提示行：提示行留给 `:`、`search:`、`"`、`2g` 这些"正在输入"的东西，卡片浮在状态栏上方，
  和 hx 把菜单画在正文上方一致。
- `gn`/`gp` 是 hx 的 `goto_next_buffer`/`goto_previous_buffer`，和 `:buffer-next`/`:buffer-previous`
  走同一条环（`src/app/ui/tabs/tab_ring.rs`）。翻译器只拿得到文档，所以键先把它停在一个请求里，
  由拥有窗口的那一帧取走（`src/configure/plain/keys/navigation/helix_tabs.rs`）。
- 没做的行：`j` `s` `S` `d` `D` `g` `a` `'` `G` 需要语言服务器（跳转列表本身已有 `Ctrl-o`/`Ctrl-i`，但没有把它画成卡片）；`w` 窗口卡需要分屏，这版没有
  分屏，所以整张窗口卡都不出现；`Y` 的整行复制留给后面，`y`/`p` 走 `arboard`，和右键菜单的粘贴同一条路
  （`src/configure/plain/keys/interface/helix_space.rs`）。
- `g` 卡里还没做的六行，原因各不相同：`gt` `gc` `gb`（窗口顶/中/底）要分屏；`ga` `gm`（上次访问/上次改动的
  文件）要一份跨会话的路径表；`g|` 要 `count` 才有意义（没有 `count` 时 hx 也不动）；`gd` `gD` `gy` `gr` `gi`
  要语言服务器。`g.`（`goto_last_modification`）已经做了：翻译器记下上次改动的起点（`helix.last_change`），
  `g.` 塌回那里（`Step::LastChange`）；前缀挂着时 `.` 不再抢先当成「重复上次插入」。`gk`/`gj` 在 hx 里就是
  `k`/`j` 的别名（`commands.rs:1205-1212`），所以这里不单独绑。

实现在 `src/configure/plain/keys/interface/helix_menu.rs`（卡片的行、`Space b` 的标签卡、按行键选择）与 `src/configure/plain/body.rs`
（执行选中的行）；用例在 `src/configure/plain/keys/interface/helix_menu_tests.rs` 与 `src/gui/editing/gui_helix_menu_tests.rs`。

## 文件选择器：`<space>f`

hx 的 `Space f` 打开自己的文件选择器（`file_picker`）：一张卡列出候选文件，底下那行是输入框，
打字就缩小范围，方向键移动，回车打开；目录回车进去。hx 的候选来自工作目录下所有文件、用模糊匹配
（nucleo），卡片浮在正文上方、提示行在状态栏下。

这一版做了同样的形状：从当前标签所在目录（没有标签就是进程的工作目录）读**一层**条目，目录排在
文件前；输入行是 `file:` + 查询，按子串过滤（不分大小写）；回车打开文件，遇到目录则进入那一层；
`Esc` 关掉卡片不留痕。卡片用 `helix_menu::frame_label` 画标题，标题上写 `Files · <目录>`。

取舍：

- 只读一层、只做子串匹配，不做 hx 的递归 + 模糊匹配——这是这一版明确记下的简化，因为递归枚举
  一个大仓库要 ignore 规则，那属于另一件事。
- 打开文件仍然走 `App::open`，和 `:open <路径>` 是同一条路，所以未保存提示、标签命名都一致。
- 选择器自己的提示行占的是同一行：`:`、`search:`、`select:`、`file:`、`"`、`m`/`ms`/`md`/`mr`
  和待按的键都在这行上，同时只有一个是活的。

实现在 `src/configure/plain/keys/interface/helix_picker.rs`（`open` / `keys` / `show` / `take` / `start_dir`），由
`src/configure/plain/keys/core/helix_gate.rs` 接管按键和提示行，`src/configure/plain/body.rs` 每帧画卡并把 `take` 到的路径交给
`App::open`；用例在 `src/configure/plain/keys/interface/helix_picker_tests.rs`。

## 验收后的一轮修正（hx 实测对照）

- `b` / `B` 的块光标：范围是反向的（`b` 之后 anchor 6、head 4），文档只存一个 anchor 和一个 caret，
  `helix_apply::sync` 现在把 caret 放在范围的 head 端，所以块画在词首而不是词尾；正向范围仍按 hx 的
  `cursor() = prev_char(head)` 左移一格。
- `X`（`extend_to_line_bounds`）按 `Range::line_range` 的规则取行：行的判定用 `prev_char(to)`，所以
  `XX == X`、`xX == X`（实测三种都只删一行）。`x`（`select_line_impl`）带计数，`3x` 选三行。
- `v j` / `v k` 的宽度：hx 的竖直运动把块停在落点上，扩展时远端在落点后一格（`v j` 在 `a\nb\nc` 上覆盖
  `a\nb`），向上扩展则保留 head、把 anchor 移到落点行。
- `J` / `Alt-J` 一起改写成 `join_selections_impl` 的移植：每个行折替换成「行尾 + 下一行行首空白」→ 一个
  空格（下一行全是空白时不加空格），首行自己的尾随空白保留（`a  \n  b` 合出 `a   b`）。以前 `J` 会把
  下一行整行删掉。
- 插入模式下 `Esc` 一定回普通模式：`helix_run::keys` 以前把所有 `Event::Key` 都放在 `!inserting` 后面
  读，`Esc` 因此永远读不到；现在 `Esc` 不受这个门控（补全卡自己吃 `Esc` 时也会调
  `helix_run::leave_insert`）。`Ctrl-a` / `Ctrl-x` 两个都在（`helix_chords` 的 `Key::A` / `Key::X` +
  ctrl）。

## 插入模式：hx 的 `[insert]` 表

插入模式的键位不是另一套编辑器，而是**经典编辑器的键位 + `esc` 回普通模式**：读者切进插入后能直接
打字、用 `Backspace` / 方向键，不必先学 helix。例外是 hx 自己在 `[insert]` 里另有绑定的那些
（`helix-term/src/keymap/default.rs` 的 `let insert = keymap!` 块，共 15 行），遇到冲突以 hx 为准。
逐条对照如下（"有"表示已经实现并有测试）：

| hx `[insert]` | 含义 | 本仓 |
|---|---|---|
| `esc` | `normal_mode` | 有（`helix_run` 在插入模式下也读 Esc） |
| 任意字符 | 输入 | 有（多选区一并输入，`helix_insert`） |
| `ret` | `insert_newline` | 有（含自动缩进） |
| `C-j` | `insert_newline` | 有（与 `ret` 同路，含自动缩进） |
| `backspace` | `delete_char_backward` | 有 |
| `C-h` / `S-backspace` | 同上 | 有 |
| `del` | `delete_char_forward` | 有 |
| `C-d` | 同上 | 有（插入模式里不再翻半页） |
| `tab` | `smart_tab` | 有（默认配置下 `smart_tab` 也落到 `insert_tab`：在每个选区各插一个缩进单位） |
| `S-tab` | `insert_tab` | 有（同一个动作；文件语言没线索时取与 `>` 相同的那个单位） |
| `C-w` / `A-backspace` | `delete_word_backward` | 有（不再关窗口） |
| `A-d` / `A-del` | `delete_word_forward` | 有 |
| `C-u` | `kill_to_line_start` | 有（行首时吃掉上一行的换行，行内退到首个非空白） |
| `C-k` | `kill_to_line_end` | 有（已在行尾时吃掉换行） |
| `up` `down` `left` `right` | 四个 `move_*` | 有 |
| `pageup` `pagedown` | `page_up` / `page_down` | 有 |
| `home` | `goto_line_start` | 有 |
| `end` | `goto_line_end_newline` | 有（落在换行符的位置，不是最后一个字符上） |
| `C-r` | `insert_register` | 有（按下的下一字符是寄存器名，`_` 与空寄存器插入空串） |
| `C-x` | `completion` | 有（没有 language server，问的是本文件里已有的词；Tab 接受，与经典模式同一张列表） |
| `C-s` | `commit_undo_checkpoint` | 有（结束当前撤销段并开新段；zed 那个 300 ms 合并被关掉，否则切点会被吞） |

两个平台事实先记在这里，它们是这条路线的一部分：

- 真实键盘的 `Ctrl-x` 在**插入模式**下到不了键层：egui-winit 把它改写成 `Event::Cut`
  （`is_cut_command` 要求 `command_only()`，见上一节）。所以 `viewer_input_frame` 在插入模式下
  认出帧里的 `Event::Cut`，把它从帧里摘掉并抬一个"要补全"的标记——剪切在插入模式里本来无事可做，
  而 hx 在那里按的是补全。
- zed 的 `History` 默认把 300 ms 内的相邻事务并成一步（`vendor/zed/text/src/text.rs:226`），
  `end_transaction_at` 之后 `group()` 会按 `entry.first_edit_at - prev_entry.last_edit_at < interval`
  合并。hx 没有这种按时间的合并，于是 `Editor::from_buffer` 把间隔设成零：`C-s` 才是真正的切点，
  两次相隔很快的 `i…esc` 也各算一步。

这十六个键住在 `src/configure/plain/keys/editing/helix_insert_keys.rs`，逐个用例在 `src/gui/editing/gui_insert_keys_tests.rs`（测量不了
语气的几条都先用 WSL 里的 hx 25.07.1 定过期望值：`A C-w` 吃掉整个 `three` 而不是一个字符、
`A C-k` 在行尾连换行一起吃掉、`C-u` 在行首吃掉上一行的换行、`A C-j` 与 `ret` 等价）。三条一起让它们
区别于普通快捷键：

- 它们读的是**按键自身带的修饰键**（`Event::Key { modifiers }`），不是这一帧的 `InputState.modifiers`
  ——后者只在 `ModifiersChanged` 之后才变，控制通道与测试都不发这个事件。
- 它们在经典 `Ctrl` 快捷键表**之前**执行（`viewer_input` 里先问 `helix_insert_keys::chord`，再进
  `modifiers.command` 分支），所以 `Ctrl-w` 是删词、不是关窗口。
- 每个编辑都走 `helix_insert::at_every_selection`：多选区时每个选区各自删自己那段，位置回补与打字同一套。
- Tab 在 helix 模式下只属于这张表：`src/app/ui/tabs/tab_keys.rs::tab_key` 一旦看见 helix 就退出（普通/选择模式
  里连事件一起吃掉，因为这里没有 hx 的 view 可跳）。修之前经典路径先按四空格缩进整行，表里再插一个单位，
  于是插入模式按 `S-tab` 会多出五个空格——`src/gui/commands/gui_shortcut_tests.rs` 的 `tab_types_one_unit_in_helix_insert`
  是按真实帧序（先 `handle_keys`，再 `viewer_body`）写的守卫。

## Simplified
- Registers: `"` picks `_`, `#`, `.`, `%`, `+`, `*` or a named register; a yank takes one value per
  selection and a paste hands them out in document order, repeating the last one when they run out.
  There is no uppercase-append rule because hx has none either.
- Search: `/` `?` `n` `N` and the selection prompts (`s`, `S`, `K`, `A-K`) all run hx's regex with
  its smart case and multi-line flags (`src/configure/plain/keys/text/helix_regex.rs`); the `Ctrl+F` bar is still there
  for the non-Helix modes.
- The pickers that need an index of the workspace (`<space>s`, `<space>S`, `<space>d`, `<space>D`).
  Match mode exists as `ms` (surround), `md` (delete a pair), `mr` (replace a pair) and `mm` (jump
  to the matching bracket); multi-selection as `C`, `,`, `s`, `S`, `A-s`, `K` and `A-K`; macros as
  `Q` / `q`.
- **选区只有一个来源**：`Helix.range` / `Helix.others`（`src/configure/plain/keys/core/helix_state.rs`）是唯一的真相，
  `helix_state::selection()` 是唯一的读取口。主光标的色块取 `Range::cursor(doc)`，主选区色带的
  两端、额外选区的色带与块都取同一处，`--cmd view` 也读它；文档缓冲区里的 caret/selection
  （`helix_apply::sync` 写进去的那份）只是给文本缓冲区自己用的镜像，绘制一律不读（helix 模式外
  才回落到 `doc.selection()`）。`src/gui/chrome/gui_band_tests.rs` 是这条规则的守卫：`mi[` 之后色带必须正好
  从 `a` 起、到 `]` 的左沿止，块落在 `c` 上——用行自身的 `galley.pos_from_cursor` 量。读者报告的
  「两个括号看着都被选中」hx 也一样：`x [ square brackets ] y` 上 `f b m i ] d` 在 hx 25.07.1
  得到 `x [] y`，括号内侧含两端空格，那格块本来就压在 `]` 左边的空格上。

## Deliberately absent

`gd` `gD` `gr` `gi` (goto definition, references, rename), diagnostics, code actions and the
languageserver-backed pickers need a language server. They stay out of the cards rather than
pretending to work. If LSP arrives it will be a plugin that only answers questions and never takes
over editing.

Four groups of hx bindings are still missing for other reasons: `Ctrl-w`
opens the window card and `Ctrl-z` suspends the process (there are no splits to name and a window
has nothing to suspend), the treesitter verbs (`Alt-o` `Alt-i` `Alt-p` `Alt-n` `Alt-e` `Alt-b`
`Alt-a` `Alt-I`), and the shell pipes (`Alt-|` `Alt-!`) need a syntax tree or a shell.

`Alt-u` / `Alt-U` (hx's `earlier` / `later`) are bound and walk this port's history one change at a
time, saying `Already at oldest change` / `Already at newest change` when it runs out — the same two
sentences hx uses. What is NOT reproduced is the shape of that history: hx keeps an undo TREE
(`helix-view/src/document.rs::earlier_later_impl` walks `history.earlier(uk)`, so a branch it undid
and then left behind is still reachable), while zed's `History` is one linear undo/redo pair whose
redo stack a new edit clears. So after "undo, then type something else", hx's `Alt-U` can still
reach the abandoned branch and this port's cannot; walking the kept changes works the same.

## Tests

- `src/configure/plain/keys/core/helix_tests.rs` — the translator and the edit it produces, key by key.
- `src/configure/plain/keys/text/helix_word_tests.rs` / `helix_word_end_tests.rs` / `helix_word_long_tests.rs` — hx's own
  word-motion tables, copied verbatim.
- `src/configure/plain/keys/editing/helix_indent_tests.rs` — the `>` / `<` rows above.
- `src/configure/plain/keys/navigation/helix_number_tests.rs` — the `Ctrl-a` / `Ctrl-x` rows above.
- `src/configure/plain/keys/navigation/helix_page_tests.rs` — the page distances and where a page lands, including the empty row
  a trailing newline leaves.
- `src/configure/plain/keys/navigation/helix_jump_tests.rs` — the jumplist's push rules: the end, the truncated tail, the
  duplicate entry, and the oldest falling out at capacity.
- `src/configure/plain/keys/editing/helix_shape_tests.rs` — the shape verbs (flip, forward, drop the primary, the two merges)
  and `Alt-x`'s shrink-to-line rules, including the partial last row.
- `src/configure/plain/keys/chords/helix_chords_tests.rs` — which key event turns into which chord, and that a bare letter is
  not one.
- `src/configure/plain/keys/navigation/helix_select_tests.rs` — the `s` rows above: one selection per match, smart case, and no
  overlap.
- `src/configure/plain/keys/text/helix_search_tests.rs` — which match a query lands on, and when it wraps.
- `src/configure/plain/keys/interface/helix_register_tests.rs` — the register name wait, the black hole, and the card's rows.
- `src/configure/plain/keys/chords/helix_command_tests.rs` — the `:` table's spellings, `:open <path>`, and the candidate list.
- `src/gui/editing/gui_helix_tests.rs` — the same keys through `viewer_body`, which is where a key can silently
  stop reaching the translator.
- `src/gui/chrome/gui_chord_tests.rs` — `Ctrl-b`/`Ctrl-f`/`Ctrl-u`/`Ctrl-d` and the Alt- chords through a frame:
  the page, the flip, the dropped primary, upper-case, join, delete-without-yank, and the copy up.
- `src/gui/editing/gui_helix_menu_tests.rs` — the cards.
- `src/gui/chrome/gui_status_tests.rs` — the prompt row and the two keys that only exist as key events
  (`Ctrl-a` / `Ctrl-x`).
- `src/gui/commands/gui_command_tests.rs` — the `:` line through a frame: the row it types on, the card, and the
  command it hands the App.
- `src/configure/plain/keys/chords/helix_repeat_tests.rs` — what `Alt-.` keeps: a find with its count, and nothing for a
  word move or an edit.
- `src/gui/editing/gui_repeat_tests.rs` — `Alt-.` through a frame: the second find, and the empty case.
- `src/configure/plain/keys/navigation/helix_tabs_tests.rs` — the `gn`/`gp` request is taken exactly once, in the direction it
  was parked.
- `src/configure/plain/keys/interface/helix_multi_tests.rs` — `C` copies onto the next line, `d` acts at every selection, and
  `,` drops the copies.

## helix 模式的 Ctrl 行整行归 hx（`c1c2259`）

hx 的键位是自成一体的：它没有「窗口快捷键」，`C-z` 不是撤销、`C-w` 不是关标签、`C-o` 不是开文件，
保存也没有快捷键（`C-s` 是 `save_selection`，把当前位置压进跳转列表，保存要打 `:w`）。

这一版此前把窗口快捷键整行接在后面，再用一张 `helix_owns` 名单给它挖洞，于是名单里漏掉的
键就漏进了窗口：`C-z` 会撤销、`C-w` 会关掉正在读的文件、`C-o` 会弹打开文件、`C-s` 会落盘。
现在 `src/app/ui/menus/actions.rs` 的 `classic` 闭包在 helix 模式下整行关掉，`helix_owns.rs` 删除；
hx 自己绑的键在 `helix_chords.rs` / `helix_page.rs` 里各自实现，本来就不走那条闭包：

| 键 | hx 的命令 | 这里 |
|---|---|---|
| `C-a` / `C-x` | `increment` / `decrement` | `Chords::bump` |
| `C-o` / `C-i` | `jump_backward` / `jump_forward` | `Chords::jump` |
| `C-s` | `save_selection` | `Chords::save_selection` |
| `C-c` | `toggle_comments` | `Chords::comment` |
| `C-b` `C-f` `C-u` `C-d` | 整页/半页 | `helix_page.rs` |
| `z j` / `z k`（视图模式） | `scroll_down` / `scroll_up`（滚一行，光标不动） | `Pending::View` → `Step::ScrollView` → `src/app/view/viewer_input/viewer_scroll.rs` |
| `z c` `z o` `z a` `z M` `z R` | `fold_close` / `fold_open` / `fold_toggle` / `fold_close_all` / `fold_open_all` | `Step::Fold(FoldOp)` → `helix_fold.rs` 停一辆请求 → `overlays.rs` 交给 `Host::fold` → `App::fold_op`（`src/app/edit/folds/folds_ops.rs`）；`z M` 走 `Folds::fold_every_block`（`folds_bulk.rs`），只折最外层，读者自己折内层会在展开外层时原样回来 |
| `z t` `z z` `z b` `z m` | `align_view_top/center/bottom/middle` | 按键被吞掉，还不对齐（未做：要一个「按绝对行设滚动位置」的入口，`viewer_scroll::place` 还没开放给它） |
| `C-z` `C-w` `C-o`(文件) `C-s`(保存) `C-t` 等 | **没有** | 什么都不做 |

**`C-e` / `C-y` 不是 hx 的键。** 官方 keymap 里 `C-e` 只出现在 Prompt 段（移到提示行尾），
滚动归视图模式 `z`/`Z`；`Z` 是粘住不退出的一版，这里两种 prefix 都当一次性的（`Z` 的粘住未做）。
这条是 2026-12-04 对照 `https://docs.helix-editor.com/keymap.html` 时发现的，早先那版把它当成
`scroll_down`/`scroll_up` 实现错了，已撤回。

`C-w` 在 hx 里是窗口模式；这一版没有分屏，所以它和其余没实现的键一样安静。

## 点击与选区是同一真相（`c1c2259`）

页面画的是 hx 的选区（`helix_state::caret`/`selection`），缓冲区的 caret 只是执行者的记事本。
此前鼠标按下只动缓冲区，于是"点完光标没动、但按 `j` 却从点击处走"——视觉与实际分家。
现在 `src/configure/plain/pointer.rs` 的三处入口（双击选词、右击落点、普通按下/拖动）都先请
`helix_state::place_pointer` / `place_span` 改选区，只有 helix 翻译器不在时（非 helix 键位、
或已渲染页）才回落到 `doc.move_caret`。用例在 `src/gui/chrome/gui_pointer_truth_tests.rs`。
