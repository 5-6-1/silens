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
| `select <start> <end>` | `ok selected <start>..<end>`（字节偏移，与 `find` 同一坐标系） |
| `insert <row> <column> <text>` | `ok inserted at <byte>, caret <byte>`；行号 1 基，列是字符列 |
| `replace <query> <text>` | `ok replaced <n>`（字面量替换全部） |
| `config <name>` | `ok <规范名>`；不认识的名字报 `error:` |
| `syntax <lang>` | `ok <后缀> -> <语言>`；空语言清除设置并回到自动 |
| `save` | `ok saved` |
| `close` | `ok closed` |
| `quit` | `ok bye`，窗口在下一帧关闭（有未保存内容时照例先问） |

旧名字照常可用：`config 纯文本` 与 `config 高亮` 都落到「默认」。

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
