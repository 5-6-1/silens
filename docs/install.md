# 安装与运行

打包成一个 zip，解压后只有一个可执行文件，没有安装器、没有服务、没有后台进程。

## 拿到的包里有什么

| 文件 | 用途 |
|---|---|
| `just-open.exe` | 全部功能，约 19 MB（设计预算是 30 MB，见 `本项目.md` 第 6 节） |
| `README.md` | 功能概览与命令行入口 |
| `docs/install.md` | 本文件 |
| `LICENSE-GPL` `LICENSE-MIT` `LICENSE-APACHE` | 分发时的许可证正文 |

## 运行条件

- Windows 10 / 11，x64。
- 目标机若从未装过 C/C++ 程序，需要 **Microsoft Visual C++ 2015–2022 可再发行组件**：二进制导入
  `VCRUNTIME140.dll`。绝大多数装有其它 Windows 软件的机器已经有了；缺它的表现是双击后弹
  「找不到 VCRUNTIME140.dll」。这是 Rust MSVC 工具链的默认链接方式，不是本项目的依赖。
- 不需要 .NET、WebView2、Node 或任何运行时。

## 第一次运行

双击 `just-open.exe` 打开空窗口，把文件拖进去，或用命令行：

```powershell
.\just-open.exe .\notes.md                 # 以文件为入口
.\just-open.exe D:\docs                    # 以文件夹为入口，左侧列出该目录
```

文件在右侧的编辑面打开，左侧按格式渲染（Markdown / CSV / JSON / SVG / 图片 / zip）。窗口只有一份，
入口也只有「一个文件」或「一个文件夹」两种。

## 数据写在哪里

全部在 `%APPDATA%\just-open\`，删掉这个目录即等同于「恢复默认设置并清除历史」：

| 路径 | 内容 |
|---|---|
| `settings.conf` | `key = value` 的设置 |
| `places.txt` | 每个文件上次滚动到的位置（只滚动过的文件也记） |
| `backup\` | 崩溃快照；下次打开同一个文件时恢复 |
| `syntaxes\` | 用户自己的语法包，优先于仓库里的 `syntaxes` |
| `control.txt` | 控制通道的端口与令牌（见下） |
| `profiles\` `manifests\` | 字体与语法清单缓存 |

## 单实例语义：不阻止，但只有一个能被驱动

同时开两个 just-open 是允许的（第二个是独立窗口，各自的标签互不可见）。区别只在控制通道：

- 后启动的实例会把自己的端口写进 `control.txt`，`--cmd` / `--mcp` 于是指向它。
- 先启动的实例每 2 秒重读这个文件，发现写的不是自己且对方端口**还活着**就让出；只有对方端口死了
  才把文件抢回来（`src/control.rs` 的 `readvertise`）。
- 所以 `just-open --cmd status` 驱动的是**最后启动的那个**窗口。要让脚本驱动固定窗口，先关掉另一个。

## 卸载

删掉 `just-open.exe`（以及解压目录），再删 `%APPDATA%\just-open\`。没有注册表项，没有开始菜单项，
没有后台服务，没有自启动。

## 自己打包

```powershell
.\scripts\package.ps1              # 构建、打包、打印 zip 的大小与 sha256
.\scripts\package.ps1 -SkipBuild   # 复用现有 target\release\just-open.exe
```

产物在 `dist\just-open-<version>-windows-x64.zip`。版本号取自 `Cargo.toml`，打包脚本不负责改它。
