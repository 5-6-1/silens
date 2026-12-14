# 依赖

## 原则

- std 优先；标准库能做的，不引 crate。
- 新增依赖先在本文登记：用途、替代方案、体积与编译代价。
- 默认关闭不需要的 feature，只开用到的。
- 许可证必须与 `MIT OR Apache-2.0` 兼容。
- 以「轻量、二进制 < 30 MB、启动 < 150 ms」为硬约束；明显破坏预算的选择走 ADR。

## 当前直接依赖（2026-12 实测）

| crate | 版本 | 用途 | 默认开启的关键 feature | 风险 / 备注 |
|---|---|---|---|---|
| `eframe` | 0.37 | 原生窗口与事件循环 | `wgpu`, `system_fonts`, `default_fonts`, `accesskit`, `x11`, `wayland` | 默认是 wgpu 后端，不是 glow |
| `egui` | 0.37 | 即时模式 UI | `default_fonts` | 与 eframe 版本必须一致 |
| `rfd` | 0.17 | 原生打开/保存对话框 | `xdg-portal`, `wayland`（仅 Linux 生效） | Windows 用系统对话框 |
| `encoding_rs` | 0.8 | 字节到文本的解码 | — | 覆盖 GBK / Shift_JIS 等 |
| `syntect` | 5.3 | 语法高亮 | `onig`, `default-syntaxes`, `default-themes`, `regex-onig` | 默认走 C 正则（onig），需要 C 编译器 |
| `resvg` | 0.49 | SVG 光栅化 | `text`, `system-fonts`, `image-webp`, `gif`, `svgz`, `raster-images` | 默认特性很宽 |
| `zip` | 9 | zip 容器遍历 | `zstd`, `bzip2`, `lzma`, `aes-crypto`, `deflate-zopfli`, `deflate64` | Office 容器通常只需要 deflate/store |

## 已开启的非默认 feature

- **图片解码**（PNG / JPEG / GIF / WebP / BMP / ICO / AVIF）没有单独的依赖：它来自
  `egui_extras` 显式打开的 `image` + `file` 特性（2026-11-27 之前这两项是经
  `egui_commonmark` 的 `load-images` 带进来的，删掉那个库后页面上的图片一度全变成警告三角）。
  启动时必须调用 `egui_extras::install_image_loaders`，否则解码器在树里却不生效 ——
  Markdown 图片与 `图片` 配置都依赖这一步。
- **图片的尺寸直接向 `image` 要**：`src/configure/image_size.rs` 调 `image::ImageReader::open(..)?.with_guessed_format()?.into_dimensions()`，只读文件头、不读像素，所以 `Cargo.toml` 里那个 `image` 不只是 `egui_extras` 的间接依赖，也是代码直接用的 crate（位深/色彩空间仍自己读文件头：解码器只会报它转换之后的像素类型）。
- **`data:` 图片**由本项目自己的 `src/text/data_images.rs` 解码（base64 或明文 + mime），
  与上面那个加载器一起注册在 `src/text/renderer.rs`；不依赖任何第三方。
- 代码围栏的高亮直接走 `syntect` + `two-face`（`src/text/syntax_packs.rs`、`src/configure/text.rs`），
  与 Markdown 页面同一套语法集。
- `arboard`（`default-features = false`）：右键菜单的「粘贴」需要自己向系统要剪贴板文本；
  egui 只在平台送来粘贴事件时才有文本可读，菜单项没有事件可读。关掉默认 feature 是为了不
  拖进图片编解码 —— 这个查看器不粘贴图片。实测 exe 12.70 → 12.75 MB。
- `eframe` 的 `wgpu` feature（我们关掉了 `eframe` 的默认特性，按需开会）：第二个渲染后端。
  只有 `glow`（OpenGL）时，显卡驱动一旦进 Code 43，程序连窗口都开不出来 —— Windows 没有
  OpenGL 2.0 的软件实现。`wgpu` 走 D3D12，Windows 总有 WARP 软件适配器兜底。代价是 exe
  13.64 → 17.57 MB（wgpu 一整棵依赖树）。
- `hdrshot-egui-backend` 0.2（`egui_software_backend` 移植到 egui 0.37 的版本）：CPU 上画一帧。
  显卡驱动不在时 WARP 也要 477 ms 一帧，而它 5.4 ms —— 没有它，"没有驱动"就等于"一秒一帧"。
  选这个 crate 而不是自己写光栅器，是因为它已经处理了字形图集、裁剪与图层合成。
- `softbuffer` 0.4：把 CPU 画好的像素交给窗口。没有它就得自己写 GDI/D3D 的提交路径。
- `winit` 0.30：CPU 外壳自己的窗口与事件循环（`eframe` 不暴露它内部的那个）。
- `egui-winit` 0.37（`clipboard` feature）：把 egui 的复制/剪切/粘贴接到真剪贴板，并把窗口事件
  翻译成 egui 事件。关掉默认特性是为了不带 accesskit 与 x11，只用 `clipboard`。

这四个 crate 只服务于"CPU 外壳"这一条路径（`src/software_shell.rs`），exe 17.57 → 17.84 MB。
它们同时也是"没有驱动也能打开"的唯一办法：`renderer = auto` 在只剩软件适配器时自动走外壳。

体积在开发阶段不设硬上限：产品目标仍是"轻"，但一个上限数字会在每次加依赖时变成必须讨论的
决定，挡住该做的事。遇到真正显著的体积增长（比如多出几 MB）时再单独决策，不要一边加功能一边
让预算悄悄漂移。

## 构建期依赖（不进入 exe）

- `winresource` 0.1.31（`default-features = false`，去掉只为读包元数据的 `toml`）：只在
  `build.rs` 里用于把 `assets/icon.ico` 写进 Windows 资源，并填 `FileDescription`、
  `ProductName`、`OriginalFilename`（文件版本自动取包版本）。它按 Windows SDK 注册表找
  `rc.exe`，不用手写链接参数；替代方案是自带 `.rc` + `rc.exe`，可省掉这个构建依赖，但每台机器
  要自己找 SDK。只参与构建，不增加运行期依赖树和 exe 体积；许可证 MIT。非 Windows 目标构建脚本
  直接返回。

## 打过补丁的依赖

| crate | 版本 | 补丁 | 为什么 |
|---|---|---|---|
| `text` / `rope` / `clock` | Zed `db43f05` | 无，只借源码与 Cargo.toml | 见 `vendor/zed/README.md` |

规则：补丁只改到能修好这一处为止，每处用 `PATCH(silens)` 注释标出，升级时按注释重新对照。

## 不做的依赖

- **xlsx / docx / pptx 读取**（`calamine`、`quick-xml`）：这两个 crate 曾被声明却零使用，
  已删除。理由见 `本项目.md` 的边界：Office 文档不是"管理文本"要解决的问题；
  只读单元格或只抽文字会得到一个比系统工具差得多的半成品。
- **PDF**：曾依赖外部 `pdftotext`，只抽文本层。已连同 PDF 配置一起删除。

## 已观察到的重量级默认值

- **eframe → wgpu**：依赖树里出现 `wgpu`、`naga`、`wgpu-hal`、`vello_cpu` 等；glow 后端通常
  能显著缩小产物体积与冷启动。未决，见 [decisions/README.md](decisions/README.md)。
- **syntect → onig**：默认用 C 正则库，构建需要 C 工具链；纯 Rust 的 `regex-fancy` 可去掉 C
  依赖，代价是速度。未决。
- **resvg / zip 默认特性全开**：真正用到的格式可能远少于默认值。未决。
- **rfd 的 xdg/wayland 分支**只对 Linux 有效，Windows 构建不会编进去。

## 现状测量

- `Cargo.lock`：510 个条目，477 个不同名字（含本包）。直接依赖 10 个。
- 依赖默认特性全开时，debug 的 `target/` 约 961 MB。
- 当前 `main` 还没有使用任何依赖，release 二进制体积没有参考意义；第一次真正接入
  eframe 后再补基线。
- 以上数字是 2026-10-27 在本机（Windows，stable 1.98.1）测的，换了工具链要重测。

## 审计命令

```powershell
cargo tree --depth 1                    # 直接依赖
cargo tree -d                           # 重复版本
cargo tree -e features -p eframe        # 某个 crate 最终开了哪些 feature
cargo metadata --format-version 1       # 完整依赖图（JSON）
```

可选工具（未安装）：

- `cargo bloat --release`：定位体积来源。
- `cargo deny check licenses`：许可证审计。

## 待决

依赖取舍见 [decisions/README.md](decisions/README.md) 的候选清单；拍板后在这里更新状态。
