# 文档

本目录放工程侧的约定与公开说明。产品范围见根目录 [README.md](../README.md) /
[README.zh-CN.md](../README.zh-CN.md)；
Helix 键位的实际行为以 [helix-parity.md](helix-parity.md) 为准。

| 文档 | 回答什么问题 | 什么时候改 |
|---|---|---|
| [markdown-edit.md](markdown-edit.md) | Markdown 页面编辑器的契约与已实现行为 | Markdown 页面行为变化时 |
| [architecture.md](architecture.md) | 谁负责什么、边界在哪、哪些是刻意的 | 模块或边界变化时 |
| [framework.md](framework.md) | 配置 trait、身体的两条通道、事件顺位、守卫清单 | 契约或守卫变化时 |
| [conventions.md](conventions.md) | 怎么写、怎么测、怎么提交 | 工具链或流程变化时 |
| [invariants.md](invariants.md) | 哪些事实只有一个出处，改一处要连带改哪里 | 状态流向或出处变化时 |
| [install.md](install.md) | 解压即用的运行条件、数据目录、单实例语义、怎么卸载与打包 | 打包方式或数据位置变化时 |
| [control.md](control.md) | `--cmd` 有哪些子命令、各自的输入输出 | 命令表变化时 |
| [mcp.md](mcp.md) | `--mcp` 的工具、参数，以及它和 `--cmd` 的关系 | 工具表变化时 |
| [helix-model.md](helix-model.md) | hx 25.07.1 的行为本身（读源码 + 实测） | 发现 hx 的实际行为与记录不符时 |
| [helix-parity.md](helix-parity.md) | 这个项目抄了 hx 什么、哪里有意不同、哪里还没做 | 每补一个 Helix 键位或提示行部件时 |
| [bench-baseline.md](bench-baseline.md) | 打开 / 按键 / 排版 / 折行索引的实测数字 | 架构变化后重测 |
| [dependencies.md](dependencies.md) | 用了哪些 crate、为什么、有什么代价 | 增删依赖或调整 feature 时 |
| [decisions/](decisions/README.md) | 某个取舍为什么这样定 | 做不可逆决策时，一条一个文件 |
| [themes/](themes/dracula.conf) | 主题包的字段与示例 | 调色板字段变化时 |

内部记录（不作为对外承诺）：`audit.md`（某次审计与结论）、`copy-audit.md` / `copy-inventory.tsv`
（界面文案盘点）、`plan.md` / `roadmap.md`（阶段计划与完成度）、`handoff.md`（按时间追加的
工作日志与踩坑）、`user-test-report.md`（用户测试条目）、`design/` 与 `img/`（设计稿与截图）。

写作规则：

- 工程文档写中文；代码、注释、标识符、脚本输出写英文。
- 结论先行，一条事实一句话；不写愿望清单。
- 和实际行为冲突时，以代码和 `cargo` 的输出为准，然后回来改文档。
