# 真相源清单

每个概念只允许有一个真相源；其余表示层可以不同，但只能**读**它，不能各自维护一份状态。

这份文件是重构的验收清单：每完成一步，就在对应条目标上"已完成"，并写清真相源在哪、其余副本是什么身份。

## 1. 文档内容 —— 真相源：`Doc`（rope 或 mapping）

| 副本 | 身份 |
|---|---|
| `Data::Text.text`（窗口） | 只读预览用的切片；**不允许被编辑** |
| `Doc::Mapped` / 标签缓存的 `Arc<Mapped>` | 同一份字节的只读视图 |
| egui 控件的文本 | 只用于输入法/按键，**不允许持有可撤销的文档** |

状态：**进行中**（本轮把撤销从控件移回模型）。

## 2. 撤销/重做 —— 真相源：`Doc::undo` / `Doc::redo`

唯一入口 `App::undo_in_model`（GUI 快捷键、菜单、`--cmd undo/redo` 三处都走它）。
不再向控件合成 Ctrl+Z：那撤销的是控件自己的文本副本。

状态：**已完成**。断言：`an_undo_reports_a_change_so_the_mark_can_be_re_derived`。

## 3. 已修改 —— 真相源：待定（第 2 步）

目标：唯一 `recompute_dirty()` 比较模型与保存快照；`dirty` 只有一个写入口。
当前有 `dirty`、`baseline`、`baseline_len`、`baseline_from_model`、`recheck_dirty` 五个字段描述同一件事。

状态：**待做**。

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
