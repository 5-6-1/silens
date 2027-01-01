# 安装与运行

打包成一个 zip，解压后运行 `silens.exe` 即可；分发物没有安装器、没有服务、没有后台进程。

## 拿到的包里有什么

| 文件 | 用途 |
|---|---|
| `silens.exe` | 全部功能，约 20 MB（设计预算是 30 MB，超出时打包脚本报错退出） |
| `README.md` | 功能概览与命令行入口 |
| `README.zh-CN.md` | 功能概览与命令行入口（简体中文） |
| `docs/` | 全部工程文档，以及 README 引用的 `screenshots/` 与 `showcase/` |
| `LICENSE-GPL` `LICENSE-MIT` `LICENSE-APACHE` | 分发时的许可证正文 |

## 运行条件

- Windows 10 / 11，x64。
- 目标机若从未装过 C/C++ 程序，需要 **Microsoft Visual C++ 2015–2022 可再发行组件**：二进制导入
  `VCRUNTIME140.dll`。绝大多数装有其它 Windows 软件的机器已经有了；缺它的表现是双击后弹
  「找不到 VCRUNTIME140.dll」。这是 Rust MSVC 工具链的默认链接方式，不是本项目的依赖。
- 不需要 .NET、WebView2、Node 或任何运行时。

## 第一次运行

双击 `silens.exe` 打开空窗口，把文件拖进去，或用命令行：

```powershell
.\silens.exe .\notes.md                 # 以文件为入口
.\silens.exe D:\docs                    # 以文件夹为入口，左侧列出该目录
```

每个标签按当前配置打开：默认文本与 CSV 表格在可编辑面打开；Markdown 打开为渲染页，正文可直接
就地改源码；JSON、SVG、图片与十六进制是只读视图；目录与 zip 等容器打开为成员列表。
窗口只有一份，入口也只有「一个文件」或「一个文件夹」两种；侧栏列目录，不对以文件为入口的
文档再套一层文件树。

## 数据写在哪里

主要数据在 `%APPDATA%\silens\`。旧版本留下一处只读兼容的崩溃快照目录
`%LOCALAPPDATA%\silens\recovery\`，启动时只读取其中还能恢复的文本，不再往里写。
删掉这两个目录即等同于「恢复默认设置并清除历史」。

| 路径 | 内容 |
|---|---|
| `settings.conf` | `key = value` 的设置；文件→「修复设置文件」会保留可读行、把损坏行回退为默认值并重写完整文件，原文件备份为 `settings.conf.bak` |
| `lsp.conf.bak` | 旧版本的语言服务配置备份；现行开关、服务器与按项目授权保存在 `settings.conf` 的 `lsp.*` 键中（旧 `lsp.conf` 首次写回时迁移并改名备份） |
| `places.txt` | 每个文件上次滚动到的位置（只滚动过的文件也记） |
| `window.txt` | 最近一次已证实的普通窗口位置与大小（最大化/最小化前的状态；没有该文件时用默认值 575×695 逻辑点，200% 缩放下为 1150×1390 物理像素） |
| `mappings.conf` | 旧版的后缀到配置映射；当前版本继续读取以兼容，新规则写在 `settings.conf` 的 `config_for.<后缀>` |
| `backup\` | 当前版本的崩溃快照：未保存标签定期写入，下次打开同一个文件时恢复；只保留仍未保存的标签，保存、撤销回干净或正常关闭后自动删除 |
| `profiles\` `syntaxes\` `themes\` | 用户自己的字体/语法/主题包，优先于随程序分发的资源 |
| `manifests\` | 导入过的主题/资源包清单（`.silens-pack`） |
| `control.txt` | 控制通道的端口与令牌（见下） |

随程序分发的只读资源在 `silens.exe` 旁的 `packs\`、`syntaxes\`；`%APPDATA%\silens\` 下的同名
用户目录排在它们前面。

## 单实例语义：不阻止，但只有一个能被驱动

同时开两个 silens 是允许的（第二个是独立窗口，各自的标签互不可见）。区别只在控制通道：

- 后启动的实例会把自己的端口写进 `control.txt`，`--cmd` / `--mcp` 于是指向它。
- 先启动的实例每 2 秒重读这个文件，发现写的不是自己且对方端口**还活着**就让出；只有对方端口死了
  才把文件抢回来（`src/runtime/control.rs` 的 `readvertise`）。
- 所以 `silens --cmd status` 驱动的是**最后启动的那个**窗口。要让脚本驱动固定窗口，先关掉另一个。

## 卸载

删掉 `silens.exe`（以及解压目录），再删 `%APPDATA%\silens\` 与
`%LOCALAPPDATA%\silens\`。没有注册表项，没有开始菜单项，没有后台服务，没有自启动。

## 自己打包

```powershell
.\scripts\package.ps1              # 构建、打包、打印 zip 的大小与 sha256
.\scripts\package.ps1 -SkipBuild   # 复用现有 target\release\silens.exe
```

产物在 `dist\silens-<version>-windows-x64.zip`。打包会带着两份 README、许可证和整个 `docs\`
目录，因此 GitHub 上 README 里的说明、截图链接在离线包内也成立。版本号取自 `Cargo.toml`，
打包脚本不负责改它。
