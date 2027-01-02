# 文档

本目录是 silens 的工程文档。产品范围与安装见根目录 [README.md](../README.md) /
[README.zh-CN.md](../README.zh-CN.md)；当前行为以代码、测试和 `cargo` 输出为准。

| 文档 | 回答什么问题 | 什么时候改 |
|---|---|---|
| [architecture.md](architecture.md) | 谁负责什么、边界在哪、哪些是刻意的 | 模块或边界变化时 |
| [framework.md](framework.md) | 配置契约、身体的两条通道、事件顺序与守卫 | 契约或守卫变化时 |
| [markdown-edit.md](markdown-edit.md) | Markdown 页面编辑器的现行设计、边界与测试 | Markdown 页面行为变化时 |
| [invariants.md](invariants.md) | 哪些状态只有一个真相源，改一处要连带改哪里 | 状态流向或真相源变化时 |
| [conventions.md](conventions.md) | 怎么写、怎么测、怎么提交 | 工具链或流程变化时 |
| [install.md](install.md) | 运行条件、数据目录、单实例语义、卸载与打包 | 打包方式或数据位置变化时 |
| [control.md](control.md) | `--cmd` 的命令、输入输出与错误格式 | 命令表变化时 |
| [lsp.md](lsp.md) | 可选语言服务的开关、授权、能力范围、快捷键与验证方法 | 语言服务行为或配置变化时 |
| [config-refactor-audit.md](config-refactor-audit.md) | 配置层重构的独立审计、已核实缺陷、反例守卫与完整待办总表 | 审计结论、归属/参数契约或整改状态变化时 |
| [ui-polish-backlog.md](ui-polish-backlog.md) | 编辑体验与 LSP 界面的后续待办、现状核对与验收要求 | 待办增删或完成状态变化时 |
| [mcp.md](mcp.md) | `--mcp` 的工具、参数及与 `--cmd` 的关系 | 工具表变化时 |
| [helix-model.md](helix-model.md) | hx 25.07.1 本身的行为（读源码与实测） | 发现 hx 行为与记录不符时 |
| [helix-parity.md](helix-parity.md) | silens 抄了 hx 什么、哪里有意不同、哪里未做 | 增删 Helix 键位或提示行部件时 |
| [bench-baseline.md](bench-baseline.md) | 一组历史性能测量及复测方法 | 需要新的性能基线时 |
| [memory.md](memory.md) | 内存量化方法、对手对比、LSP 整树复测与严格目标评估 | 内存方案、测量数据或渲染器约束变化时 |
| [editor-strategies.md](editor-strategies.md) | 五家编辑器（Winc 为重点）的 UI、手感、字体与内存策略对照及实测数据 | 对手版本变化或补充实测时 |
| [dependencies.md](dependencies.md) | 用了哪些 crate、为什么、有什么代价 | 增删依赖或调整 feature 时 |
| [decisions/](decisions/README.md) | 某个取舍为什么这样定 | 不可逆决策，一条一个文件 |
| [themes/](themes/dracula.conf) | 主题包字段与示例 | 调色板字段变化时 |
| [screenshots/README.md](screenshots/README.md) | README 截图的来源、示例与更新方法 | 界面或截图变化时 |
| [showcase/](showcase/) | 截图里打开的最小示例文档 | 示例内容需要随界面变化时 |

## 写作与维护规则

- 结论先行，一条事实一句话；描述现行契约，不按时间追加进展流水。
- 写出验证条件或测试名称，让后来者能重跑；不把「测试已通过」当成永久状态。
- 工程文档写中文；代码、注释、标识符、脚本输出和提交信息写英文。
- 不写本机用户名、绝对路径、临时目录或内部任务编号。例子用可复现的相对路径或占位符。
- 体积、版本、用例数和性能数字只在有测量日期与条件时写；旧的测量标为历史，不冒充当前值。
- 文档与程序冲突时，以实际运行结果为准，并在同一个改动中修正文档。
