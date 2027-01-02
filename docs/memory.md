# 内存占用：量化、对手对比与策略

测量日期 2027-01-02；数值单位 MiB。本文记录方法与结论；采样脚本已入库在
`scripts/mem-bench/`，原始 TSV 与生成的样本留在仓库外的本地临时目录。

## 测量方法

- 采样器（std-only Rust，Windows）：按候选进程 Toolhelp32 枚举整棵进程树，经
  `GetProcessMemoryInfo` 读 Private Bytes 与 Working Set；窗口可见时间用 `EnumWindows`
  轮询主进程顶层可见窗口。每个应用使用隔离 profile，逐轮轮换启动顺序。
- 场景：空闲（idle，1000 ms 检查点）与打开 `open_1mb` / `open_10mb` / `open_100mb` /
  `code_8mb_rs` / `json_4mb_json` / `longline_4mb_txt` / `markdown_2mb_md` /
  `table_2mb_csv`（1000/3000/8000 ms 检查点取末次），以及 `lsp_rust`（打开 8 MB Rust 源文件并
  等待 35000 ms）。每个场景 3 轮，表中为中位数 [最小–最大]。
- 样本文件在 `%TEMP%\editor-fair-bench\work\data`，由旧对比脚本生成：
  sample-100mb.txt 104,857,600；sample-10mb.txt 10,485,760；sample-1mb.txt 1,048,576；
  code-8mb.rs 8,387,692；json-4mb.json 4,194,175；longline-4mb.txt 4,194,304；
  markdown-2mb.md 2,095,368；table-2mb.csv 2,096,996。
- 对手：idetea 0.29.1、lite-anvil 2.18.7（Lite XL 路线）、Winc 0.3.1030（原生 Win32 自绘）、
  ochrepad 0.5.0（egui）。LSP off 指语言服务关闭后再启动；LSP on 是整棵树（主进程 + 语言
  服务等子进程）。

## 改动前的基线（LSP off，主进程 Private Bytes）

| 场景 | silens | idetea | lite | winc | ochrepad | 最低者 |
|---|---:|---:|---:|---:|---:|---|
| idle | 446.1 | 159.6 | 22.4 | 10.8 | 356.6 | winc 10.8 |
| open_1mb | 456.4 | 234.7 | 24.2 | 27.4 | 361.7 | lite 24.2 |
| open_10mb | 483.2 | 254.5 | 38.1 | 38.1 | 379.3 | winc/lite 38.1 |
| open_100mb | 729.6 | 526.0 | 179.4 | 26.8 | 475.6 | winc 26.8 |
| code_8mb_rs | 477.2 | 268.8 | 40.2 | 35.9 | 382.6 | winc 35.9 |
| json_4mb_json | 488.4 | 254.5 | 35.0 | 31.0 | 371.5 | winc 31.0 |
| longline_4mb_txt | 469.5 | 246.7 | 38.0 | 31.3 | 385.4 | winc 31.3 |
| markdown_2mb_md | 638.2 | 71.0 | 29.5 | 31.8 | 398.0 | lite 29.5 |
| table_2mb_csv | 483.7 | 199.8 | 25.8 | 28.6 | 372.5 | lite 25.8 |

对应 Working Set（silens）：idle 472.4、open_10mb 510.2、open_100mb 842.6、
markdown_2mb_md 636.9；LSP on 整棵树 Private（旧口径）：silens 874.9（主进程 447 +
rust-analyzer 约 427 + 两个 proc-macro-srv 14.5×2 + rustup/conhost），idetea 249.9、lite 453、
winc 437、ochrepad 777。其中 idetea 的 249.9 后来查出是采样器把它从空目录启动、
rust-analyzer 只占 24 MiB 而没有索引 workspace 得到的低估，已修正采样器并对五家公平复测，
见“LSP 整树公平复测”。

## 对手的做法（源码阅读，2027-01-02）

- **Winc**：大文本 `LargeText` 原文留在磁盘上按需读，内存只存行索引检查点（64 行 / 64 KiB，
  可低至 4 KiB）、编辑用的 piece table、128 KiB 的块读与有限位置记忆；界面与排版为原生
  Win32 CPU 自绘。空闲 10.8 MiB、100 MB 文件 26.8 MiB、2 MB Markdown 31.8 MiB，是“近乎与
  文件大小无关”的一端。
- **lite-anvil**：行式 `Vec<String>` 缓冲区，配合多套有界缓存：token 缓存按行上限淘汰、语法
  缓存 LRU 上限 8、撤销预算 64 MB、搜索缓存、LargeFileConfig 软/硬上限与性能策略。空闲
  22.4 MiB，100 MB 文件 179.4 MiB。
- **ochrepad**：同样是 egui，文本用 ropey，大文件有独立 Viewer 阈值（默认 256 MB）、高亮
  上限 10 MB、换行缓存按行数封顶、按首字母分桶的补全词索引。它空闲就 356.6 MiB，属于
  “框架基线高但文件级有界”的同类参照。
- **idetea**：iced + 外部 iced-code-editor 组件，空闲 159.6 MiB；2 MB Markdown 71.0 MiB
  说明它的页面排版/缓存没有按整页一次铺开。

## silens 自身画像（改动前）

- 空闲 446 MiB 的主因是 GPU 渲染路径的驱动/栈内存：同版本实测（单个空闲窗口，Private）
  `renderer = software` 约 110 MiB、`glow` 约 130 MiB、`wgpu` + GL 约 124 MiB、`wgpu` +
  Vulkan 约 360 MiB、`wgpu` + D3D12 约 428 MiB。叠加字体（约 53.5 MiB 字形/图集与字体栈）
  与进程自身（约 7 MiB）。
- 两处“自伤”式增长：
  1. 32 MiB 以上的只读映射文件在空闲约 350 ms 后被自动整篇读入 rope（100 MB 场景
     729.6 MiB，比空闲多 283.5 MiB）。
  2. 2 MB Markdown 在只读面也做整页排版并保留布局（638.2 MiB，比空闲多 192.1 MiB）。

## 已实现的策略

只做有明确对照收益、且不改变默认交互行为的两条：

1. **自动整篇读入的 64 MiB 上限**：新增 `load_guard::AUTO_LOAD_BYTES = 64 MiB` 与
   `automatic(size)`（`src/app/control/state/load_guard.rs`）。`big_load::want_load` 与
   `files.rs` 打开流程统一调用它：32–64 MiB 的文件在 `auto_load_large = true` 下仍在 350 ms
   后整篇载入；超过 64 MiB 的文件保持只读映射，只有手动切到可编辑配置才整篇读入；仍受
   原有内存护栏约束。≥ 32 MiB 的文件本来就由 `resolve_config` 归到 PLAIN（纯文本配置）。
2. **大 Markdown 的只读面降级**：新增 `PAGE_BUDGET_BYTES = 1 MiB`
   （`src/configure/markdown/mod.rs`）。`wants_text_body(editable, bytes)` 在
   `editable || bytes > PAGE_BUDGET_BYTES` 时走共享文本视图（源码只读浏览）；编辑面本来
   就画源码；1 MiB 以内的 Markdown 仍整页排版。为此 `Render::wants_text_body` 增加 `bytes`
   参数，`body_dispatch.rs` 传入当前文档字节数。

测试：`load_guard_tests` 两条（常量关系与边界语义）、`markdown::frame::large_tests` 三条；
文档 `docs/architecture.md` 两处同步。质量门 2027-01-02：`cargo fmt`、`cargo clippy
--all-targets -- -D warnings` 零警告，`cargo test` 1998 passed / 0 failed / 2 ignored。

## 复测结果（2027-01-02，LSP off）

| 场景 | silens 改前 | silens 改后 | 变化 | 改后最低者 |
|---|---:|---:|---:|---|
| idle | 446.1 | 445.4 | -0.7 | winc 10.8 |
| open_1mb | 456.4 | 456.6 | +0.2 | lite 24.2 |
| open_10mb | 483.2 | 481.1 | -2.1 | winc/lite 38.1 |
| open_100mb | 729.6 | 467.2 | **-262.4** | winc 26.8 |
| code_8mb_rs | 477.2 | 479.0 | +1.8 | winc 35.9 |
| json_4mb_json | 488.4 | 490.5 | +2.1 | winc 31.0 |
| longline_4mb_txt | 469.5 | 473.3 | +3.8 | winc 31.3 |
| markdown_2mb_md | 638.2 | 461.4 | **-176.8** | lite 29.5 |
| table_2mb_csv | 483.7 | 481.3 | -2.4 | lite 25.8 |

改后 Working Set：open_100mb 583.5（改前 842.6，-259.1），markdown_2mb_md 488.5
（改前 636.9，-148.4），idle 471.8（基本不变）。首窗可见时间保持 189–332 ms 区间
（改前同场景 246–331 ms，噪声内）。改后 silens 在各场景的名次：

- open_100mb：467.2，低于 ochrepad 475.6 与 idetea 526.0，仍高于 lite 179.4 与 winc 26.8。
- markdown_2mb_md：461.4，仍高于 ochrepad 398.0、idetea 71.0、winc 31.8、lite 29.5。
- idle 与 1–32 MiB 文件场景：与改前持平，仍是五家中最高的基线（445 对 ochrepad 356.6、
  idetea 159.6、lite 22.4、winc 10.8）。

### 低内存选项：软件渲染（2027-01-02 追加，3 轮中位数）

`renderer = software`（或单次启动加 `--software` / 环境变量 `SILENS_RENDERER=software`）
用 CPU 自绘窗口，不加载 GPU 驱动栈。保持默认后端不变，仅让 silens 走 software 重测同一组样本
（`--editors silens --silens-renderer software --reps 3`，失败 0）：

| 场景 | 默认 wgpu/D3D12 | software | software 下最低对手 |
|---|---:|---:|---|
| idle | 445.4 | 108.8 | winc 10.8 |
| open_1mb | 456.6 | 128.0 | lite 24.2 |
| open_10mb | 481.1 | 154.1 | winc/lite 38.1 |
| open_100mb | 467.2 | 143.1 | winc 26.8 |
| code_8mb_rs | 479.0 | 153.4 | winc 35.9 |
| json_4mb_json | 490.5 | 154.1 | winc 31.0 |
| longline_4mb_txt | 473.3 | 136.3 | winc 31.3 |
| markdown_2mb_md | 461.4 | 129.4 | lite 29.5 |
| table_2mb_csv | 481.3 | 147.5 | lite 25.8 |

software 下 Working Set：idle 125.6、open_100mb 247.7、其余 146–171；首窗可见时间
178–290 ms（默认组 189–332 ms）。相对名次：silens 除 markdown_2mb_md（idetea 71.0 更低）外
的 8 个场景都低于 idetea 与 ochrepad，open_100mb 还低于 lite（143.1 对 179.4）；但 idle/多数
小文件场景仍高于 lite 与 winc，未做到“任何场景都不高于任何对手”。软件路径的代价是整屏重绘
（性能与交互手感未在本次内存采样里量化）。用户于 2027-01-02 明确：默认渲染器不得设为
software（见 conventions.md「渲染器」），因此以后也只能作为显式低内存选项，不会改为默认值。

### LSP 整树公平复测（2027-01-02，`lsp_rust`，`--lsp on`，3 轮中位）

修正采样器后（idetea 的 `lsp = on` 运行把工作目录设为 `fixtures\rustapp`，见
`scripts/mem-bench/README.md`）重测全部五家，失败 0：

| 指标 | silens | idetea | lite | winc | ochrepad |
|---|---:|---:|---:|---:|---:|
| 主进程 Private（MiB） | 447.0 | 238.1 | 22.8 | 11.4 | 370.8 |
| 整树 Private（MiB） | 871.0 | 642.8 | 453.2 | 441.6 | 773.8 |
| 整树 Working Set（MiB） | 951.1 | 701.7 | 527.1 | 519.2 | 834.3 |
| 首窗可见时间（ms） | 212 | 280 | 266 | 129 | 120 |

rust-analyzer 主进程 Private（rep1/2/3，MiB）：silens 427.8/430.6/427.6，idetea
402.1/402.9/402.8，lite 430.9/429.8/428.2，winc 431.6/431.8/432.9，ochrepad
404.3/404.4/402.0。原因：idetea 的 `crates/tea-app/src/lsp.rs` 把进程工作目录
（`launch.root`，默认 `current_dir`）作为 rust-analyzer 的初始化根；旧采样从空目录启动它，
RA 只起了一个未索引的 24 MiB 进程。修正后五家 RA 都实际索引了 fixture crate，且各自还拉起
若干子进程（idetea 有 `git.exe`/`rustc.exe`，winc/ochrepad 有 `cargo.exe`），说明各自触发的
索引工作量略有不同，但已没有“未索引”的量级差异。

公平口径下：整树 silens 871.0 最高（主 447 + RA 约 428 + 两个 proc-macro-srv 14.4×2 +
rustup 10.6 + conhost 7.6），是唯一超过 800 的一家；其余为 idetea 642.8、lite 453.2、
winc 441.6、ochrepad 773.8。silens 与 lite/winc 的整树差约 418–429 MiB，几乎全部来自主进程
基线（447 对 11–23）；RA 本身（约 428）与 lite/winc（约 430–432）相当。

结论：两处随文件大小自伤的整篇载入/整页排版已经消除（100 MB 与 2 MB 场景各降约 54% 与
48%），文件级内存现在基本“基线 + 小常数”；LSP 整树在公平口径下也主要是主进程基线的差。
但基线本身仍是最高的一家，所以“任何场景都不高于任何对手”尚未达到。

## 严格目标的评估（2027-01-02）

用户明确目标是严格口径：每个场景的占用不高于最低的对手，且默认渲染器不得改为 `software`
（见 conventions.md「渲染器」）。按已测数据，这个目标在现有架构内无法靠增量优化达到：

严格口径的及格线是每个场景五家中的最低值（LSP off 主进程 Private，2027-01-02 复测与基线）：
idle ≤ 10.8（winc）；open_1mb ≤ 24.2（lite）；open_10mb ≤ 38.1（winc/lite）；open_100mb ≤ 26.8
（winc）；code_8mb ≤ 35.9、json ≤ 31.0、longline ≤ 31.3（winc）；markdown ≤ 29.5（lite）；
table ≤ 25.8（lite）；LSP 整树 ≤ 441.6（winc）。

- silens 当前最优选项（software 渲染）idle 108.8、open_100mb 143.1、markdown 129.4，仍是及格线
  的 4–10 倍；默认 wgpu/D3D12 的 idle 445.4 高于任何对手的整机占用，且默认不得改为 software，
  所以默认路径首先必须消掉约 335 MiB 的 D3D12 驱动栈。
- 即便默认路径换成轻量 GPU（GL 约 124–130）或软件（约 109），离 10.8/24.2 仍有约 90–100 MiB
  的 egui/字体/缓冲基线（字体约 53.5）；要进入 10–24 MiB 区间，需要替换窗口/绘图层
  （eframe+egui+wgpu → 原生 Win32/GDI 或等价自绘）并把字体改为按需加载。
- LSP 整树：五家的 rust-analyzer 本身占 402–433 MiB；及格线 winc 441.6 留给主进程的余量只有
  约 0–10 MiB，而 silens 的 RA 约 428 加 rustup、两个 proc-macro-srv、conhost 已约 476。
  也就是说即使主进程为零，沿用同款 rust-analyzer 启动方式也过不了 winc；LSP 场景要达标
  必须同时降 RA 自身的占用（启动参数、能力裁剪、避免多余代理进程等）和主进程基线。
- 结论：严格目标 = 换壳（窗口/渲染/UI）+ 字体按需 + 存储层分块/磁盘驻留 + LSP 预算控制，
  是跨多个子系统的长期重构（悬停浮窗、Markdown 分页、主题、IME、设置页、LSP 都依赖 egui 的
  文本与事件模型），不是参数调整能覆盖。在没有这项投入前，现有架构只能做到“策略级治理 +
  文件级开销接近对手”，做不到逐场景绝对值不高于所有对手。

## 仍存差距与后续选项

1. **基线 445 MiB 来自渲染栈**：D3D12 后端比软件路径（110 MiB）多约 335 MiB，比 GL 路径
   （约 124–130 MiB）多约 315 MiB。现有记录选择 GPU 默认是为了绘制与拖动性能（软件路径有
   整屏重绘成本，GPU 的 GL 路径曾在实时拖动时阻塞）。用户已明确默认渲染器不得设为 software
   （conventions.md「渲染器」），所以严格目标不能靠改默认到软件渲染达成；软件渲染只作显式
   对照选项，严格目标见上一节评估。
2. **字体与字形缓存约 53.5 MiB**：可做按需加载/上限淘汰，但收益上限有限（相对 445 的约
   12%），且可能影响首屏与滚动平滑，本次未动。
3. **1–32 MiB 文件**仍整篇进 rope（10 MB 文本 +35 MiB），这是原有编辑模型的基本盘；要
   追平 lite/winc 需要改存储层（分块/按行缓存/磁盘驻留 + 编辑面按需载入），成本高。
4. **LSP 场景（公平复测后）**：五家 RA 现在都索引了 fixture，整树 Private silens 871.0 最高，
   winc 441.6 最低，lite 453.2、idetea 642.8、ochrepad 773.8 居中。silens 与 lite/winc 的
   整树差（约 418–429 MiB）几乎全部来自主进程基线；RA 本身 silens 约 428，与 lite/winc 的
   430–432 相当。要降整树同样指向主进程的渲染栈与字体基线，而不是 LSP 子进程管理。

## 复现

```powershell
# 构建三个 std-only、单文件的工具（fixtures / mem_monitor / summarize，见 scripts/mem-bench/README.md）
rustc --edition 2024 -O scripts\mem-bench\mem_monitor.rs -o target\mem-bench\mem_monitor.exe
rustc --edition 2024 -O scripts\mem-bench\summarize.rs -o target\mem-bench\summarize.exe
rustc --edition 2024 -O scripts\mem-bench\fixtures.rs -o target\mem-bench\fixtures.exe
# 采样与汇总（--data / --apps-src 指向样本目录与对手便携副本目录，见 README）
target\mem-bench\mem_monitor.exe --editors silens --scenarios idle,open_1mb,open_10mb,open_100mb,code_8mb_rs,json_4mb_json,longline_4mb_txt,markdown_2mb_md,table_2mb_csv --lsp off --reps 3 --out after.tsv --log after_runs.tsv
target\mem-bench\summarize.exe after.tsv after_summary.md
# 低内存选项（软件渲染）
target\mem-bench\mem_monitor.exe --editors silens --silens-renderer software --scenarios idle,open_1mb,open_10mb,open_100mb,code_8mb_rs,json_4mb_json,longline_4mb_txt,markdown_2mb_md,table_2mb_csv --lsp off --reps 3 --out software.tsv --log software_runs.tsv
target\mem-bench\summarize.exe software.tsv software_summary.md
# LSP 整树公平复测（五家，lsp_rust，LSP on；采样器会把 idetea 的 cwd 设为 fixtures\rustapp）
target\mem-bench\mem_monitor.exe --editors silens,idetea,lite,winc,ochrepad --scenarios lsp_rust --lsp on --reps 3 --out lsp.tsv --log lsp_runs.tsv
target\mem-bench\summarize.exe lsp.tsv lsp_summary.md
```

上一轮实测使用的样本在 `%TEMP%\editor-fair-bench\work\data`、对手便携副本在
`%TEMP%\editor-fair-bench\apps`（经 `--data` / `--apps-src` 传入）。用 `fixtures.exe`
重新生成的样本与旧样本同名、同大小（json-4mb.json 相差 1 字节）。ochrepad 不认 `APPDATA`
环境变量，每次运行会重置真实的 `%APPDATA%\ochrepad` 配置，详见 `scripts/mem-bench/README.md`。

相关：[架构说明](architecture.md)、[性能基线](bench-baseline.md)、
[五家编辑器 UI 与内存策略对照](editor-strategies.md)。
