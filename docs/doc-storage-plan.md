# 正文所有权收口方案

状态：主线已落地，保留为设计记录。`DocumentTool` 现直接持有文档与标签状态（`Vec<TabState>`），生产路径移除了外壳双持有并加源码守卫；本页描述的原“待迁移”现状是历史状态。会话、参数与回调边界等仍未达到整体目标，见[独立审计与待办总表](config-refactor-audit.md)。

## 现状与问题

`App` 仍并行持有 `tabs: Vec<Document>` 与 `state: DocumentTool`。两者按同一索引对应，读取路径分别访问 `self.tabs[i]` 与 `self.state[i]`；渲染和命令入口还需要把文档状态临时移出再放回。`DocumentTool::push_with` 等成对接口只收紧了生命周期写入，没有消除双轨持有，也没有让边界类型无法绕过不变量。

## 目标模型

采用一个槽位同时持有文档与编辑状态，由文档工具成为唯一所有者：

```text
DocumentTool
  slots: Vec<TabSlot>

TabSlot
  document: Document
  state: TabState
```

`App` 不再有 `tabs` 和 `state` 字段。所有打开、关闭、重载、切换、持久化与渲染都从 `DocumentTool` 取得借用；需要同时访问文档与编辑状态时返回拆分借用 `(&mut Document, &mut TabState)`，不需要按索引访问两个平行数组。配置实例只能借用当前帧的槽位，不能保存槽位引用或把正文移出工具。

## 最小接口

- `len() -> usize`、`is_empty() -> bool`、`active_index` 由外壳的 `active` 继续持有或一并迁入工具（先保持外壳字段，减少首轮改动面）。
- `push(document, state) -> usize`、`remove(index) -> Option<(Document, TabState)>`、`replace(index, document, state)`、`swap(a, b)`、`truncate(len)`；方法内部维护槽位数量不变量，不提供裸 `Vec` 的可变解引用。
- `document(index) -> Option<&Document>`、`document_mut(index) -> Option<&mut Document>`、`state(index) -> Option<&TabState>`、`state_mut(index) -> Option<&mut TabState>`，保留分字段借用。
- `slot_mut(index) -> Option<(&mut Document, &mut TabState)>`，供重载、持久化、切换等需要成对修改的路径使用。
- `iter()` / `iter_mut()` 只暴露 `TabSlot` 的共享或可变引用；不提供 `Deref<Target = Vec<TabState>>`，防止调用方重新按索引分裂两套存储。

## 迁移切片

1. **引入槽位（本轮之后）**：把 `DocumentTool` 改为持有 `Vec<TabSlot>`，内部同时搬入现有 `tabs` 与 `state` 的初始化与读取方法；暂留 `App.tabs` / `App.state` 字段时也必须只保留一份数据，不能复制。
2. **生命周期先去双写**：把已收口的 `push_with` 等调用改为 `tool.push(document, state)`，移除所有成对 `tabs`/`state` 写入。
3. **读路径机械迁移**：按模块迁移 `self.tabs[..]` 与 `self.state[..]` 到 `document(..)` / `state(..)`；重载、交换、截断改用 `slot_mut`。每迁完一个模块跑一次 `cargo check`，避免一次改动 800 多处引用。
4. **删除外壳字段与兼容 Deref**：`main.rs` 移除 `tabs` 与 `state`，`DocumentTool` 删除 `Deref/DerefMut<Vec<TabState>>`；测试夹具改为 `tool.push(...)` 单一入口。
5. **清点边界**：确认渲染/配置只剩 `&mut TabState` 或 `&mut Document` 的单帧借用；删除 `std::mem::take(&mut self.state[..])` 类搬运和“画后再写回”的路径；随后再做 `Render` 具体会话句柄与 Any 下转的移除。

## 不变量与验收

- 任意时刻 `tool.len()` 等于有效文档数量，不存在可通过公有 API 单独推进 `document` 或 `state` 的路径。
- 槽位读取不产生跨槽位借用到可变数组的逃逸；配置层不能取得 `Vec<Document>` 或 `Vec<TabState>` 的可变引用。
- 既有 1902 项测试通过，新增槽位生命周期测试覆盖 push/remove/replace/swap/truncate 与越界索引；迁移期间每个提交只做一个模块切片并跑 `cargo check`。
- 真实 GUI 冒烟至少覆盖：打开/新建/关闭/重载、切换标签、Markdown 与 CSV 配置切换、设置表单保存、LSP 悬停与补全关闭恢复。

## 非目标

本方案不改变撤销逻辑、不改变配置参数编码，也不处理 `configure` 对 `crate::app` 的反向依赖、`Host::apply` 或参数契约；这些在正文唯一持有人落地后按时间线继续。
