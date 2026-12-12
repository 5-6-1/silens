# MCP 适配器

`just-open --mcp` 是一个 **Model Context Protocol** 服务器，讲 JSON-RPC 2.0，一行一个 JSON，走 stdio。它让任何 MCP 宿主（编辑器里的 agent、外部的 AI 客户端）能问出窗口状态、也能改它。

**它不包含任何新行为**：每个 tool 调用都被格式化成一条控制命令，交给 `control::send` —— 和 `--cmd` 完全同一条路径。一个实现，两种编码。第二套 API 是漂移的起点，这个项目已经为此吃过一次苦（Esc 与 × 两个关闭路径）。

## 启动

```jsonc
// 宿主配置里：
{ "command": "just-open", "args": ["--mcp"] }
```

它要求**已经有一个 just-open 窗口在跑**（工具通过回环控制通道作用于那个窗口）。没有实例时 `tools/call` 返回 `isError: true` 与「没有正在运行的 just-open 实例」。

## 握手（真实记录）

输入：

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"status","arguments":{}}}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"goto","arguments":{"line":10}}}
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"status","arguments":{}}}
{"jsonrpc":"2.0","id":5,"method":"resources/read","params":{"uri":"justopen://tabs"}}
{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"nope","arguments":{}}}
{"jsonrpc":"2.0","id":7,"method":"nonsense"}
```

输出：

```json
{"id":1,"jsonrpc":"2.0","result":{"capabilities":{"resources":{},"tools":{}},"protocolVersion":"2024-11-05","serverInfo":{"name":"just-open","version":"0.1.0"}}}
{"id":2,"jsonrpc":"2.0","result":{"content":[{"text":"1:1  ·  175 行\tUTF-8  ·  LF  ·  6359 B\n","type":"text"}],"isError":false}}
{"id":3,"jsonrpc":"2.0","result":{"content":[{"text":"line 10\n","type":"text"}],"isError":false}}
{"id":4,"jsonrpc":"2.0","result":{"content":[{"text":"10:1  ·  175 行\tUTF-8  ·  LF  ·  6359 B\n","type":"text"}],"isError":false}}
{"id":5,"jsonrpc":"2.0","result":{"contents":[{"mimeType":"application/json","text":"{\"tabs\":[{\"index\":0,\"active\":true,\"dirty\":false,\"config\":\"默认\",\"path\":\"D:\\\\CS\\\\Rust\\\\just-open\\\\src\\\\app\\\\outline.rs\"}]}","uri":"justopen://tabs"}]}}
{"error":{"code":-32602,"message":"没有这个工具：nope"},"id":6,"jsonrpc":"2.0"}
{"error":{"code":-32601,"message":"不支持的方法：nonsense"},"id":7,"jsonrpc":"2.0"}
```

`goto` 之后的 `status` 从 `1:1` 变成 `10:1` —— 调用确实作用在活的窗口上，不是回放。

未 `initialize` 先调用其它方法：

```json
{"error":{"code":-32002,"message":"还没有 initialize"},"id":1,"jsonrpc":"2.0"}
```

## Tools（与 `--cmd` 一一对应）

| tool | 参数 | 变成的命令 |
|---|---|---|
| `status` | — | `status` |
| `tabs` | — | `tabs`（活动标签用 `*` 标记） |
| `open` | `path` | `open <path>` |
| `goto` | `line` | `goto <line>` |
| `find` | `query` | `find <query>` |
| `outline` | — | `outline` |
| `select` | `start`, `end` | `select <start> <end>` |
| `insert` | `row`, `column`, `text` | `insert <row> <column> <text>` |
| `replace` | `query`, `text` | `replace <query> <text>` |
| `config` | `name` | `config <name>` |
| `syntax` | `language` | `syntax <language>` |
| `save` | — | `save` |
| `close` | — | `close` |
| `read` | `from`, `to`（可省） | `read <from> [to]`：文本本身，最多 4000 行，截断时末行说明范围 |
| `keys` | `keys` | `keys <spec>`：一帧一个键地送进窗口，大写字母、`(` `)` `&` 与 `C-`/`A-` 组合都能发；裸字符逐个输入 |
| `view` | `view` | 读回窗口最近一帧画出的内容：可见行文字、选中的列段、主光标与其他光标的位置（与绘制同一套映射，可用来断言显示） |
| `fold` | `line` | `fold <line>`：折叠从该行（1 基）开始的块，已折叠则展开 |
| `unfold` | — | `unfold`：展开当前标签里所有折叠 |
| `theme` | `key`（可省） | `theme [<key>]`：当前调色板，每行 `名字\t#rrggbb`，24 个名字；给 `key` 只答一项 |
| `icons` | — | `icons`：图标集合的正式名字，一行一个 |
| `tab` | `index` | `tab <index>`：0 基，与 `tabs` 的序号一致 |

## Resources

| URI | 内容 |
|---|---|
| `justopen://tabs` | JSON：`{"tabs":[{"index":0,"active":true,"dirty":false,"config":"默认","path":"…"}]}` |
| `justopen://active` | JSON：活动标签那一个对象；没有标签时为 `null` |
| `justopen://text` | 活动标签的文本（`read 1` 的答复，text/plain） |
| `justopen://matches` | JSON：上次查找的 `{"count":4,"scanning":false,"matches":[{"row":3,"column":0}]}` |

`tools/call` 的 `isError` 只在答复以 `error: ` 开头时为真——那是窗口给每个调用者的拒绝前缀；
`matches 0`、`0 没有打开的标签` 都是正常的答复，不是失败。

`initialize` 会说回宿主自己报的协议版本（认识 `2024-11-05`、`2025-03-26`、`2025-06-18`），
不认识的版本回 `2024-11-05`：工具与资源的形状在这三个版本之间没有变。

## 通知

通知只发给**订阅过**的宿主：先 `resources/subscribe` 带上 uri，取消用 `resources/unsubscribe`
（不认识的 uri 报 `-32602`）。窗口没有推送能力，所以适配器自己轮询（每秒一次 `tabs`），
对比后只在订阅了对应资源时发出：

```json
{"jsonrpc":"2.0","method":"notifications/resources/updated","params":{"uri":"justopen://active","reason":"active_changed"}}
{"jsonrpc":"2.0","method":"notifications/resources/updated","params":{"uri":"justopen://tabs","reason":"dirty_changed"}}
```

`initialize` 的 `capabilities.resources.subscribe` 为 `true`，说的就是这件事。

判据是**活动标签的身份**（序号 + 路径），不是整行文本 —— 脏标记也在那一行上，按行比较会把每次编辑报成切换标签（这条是写测试时抓到的）。第一次轮询只建立基线，不通知。

## 写操作不绕过本地确认

`save` 遇到"文件被外部修改过"仍会先拒绝一次并说明，`close`/`quit` 遇到未保存内容仍走本地确认。远端调用得到的 `isError: true` 和具体句子，和人在窗口里点是一样的。
