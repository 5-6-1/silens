# 文档

产品方向以仓库根目录的 [`本项目.md`](../本项目.md) 为准。本目录只放工程侧的约定与记录，
不定义产品意图；`本项目.md` 由作者重写中，发生冲突时以它为准。

| 文档 | 回答什么问题 | 什么时候改 |
|---|---|---|
| [architecture.md](architecture.md) | 谁负责什么、边界在哪、哪些是刻意的 | 模块或边界变化时 |
| [conventions.md](conventions.md) | 怎么写、怎么测、怎么提交 | 工具链或流程变化时 |
| [bench-baseline.md](bench-baseline.md) | 打开 / 按键 / 排版 / 折行索引的实测数字 | 架构变化后重测 |
| [dependencies.md](dependencies.md) | 用了哪些 crate、为什么、有什么代价 | 增删依赖或调整 feature 时 |
| [decisions/](decisions/README.md) | 某个取舍为什么这样定 | 做不可逆决策时，一条一个文件 |

写作规则：

- 工程文档写中文；代码、注释、标识符、脚本输出写英文。
- 结论先行，一条事实一句话；不写愿望清单。
- 和实际行为冲突时，以代码和 `cargo` 的输出为准，然后回来改文档。
