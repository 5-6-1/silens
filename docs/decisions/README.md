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

还没有编号的 ADR。现行取舍写在 `README.md`、`architecture.md`、`dependencies.md`、
`conventions.md` 与 `install.md`；新的不可逆决策再按 `NNNN-标题.md` 建文件，并在下面加一行：
`- 0001. 标题 — accepted`。

## 已在正文里定下的取舍

| 主题 | 需要决定什么 | 相关材料 |
|---|---|---|
| 渲染后端 | 默认 CPU 外壳（`auto`）；可点名 wgpu（D3D12）/ glow；GPU 拖动缩放会阻塞，故不作默认 | [architecture.md](../architecture.md) |
| 语法高亮 | syntect + two-face 的语法/主题集合，加用户语法包 | [dependencies.md](../dependencies.md) |
| 文本模型 | Zed rope；≥ 32 MB 用 mmap 只读窗口 | [architecture.md](../architecture.md) |
| 修改与保存 | 模型即文件；编码与行尾按原文件保持；单一撤销源 | [architecture.md](../architecture.md) |
| 配置存储 | `%APPDATA%\silens\settings.conf`（`key = value`） | [install.md](../install.md) |
| Office 边界 | 不解析、不预览 Office/PDF；zip 等容器只列成员 | [README.md](../../README.md) |
