# 内存对比采样工具

三个 std-only、单文件的 Rust 小工具，用于复现 [docs/memory.md](../../docs/memory.md) 中的测量。
在仓库根目录用 `rustc --edition 2024 -O` 直接构建即可，不需要 Cargo 项目。

| 源文件 | 作用 |
|---|---|
| `fixtures.rs` | 生成 8 个测试样本到指定目录（大小与基线一致：1/10/100 MB 文本、8 MB Rust、4 MB JSON、4 MB 单行文本、2 MB Markdown、2 MB CSV） |
| `mem_monitor.rs` | 逐场景启动编辑器、隔离 profile、按完整进程树采 Private Bytes / Working Set，`--out` 写原始 TSV，`--log` 写每轮窗口可见时间与子进程 |
| `summarize.rs` | 读原始 TSV，按场景/编辑器/LSP 模式输出中位数 [最小–最大] 汇总 Markdown |

## 构建

```powershell
New-Item -ItemType Directory -Force ..\..\target\mem-bench | Out-Null
rustc --edition 2024 -O .\fixtures.rs -o ..\..\target\mem-bench\fixtures.exe
rustc --edition 2024 -O .\mem_monitor.rs -o ..\..\target\mem-bench\mem_monitor.exe
rustc --edition 2024 -O .\summarize.rs -o ..\..\target\mem-bench\summarize.exe
```

## 准备样本与对手

1. 生成样本：`target\mem-bench\fixtures.exe <DATA_DIR>`（已存在同名文件时不覆盖）。
2. 准备对手便携版并按下列布局放到 `<APPS_SRC>`（`mem_monitor` 会把它们复制到临时根目录
   下的 `apps/` 再跑，避免改动原包）：

   ```
   <APPS_SRC>\idetea\idetea.exe
   <APPS_SRC>\lite\lite-anvil.exe
   <APPS_SRC>\winc\winc.exe
   <APPS_SRC>\ochrepad\ochrepad.exe
   ```

   基线使用的是 idetea 0.29.1、lite-anvil 2.18.7、Winc 0.3.1030、ochrepad 0.5.0 的
   Windows x64 便携包（执行文件已改名为上表名字）。
3. silens 可执行文件：默认取当前目录下的 `dist\silens-0.2.1-windows-x64\silens.exe`，
   否则 `target\release\silens.exe`；也可用 `--silens <exe>` 或环境变量 `SILENS_EXE` 指定。
   需要先 `cargo build --release` 并更新 `dist`（见 `scripts/release.ps1`）。
4. LSP 场景用的 rust-analyzer：默认取 `%CARGO_HOME%\bin\rust-analyzer.exe`（无 `CARGO_HOME`
   时取 `%USERPROFILE%\.cargo\bin`）；也可用 `--rust-analyzer <exe>` 或环境变量
   `RUST_ANALYZER` 指定。

## 运行

```powershell
$bench = "$env:TEMP\silens-mem-bench"
$tool  = "..\..\target\mem-bench"
& "$tool\mem_monitor.exe" `
  --apps-src "$env:TEMP\editor-fair-bench\apps" --data "$env:TEMP\editor-fair-bench\work\data" `
  --out "$bench\raw.tsv" --log "$bench\runs.tsv" --reps 3 --lsp both
& "$tool\summarize.exe" "$bench\raw.tsv" "$bench\summary.md"
```

- 默认编辑器为五家全跑（`silens,idetea,lite,winc,ochrepad`），默认场景为全部（`idle`、
  `open_1mb`、`open_10mb`、`open_100mb`、`code_8mb_rs`、`json_4mb_json`、
  `longline_4mb_txt`、`markdown_2mb_md`、`table_2mb_csv`、`lsp_rust`），每轮按轮换顺序启动。
- 只测 silens 可用 `--editors silens --lsp off --scenarios idle,open_100mb,...`。
- 加 `--silens-facts` 时，silens 每次运行会通过 `SILENS_MEM_FACTS` 把阶段内存日志写到对应
  profile 目录下的 `mem-facts.log`（`profiles\<editor>-<scenario>-<lsp>-r<N>>\mem-facts.log`），
  包含字体、首帧、映射索引等阶段；不加则不写日志，正式对比数字与基线同口径。其他编辑器不受影响。
- 指定 silens 的渲染后端：`--silens-renderer software`（或 `auto` / `wgpu` / `glow`），等价于
  只给 silens 进程设置 `SILENS_RENDERER`；用于对比默认 GPU 与 CPU 路径的内存（见
  `docs/memory.md`“低内存选项”）。不传则沿用被测程序自己的设置/自动选择。
- `--data` 指向 `editor-fair-bench\work\data` 是为了复用旧基准样本；用 `fixtures.exe` 新生成
  的目录也可以，大小一致（json-4mb.json 可能相差 1 字节，属生成器取整差异）。
- 临时根目录是 `%TEMP%\silens-mem-bench`：`profiles/` 每次运行前清理，`fixtures\rustapp`
  是一个无依赖的 Rust 小工程，用于 `lsp_rust` 场景。

## 注意

- **ochrepad 会读写真实的 `%APPDATA%\ochrepad`**：它通过 Windows known folder 定位配置
  目录，不认 `APPDATA` 环境变量。采样器在每次 ochrepad 运行前删除该目录下的 `config`
  子目录并重写 `settings.json`（语言服务开/关、信任根）。若你本机有要保留的 ochrepad
  配置，先自行移走；其它四家使用隔离 profile（`APPDATA`/`LOCALAPPDATA` 重定向）。
- Winc 便携版的 `data\config.json` 会被每次运行重写（lsp 开/关与信任记录），隔离在复制到
  临时根目录的 `apps\winc` 下。
- `lsp_rust` 场景下 idetea 以进程工作目录作为工作区根（交给 rust-analyzer 的 `rootUri`），
  所以采样器在 `lsp = on` 时把它的工作目录设为 `fixtures\rustapp`；若从空目录启动，它不会
  索引该 crate，整树内存会被低估（2027-01-02 之前的采样即如此）。
- 采样器只做进程内存与窗口出现时间，不含 GPU 专用显存与磁盘 I/O；数值会随驱动、系统版本
  和后台负载波动，报告里请写明测量日期与方式（见 `docs/memory.md`）。
- 仓库不提交原始采样结果与临时样板；检查用的一次性脚本留在本地 `.dsh-tools/`。
