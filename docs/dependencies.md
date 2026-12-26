# 依赖

## 原则

- std 优先；标准库能做的，不引 crate。
- 新增依赖先在本文登记：用途、替代方案、体积与编译代价。
- 默认关闭不需要的 feature，只开用到的；许可证必须与分发时的 `GPL-3.0-or-later`
  相容（自有代码仍按 `MIT OR Apache-2.0` 提供，见 README 的 License）。
- 分布目标是「轻量、release exe 不超过 30 MB」，`scripts/release.ps1 -EnforceBudget` 与
  `scripts/package.ps1` 会检查；明显破坏预算的选择走 ADR。

## 当前直接依赖（2026-12-16 实测）

实际版本以 `Cargo.lock` 为准（`cargo tree --depth 1 --offline`）。运行时直接依赖 28 个，其中
`text`/`rope`/`clock` 与 `hdrshot-egui-backend` 是本仓库 `vendor/` 的路径依赖；构建期依赖 1 个。

| crate | 版本 | 用途 | 开启的 feature / 备注 |
|---|---|---|---|
| `text` `rope` `clock` | Zed `db43f05`（vendored） | 文档 rope、撤销、变更通知 | 见 `vendor/zed/README.md`；GPL-3.0-or-later |
| `hdrshot-egui-backend` | 0.2（vendored） | CPU 软件绘制一帧 | 无显卡外壳路径，见 `src/runtime/software_shell.rs` |
| `eframe` | 0.38 | 原生窗口与事件循环 | `default-features = false`；`glow`、`wgpu`、`default_fonts`、`accesskit` |
| `egui` | 0.38 | 即时模式 UI | 与 eframe 同版本 |
| `egui-winit` | 0.38 | 软件外壳的窗口事件与剪贴板 | `default-features = false`；`clipboard` |
| `egui_extras` | 0.38 | 图片加载器注册 | `image`、`file` |
| `rfd` | 0.17 | 原生打开/保存对话框 | 默认特性；Windows 用系统对话框 |
| `memmap2` | 0.9 | 只读大文件映射 | 无传递依赖 |
| `encoding_rs` | 0.8 | 字节到文本解码 | UTF-8/UTF-16/GBK 等 |
| `regex` | 1 | 正则查找 | 与高亮器同族引擎 |
| `serde_json` | 1 | JSON 树视图 | 默认特性 |
| `csv` | 1.3（锁 1.4） | CSV/TSV 表格解析与位置 | 默认特性 |
| `pulldown-cmark` | 0.13 | Markdown 解析 | `default-features = false` |
| `image` | 0.25 | 图片尺寸与页内图片解码 | `default-features = false`；`png`、`jpeg`、`gif`、`webp`、`bmp`、`ico`、`tiff`（不含 AVIF） |
| `syntect` | 5.3 | 语法高亮 | 默认特性（含 onig、默认语法/主题）+ `yaml-load` |
| `two-face` | 0.5 | bat 的语法/主题集合 | 默认特性（syntect-onig） |
| `resvg` | 0.49 | SVG 光栅化 | 默认特性（text/system-fonts/image-webp/gif/svgz/raster-images） |
| `unicode-bidi` | 0.3 | RTL 段落方向 | 已经过 usvg 进入依赖树，这里直接使用 |
| `zip` | 9（锁 9.1） | zip 容器遍历与成员读取 | 默认特性（zstd/bzip2/lzma/aes/deflate 等） |
| `arboard` | 3 | 右键菜单粘贴文本 | `default-features = false`，不带图片编解码 |
| `softbuffer` | 0.4 | 把 CPU 绘制的像素交给窗口 | 软件外壳 |
| `winit` | 0.30 | 软件外壳的窗口与事件循环 | 软件外壳 |
| `fluent-bundle` `fluent-syntax` | 0.16 / 0.12 | 界面本地化 | 11 种语言目录在 `src/i18n/locales/` |
| `sys-locale` | 0.3 | 读取系统语言 | 仅 `lang = auto` 时使用 |
| `unic-langid` | 0.9 | 语言标识解析 | 本地化 |

## 特性与路径说明

- **渲染后端**：`eframe` 的默认特性关闭，同时开 `wgpu`（D3D12，默认）与 `glow`（OpenGL，
  按 `renderer = glow` 点名）。代码在 `src/text/layout/renderer.rs` 选后端；只有驱动不可用、没有
  可用适配器时才回退 CPU 外壳。`glow` 仍保留是为了给坏驱动环境一个显式选项，不是默认路径。
- **图片解码**：`egui_extras` 的 `image` + `file` feature 负责注册加载器；`Cargo.toml` 直接依赖
  的 `image` 决定实际能解码哪些格式，两者必须同步。启动时调用
  `egui_extras::install_image_loaders`；页内 `data:` 图片由 `src/text/layout/data_images.rs` 自己解码。
  `image` 的默认特性不带 JPEG/GIF/WebP，曾经因此把可打开的图片画成红三角。
- **语法高亮**：`syntect` + `two-face` 提供语法/主题集合；`src/text/mark/syntax_packs.rs` 还读取用户
  与随程序分发的语法包。
- **CPU 外壳**：`hdrshot-egui-backend`（vendored）、`softbuffer`、`winit`、`egui-winit` 只服务于
  没有可用 GPU 的路径（`src/runtime/software_shell.rs`），也是 `renderer = auto` 的兜底。
- **许可证**：主要依赖为 MIT / Apache-2.0 兼容许可；`text`/`rope`/`clock` 是 GPL-3.0-or-later，
  因此分发构建按 GPL 处理，见 README 的 License。

## 构建期依赖（不进入 exe）

- `winresource` 0.1.31（`default-features = false`，去掉读包元数据的 `toml`）：只在 `build.rs`
  里把 `assets/icon.ico` 写进 Windows 资源，并填 `FileDescription`、`ProductName`、
  `OriginalFilename`（文件版本取包版本）。它按 Windows SDK 注册表找 `rc.exe`；非 Windows
  目标构建脚本直接返回。只参与构建，不增加运行期依赖树；许可证 MIT。

## 不做的依赖

- **xlsx / docx / pptx 读取**：本项目不解析 Office 文档；只抽文字或单元格的预览比系统工具差，
  已删除相关 crate。
- **PDF**：曾依赖外部 `pdftotext` 只抽文本层，已连同 PDF 配置一起删除。
- **内置 WebView / 浏览器引擎**：没有，界面由 egui 直接绘制。

## 现状测量

- `Cargo.lock`：538 个包条目、497 个不同名字（含本包）；运行时直接依赖 28 个，构建期 1 个
  （`cargo tree --depth 1 --offline`，2026-12-16）。
- `target/release/silens.exe`：约 **19 MB**（2026-12-26 实测 19.6 MB；Windows x64，`opt-level = "z"` + fat LTO
  + strip）；设计预算 30 MB。debug 依赖树的 `target/` 体积随工具链和增量状态变化，不作为指标。
- 工具链：stable（见 `rust-toolchain.toml`，本机 1.100.1 x86_64-pc-windows-msvc（2026-12-26））。

## 审计命令

```powershell
cargo tree --depth 1                    # 直接依赖
cargo tree -d                           # 重复版本
cargo tree -e features -p eframe        # 某个 crate 最终开了哪些 feature
cargo metadata --format-version 1       # 完整依赖图（JSON）
```

可选工具（未安装）：`cargo bloat --release`、`cargo deny check licenses`。

依赖取舍记录见 [decisions/README.md](decisions/README.md)。
