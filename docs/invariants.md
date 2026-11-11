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

状态：**已完成**。断言：`an_undo_reports_a_change_so_the_mark_can_be_re_derived`。

## 3. 已修改 —— 真相源：`Snapshot`（长度 + 哈希）+ `Snapshot::differs_from`

`dirty` 只有一处判定：`Snapshot::differs_from(doc)`。视图每帧的变更块与
`App::recompute_dirty` 都调它；保存、加载、撤销后各调用一次。

快照在**模型创建的那一刻**从模型取，不从窗口取 —— 窗口的 CRLF 与 rope 的 LF 长度不一致，
曾经让每个 CRLF 文件永远显示「未保存」。旧的四个字段（`baseline`、`baseline_len`、
`baseline_from_model`、`recheck_dirty`）已删除。

状态：**已完成**。断言：`a_snapshot_recognises_its_own_text_and_nothing_else`；
端到端：`--cmd insert` → `未保存` → `--cmd undo` → 干净。

## 4. 文件用哪个配置 —— 真相源：待定（第 4 步）

目标：`startup::resolve_config` 决定，`App::switch_config` 是唯一运行时入口。
当前有 7 个决策点。

状态：**待做**。

## 5. 提示 —— 真相源：待定（第 5 步）

目标：一个带级别的通知通道，状态栏与 `--cmd` 回复读同一处。
当前 `hint`（24 个写点）与 `status`（8 个写点）并行。

状态：**待做**。

## 6. 解码 —— 真相源：待定（第 6 步）

目标：`app::encoding::decode` 唯一；窗口路径调用它。
当前 `types/document/data.rs::decode` 与 `app/encoding::decode` 两份规则。

状态：**待做**。

## 7. 视图设置 —— 真相源：待定（第 7 步）

目标：`font_size` / `wrap` 只住在配置参数里。
当前 App 字段、settings 字段、配置参数三份。

状态：**待做**。
