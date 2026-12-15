# MCP 适配器

`silens --mcp` 是一个 **Model Context Protocol** 服务器，讲 JSON-RPC 2.0，一行一个 JSON，走 stdio（不是 LSP 的 `Content-Length` 分帧）。它让任何 MCP 宿主（编辑器里的 agent、外部的 AI 客户端）能问出窗口状态、也能改它。

**它不包含任何新行为**：每个 tool 调用都被格式化成一条控制命令，交给 `control::send` —— 和 `--cmd` 完全同一条路径。一个实现，两种编码。第二套 API 是漂移的起点，这个项目已经为此吃过一次苦（Esc 与 × 两个关闭路径）。

## 启动

```jsonc
// 宿主配置里：
{ "command": "silens", "args": ["--mcp"] }
```

它要求**已经有一个 silens 窗口在跑**（工具通过回环控制通道作用于那个窗口）。没有实例时 `tools/call` 返回 `isError: true` 与 `no running silens instance (…\control.txt)`。

## 握手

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

输出（字段顺序由序列化器决定；下面只列关键形状）：

```json
{"id":1,"jsonrpc":"2.0","result":{"capabilities":{"resources":{"subscribe":true},"tools":{}},"protocolVersion":"2024-11-05","serverInfo":{"name":"silens","version":"0.1.0"}}}
{"id":2,"jsonrpc":"2.0","result":{"content":[{"text":"status\t1:1\t3 lines\tLF\t24 B\t4 chars\n","type":"text"}],"isError":false}}
{"id":3,"jsonrpc":"2.0","result":{"content":[{"text":"line 10\n","type":"text"}],"isError":false}}
{"id":4,"jsonrpc":"2.0","result":{"content":[{"text":"status\t10:1\t3 lines\tLF\t24 B\t4 chars\n","type":"text"}],"isError":false}}
{"id":5,"jsonrpc":"2.0","result":{"contents":[{"mimeType":"application/json","text":"{\"tabs\":[{\"index\":0,\"active\":true,\"dirty\":false,\"config\":\"Markdown\",\"path\":\"notes.md\"}]}","uri":"justopen://tabs"}]}}
{"error":{"code":-32602,"message":"no such tool: nope"},"id":6,"jsonrpc":"2.0"}
{"error":{"code":-32601,"message":"unsupported method: nonsense"},"id":7,"jsonrpc":"2.0"}
```

`goto` 之后的 `status` 从 `1:1` 变成 `10:1` —— 调用确实作用在活的窗口上，不是回放。

未 `initialize` 先调用其它方法（通知除外）：

```json
{"error":{"code":-32002,"message":"initialize has not been called"},"id":1,"jsonrpc":"2.0"}
```

`tools/call` 的参数缺失或类型不对时回 `-32602`，例如 `missing argument line`、`line must be an integer`。JSON 解析失败回 `-32700` `parse failed: not valid JSON`。

## Tools（与 `--cmd` 一一对应）

共 41 个工具；工具名里的下划线对应控制命令里的空格（`settings_get` → `settings get`）。完整 schema 以 `tools/list` 为准。

| tool | 参数 | 变成的命令 |
|---|---|---|
| `status` | — | `status` |
| `tabs` | — | `tabs` |
| `open` | `path` | `open <path>` |
| `goto` | `line` | `goto <line>` |
| `keys` | `keys` | `keys <spec>` |
| `find` | `query` | `find <query>` |
| `view` | — | `view` |
| `matches` | — | `matches` |
| `outline` | — | `outline` |
| `outline_on` | — | `outline on` |
| `outline_off` | — | `outline off` |
| `history` | `count`（可省） | `history [<count>]` |
| `read` | `from`, `to`（`to` 可省） | `read <from> [<to>]` |
| `tab` | `index` | `tab <index>` |
| `select` | `start`, `end` | `select <start> <end>` |
| `insert` | `row`, `column`, `text` | `insert <row> <column> <text>` |
| `replace` | `query`, `text` | `replace <query> <text>` |
| `config` | `name` | `config <name>` |
| `syntax` | `language` | `syntax <language>` |
| `save` | — | `save` |
| `close` | — | `close` |
| `undo` | — | `undo` |
| `redo` | — | `redo` |
| `typography` | `key`, `value`（均可省） | `typography [<key> <value>]` |
| `fold` | `line` | `fold <line>` |
| `unfold` | — | `unfold` |
| `settings` | — | `settings` |
| `settings_get` | `key` | `settings get <key>` |
| `settings_set` | `key`, `value`（`value` 可省，空值清除） | `settings set <key> [<value>]` |
| `profiles` | — | `profiles` |
| `syntaxes` | — | `syntaxes` |
| `attach` | `name` | `attach <name>` |
| `detach` | `name` | `detach <name>` |
| `remove` | `name` | `remove <name>` |
| `packs` | — | `packs` |
| `pack_import` | `path` | `pack import <path>` |
| `pack_export` | `name`, `path` | `pack export <name> <path>` |
| `pack_remove` | `name` | `pack remove <name>` |
| `theme` | `key`（可省） | `theme [<key>]` |
| `icons` | — | `icons` |
| `quit` | — | `quit` |

## Resources

| URI | 内容 |
|---|---|
| `justopen://tabs` | JSON：`{"tabs":[{"index":0,"active":true,"dirty":false,"config":"Markdown","path":"…"}]}` |
| `justopen://active` | JSON：活动标签那一个对象；没有标签时为 `null` |
| `justopen://text` | 活动标签的文本（`read 1` 的答复，text/plain） |
| `justopen://matches` | JSON：上次查找的 `{"count":4,"scanning":false,"matches":[{"row":3,"column":0}]}` |

资源 URI 里的 `justopen://` 是历史前缀，暂时保留，宿主应按 `resources/list` 给出的 URI 原样使用。

`tools/call` 的 `isError` 只在答复以 `error:` 开头时为真——那是窗口给每个调用者的拒绝前缀；`matches 0`、`0 no open tab` 都是正常答复，不是失败。传输失败（窗口没运行）也以 `isError: true` 返回。未知资源回 `-32602` `no such resource: …`；订阅/取消订阅未知 URI 的拒绝文本由订阅表给出。

## 协议版本与能力

`initialize` 会说回宿主自己报的协议版本（认识 `2024-11-05`、`2025-03-26`、`2025-06-18`），不认识的版本回 `2024-11-05`：工具与资源的形状在这三个版本之间没有变。`capabilities` 同时声明 `tools` 与 `resources.subscribe`。

## 通知

通知只发给**订阅过**的宿主：先 `resources/subscribe` 带上 uri，取消用 `resources/unsubscribe`（不认识的 uri 回 `-32602`）。窗口没有推送能力，所以适配器自己轮询（每秒一次 `tabs`），对比后只在订阅了对应资源时发出：

```json
{"jsonrpc":"2.0","method":"notifications/resources/updated","params":{"uri":"justopen://active","reason":"active_changed"}}
{"jsonrpc":"2.0","method":"notifications/resources/updated","params":{"uri":"justopen://tabs","reason":"dirty_changed"}}
```

判据是**活动标签的身份**（序号 + 路径），不是整行文本 —— 脏标记也在那一行上，按行比较会把每次编辑报成切换标签（这条是写测试时抓到的）。第一次轮询只建立基线，不通知。

## 写操作不绕过本地确认

`save` 遇到"文件被外部修改过"仍会先拒绝一次并说明，`close`/`quit` 遇到未保存内容仍走本地确认。`close` 对未保存标签会直接返回 `error: this tab has unsaved changes; save before closing`；控制通道没有可点击的确认卡。
