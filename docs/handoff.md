# silens 接手说明

这份文档只负责把新接手的人带到正确的入口。它不记录每次改动的时间线，也不复制其他文档已有的细节；
行为与契约以代码、测试和实际运行结果为准。

## 先认识它

**silens** 是 Windows x64 上的轻量原生文本查看器与编辑器。Rust stable、Edition 2024、egui/eframe，
不使用 WebView，不带安装器或后台服务。当前是 **0.x 早期预览（0.2 系列）**：可以日常使用，但文件格式、
配置写法和交互仍可能在小版本变化，重要文件请留副本。

公开仓库有两个，以后每次提交代码或文档都要**同时推送**：

| remote | 地址 | 角色 |
|---|---|---|
| `origin` | `https://github.com/5-6-1/silens.git` | 主仓库，GitHub Actions 跑门禁 |
| `gitee` | `https://gitee.com/e5-6-1/silens.git` | 国内镜像，内容与 `main` 保持一致 |

`git push origin main` 与 `git push gitee main` 缺一不可，推送后核对两个远端分支是同一个提交。
push 不会同步 tag 或 Release 资源；需要发版时另行核对两个站点。不要在没有明确要求时上传构建或改 tag。

## 30 秒上手

```powershell
.\scripts\run.ps1              # 调试构建并启动
.\scripts\check.ps1            # 提交前门禁：fmt + clippy -D warnings + 全部测试
.\scripts\package.ps1          # 优化构建并打 zip
.\scripts\package.ps1 -SkipBuild
```

- 完整说明与依赖见根目录 [README.md](../README.md) / [README.zh-CN.md](../README.zh-CN.md)。
- 工程约定在 [conventions.md](conventions.md)：代码/注释/提交信息英文，设计文档中文；Conventional
  Commits，祈使句，subject ≤ 50 字符；建议一个提交只做一件事。
- **两个硬约束**：每个自有 `.rs` 不超过 350 行；源码目录（含 `src/` 根）每层直接项不超过 12。
  超了按职责拆模块，用 `#[path = "..."] mod` 保持逻辑路径不变。门禁会检查。
- 测试通过只是回归信号，UI、字体、输入法、拖拽、GPU 呈现仍要实际打开窗口检查。

想在隔离配置下试用，不要动真实的 `%APPDATA%\silens`：把 `APPDATA`、`LOCALAPPDATA`、`TEMP`、`TMP`
指向临时目录，再设置 `SILENS_RENDERER=wgpu`（或 `glow`、`software`）启动调试程序即可。

## 文档地图

从 [docs/README.md](README.md) 进入所有公开工程文档。最值得先读的几份：

| 文档 | 用途 |
|---|---|
| [architecture.md](architecture.md) | 模块与边界：外壳 + 配置选出的身体 + 文档模型 |
| [invariants.md](invariants.md) | 状态真相源；改一处要连带改什么 |
| [framework.md](framework.md) | `Configure` 契约、渲染/编辑通道、事件顺序 |
| [markdown-edit.md](markdown-edit.md) | Markdown 渲染页和就地源编辑的设计 |
| [control.md](control.md) / [mcp.md](mcp.md) | `--cmd` 与 `--mcp` 的自动化接口 |
| [helix-parity.md](helix-parity.md) / [helix-model.md](helix-model.md) | Helix 键位的一致处、差异与 hx 25.07.1 参考 |
| [conventions.md](conventions.md) | 质量门、提交、依赖、双远端推送规则 |
| [screenshots/README.md](screenshots/README.md) | README 截图的来源、示例、窗口尺寸与更新方法 |

`docs/decisions/` 保存不可逆取舍的 ADR；`docs/showcase/` 是截图用的最小示例；`docs/themes/` 是主题包
格式示例。文档只写现行契约，不要把进度流水追加回来。

## 代码地图

一句话：**一帧 = 外壳（窗口、标签、菜单、浮层）+ 一个配置选出的身体 + 一份文档模型。**

- `src/app/`：应用对象。`ui/` 是外壳与设置页，`view/` 负责渲染、命中、折行，`edit/` 封装文档/保存，
  `control/` 是 `--cmd`/`--mcp` 的窗口端。
- `src/configure/`：配置类型与各身体（纯文本/Helix、Markdown、CSV、JSON、SVG、图片等）。
  外壳不按具体文件名决定能力；标签是否可改、打印哪一面由 `Aspect` 和配置能力推导。
- `src/text/`：文本布局与编码；`src/settings/`：普通配置声明、键位与设置应用；`src/theme/`、`src/gui/`
  分别负责调色板和帧级测试/外壳辅助。`src/runtime/` 管入口、控制通道、路径、大小/几何预算测试。
- 编辑模型唯一：`vendor/zed/text` 的 `Buffer` 加 `app/edit/document/` 适配。界面上的预览文本不是保存源。
  ≥32 MiB 先只读映射；默认 `auto_load_large = true` 在约 350 ms 空闲后整份载入，`false` 则保持只读。
- 所有控件文本走 i18n（多种界面语言）。新增用户可见文案要同步语言资源，不要让英文漏到中文页。
- 主题优先用语义调色板 token，不在绘制处写死颜色。

## 关键产品约定与近期已修事项

- **配置是能力，不是文件名特判。** 任意 `.conf` 都可以在右上角配置菜单中选择「设置」，显示同一种
  声明式设置页；面板读写的是当前编辑缓冲区，未保存的新建/手写文件切换后仍能看到输入。切配置不保存
  目标文档；记住后缀偏好会写应用自身的设置，这与保存文档是两回事。目标文档的脏标志只由模型相对磁盘
  的快照决定。普通的输入法、查找、部分无效手写配置不因切到「设置」而被自动格式化保存。
- **设置页也只是普通候选。** 只有程序自己的设置文件需要严格的保存自检；普通 `.conf` 以手写保真为先。
  其余工具（导入主题、文件菜单等）同样不应重新引入按名字的特判。
- **内联改名**操作整个可见文件名（含扩展名）；提交前不裁掉后缀，提交后按新名重判配置和状态。
- **快捷键**是通用的「动作名 = Keys」；录制按钮在行内，支持清除和冲突替换。不要把设置页录制重新做成
  一套独立的旧表。
- **设置与视图大纲**共享普通 outline 组件，可拖动、可隐藏；隐藏只是当次会话的显示状态，不把下一次
  打开永久锁成关闭也不会把折叠宽度记成新宽度。选中「重载/恢复默认」等操作按文档约定只改对应文件。
- **品牌标识**统一为 `silens`：环境变量 `SILENS_*`、MCP URI `silens://`、资源包后缀 `.silens-pack`、
  二进制魔数 `SILENS`。旧品牌名、旧环境变量前缀、旧目录自动迁移和旧内部流水文档已删除，不要再加回来。
  数据位置是 `%APPDATA%\silens\`（旧恢复快照 `%LOCALAPPDATA%\silens\recovery\`）。

## 自动化与排错入口

运行中的窗口在环回通道上监听，`silens --cmd status|open <path>|read|...` 可直接驱动当前窗口。
允许多开，但**只有最后启动的实例**写 `control.txt` 并可被驱动；`--mcp` 是同一通道的 JSON-RPC 包装。
MCP 资源如 `silens://tabs`、`silens://active`、`silens://text`、`silens://matches`。完整清单与
错误/回复格式只看 [control.md](control.md) 与 [mcp.md](mcp.md)。

调试时优先：

1. 用隔离配置目录启动，不污染真实 `%APPDATA%\silens`；测试结束只关闭自己启动的进程。
2. 用 `--cmd` 断言模型/状态，再通过 GUI 实际操作确认显示结果。
3. 窗口呈现、焦点、输入法、剪贴板、拖拽等帧间问题，用无头帧测试或最小隔离窗口复现；不要把测试
   驱动本身的误点当成产品 bug。Windows 200% DPI 下，从脚本改窗口尺寸前先声明 DPI aware，否则像素
   会被虚拟化。
4. 相关门禁测试：`src/runtime/limits_tests.rs`（行数/目录大小/几何入口）、`src/gui/`（无头帧），
   以及各模块的 `tests`。默认忽略两个基准测试，除非专门做性能对比。

## 已知边界与待办

- 交付目标是 Windows x64；0.2 仍是预览版。完整功能清单以 README 为准，Office 文档不解析、不预览。
- **CSV 自动列宽**：文档截图时（2026-12-26，默认字号、200% DPI）观察到较宽或文本较长的表格，末列
  右侧会被裁切；把 `docs/showcase/inventory.csv` 缩成 4 个短列后才完整显示。根因未查，优先看
  `src/configure/csv/measure.rs` 与列的 clip/视口宽度计算；补宽表回归并实际开窗确认。README 的 CSV
  截图不代表此问题已修。
- 视觉验证仍有主观项（间距、对比度、图标轻重、纵向比例）。截图采用约 1500×2000 物理像素的纵向窗口
  是为了展示「长记事本」体验；这是真实窗口，不是所有用户的默认尺寸。

## 提交与交付清单

1. `git status --short` 看清新文件和生成物；`target/`、`dist/`、测试临时大文件不进提交。
2. 改行为就补/改测试，跑完整 `scripts/check.ps1`。不要为了让测试变绿而删除既有断言。
3. 需要给用户实际产物时重新构建 release；`scripts/package.ps1 -SkipBuild` 复用现有 release exe，
   产物在 `dist/silens-<version>-windows-x64.zip`，脚本会打印大小与 SHA-256。包内包含两份 README、
   许可证、整个 `docs/`（含截图与示例），不靠 GitHub 在线取图。
4. Conventional Commit；文档与代码可按“一件事一提交”分开。不要把旧提交/旧 tag 或未经验证的
   Release 说成最新。
5. `git push origin main` **和** `git push gitee main` 后分别核对远端 SHA 与本地一致；开 PR/合并时
   记得合并提交也要同步。GitHub Actions 状态可查，Gitee 同步与否以实际远端为准。
6. 仅当用户明确要求时才移动/新建 tag、上传或替换 Release 资源；上传后比较站点 digest 与本地
   SHA-256。不要自动把“推送成功”说成“发布完成”。
