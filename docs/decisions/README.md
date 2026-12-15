# 决策记录（ADR）

用途：把「为什么这么选」和代码放在一起，避免以后重新争论。
一条决策一个文件，命名 `NNNN-短横线标题.md`，从 `0001` 开始递增。

状态只有四种：

- `proposed`：已提出，未拍板
- `accepted`：已采纳，代码应遵守
- `superseded`：被后续决策取代（在新文件里写清取代了哪一条）
- `rejected`：考虑过但否决

模板：[0000-template.md](0000-template.md)

## 索引

还没有记录。第一条决策落地时，在这里加一行：`- 0001. 标题 — accepted`。

## 候选（未决，等作者拍板）

| 主题 | 需要决定什么 | 相关材料 |
|---|---|---|
| 渲染后端 | eframe 用 wgpu 还是 glow；各自的体积与启动代价 | [dependencies.md](../dependencies.md) |
| 语法高亮 | syntect 的 onig / regex-fancy / 自写；是否值得为体积换速度 | [dependencies.md](../dependencies.md) |
| 文本模型 | 行索引、增量解码、超大文件的截断与懒加载策略 | [architecture.md](../architecture.md) |
| 修改与保存 | 编码/换行保持、原子写、撤销模型 | [architecture.md](../architecture.md) |
| 配置存储 | 配置文件格式与位置（TOML / JSON / 注册表） | [install.md](../install.md) |
| Office 预览边界 | 容器列举到什么程度、何时交给外部程序 | [README.md](../../README.md) |
