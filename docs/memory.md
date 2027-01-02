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
  可低至 4 KiB）、编辑用的 piece table、128 KiB 的块读与有限位置记忆；窗口用 winit，界面、
  排版与绘制由 CPUI（`cpui-render`）在 CPU 上完成。空闲 10.8 MiB、100 MB 文件 26.8 MiB、
  2 MB Markdown 31.8 MiB，是“近乎与文件大小无关”的一端。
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

### 低内存选项：软件渲染（2027-01-02，3 轮中位数）

`renderer = software`（或单次启动加 `--software` / 环境变量 `SILENS_RENDERER=software`）
走 CPU 自绘窗口，不加载 GPU 驱动栈。默认后端仍是 wgpu/D3D12；用户已于 2027-01-02 解除
“默认不得设为 software”的约束（见 conventions.md「渲染器」），software 可作为默认候选，
切换前需同时评估手感（本轮未量化帧时间）。

下表是映射索引修正后重测（`--editors silens --silens-renderer software --reps 3`，不带
`--silens-facts`，失败 0）。“software 旧批次”是同日索引修正前的采样，供看变化：

| 场景 | 默认 wgpu/D3D12 | software 旧批次 | software 最新中位 [最小–最大] | 最新 software 的最低对手 |
|---|---:|---:|---:|---:|
| idle | 445.4 | 108.8 | 110.2 [109.3–110.4] | winc 10.8 |
| open_1mb | 456.6 | 128.0 | 129.7 [129.4–129.9] | lite 24.2 |
| open_10mb | 481.1 | 154.1 | 154.6 [154.0–154.9] | winc/lite 38.1 |
| open_100mb | 467.2 | 143.1 | **132.7 [131.8–133.4]** | winc 26.8 |
| code_8mb_rs | 479.0 | 153.4 | 153.0 [152.3–155.3] | winc 35.9 |
| json_4mb_json | 490.5 | 154.1 | 157.2 [153.2–158.2] | winc 31.0 |
| longline_4mb_txt | 473.3 | 136.3 | 139.6 [137.3–142.6] | winc 31.3 |
| markdown_2mb_md | 461.4 | 129.4 | 131.3 [129.2–132.3] | lite 29.5 |
| table_2mb_csv | 481.3 | 147.5 | 147.1 [146.7–151.9] | lite 25.8 |

最新 software Working Set：idle 127.0、open_1mb 148.1、open_10mb 170.5、open_100mb 248.2、
code_8mb_rs 172.0、json_4mb_json 171.7、longline_4mb_txt 157.9、markdown_2mb_md 148.2、
table_2mb_csv 163.4 MiB；首窗可见时间中位 286–360 ms（旧 software 批次 178–290 ms，受系统
噪声影响，不能归因于本轮代码）。小场景相比旧批次有 ±1–3 MiB 的批次波动；100 MB 从 143.1
降到 132.7（-10.4 MiB）是映射索引去重带来的确定收益（见下节）。相对名次：silens 最新
software 在 9 个场景都低于 idetea 与 ochrepad，open_100mb（132.7 对 179.4）也低于 lite；
但仍高于 lite 的小文件/编辑场景和 Winc 的全部场景，未做到“任何场景都不高于任何对手”。

### software 内存来源拆解（`SILENS_MEM_FACTS` 阶段日志）

给软件 shell 加默认关闭的诊断环境变量 `SILENS_MEM_FACTS=<log path>`（`src/runtime/
mem_facts.rs`，挂在 `software_shell` 下以免主函数超行数预算）：在进入、shell/字体、窗口就绪、
首帧、纹理上传、像素缓冲和呈现阶段打印进程 Private/WS（`GetProcessMemoryInfo`）及像素/纹理/
字体字节。`mem_monitor` 用 `--silens-facts` 打开它，正式对比表不加该参数。空闲稳定窗口
（1150×1390@200%）的单次日志（Private，MB，括号 MiB）：

| 阶段 | 读数 | 本阶段增量 | 说明 |
|---|---:|---:|---|
| 进程进入 | 13.27 (12.65) | — | 进程与框架基础 |
| 字体安装前（`fonts_begin`） | 16.24 (15.49) | +2.97 | 软件 shell 与 egui 上下文 |
| 字体安装完成（`fonts_total`） | 79.97 (76.27) | **+63.73 (60.78)** | 13 个 face 原始字节 56,889,340（54.25 MiB），其余为解析/缓存；最大单一可控项 |
| 窗口就绪（`window_ready`） | 92.97 (88.66) | +13.00 (12.40) | 原生窗口、GDI/USER 对象（14/19）与窗口表面 |
| 像素缓冲（`after_pixels`） | 105.79 (100.89) | +12.82 (12.23) | softbuffer 像素缓冲 6,394,000 字节（1150×1390）等 |
| 首帧纹理上传（`frame_textures`） | 133.15 (126.98) | 瞬时峰值 | 首次字体图集/纹理 delta，随后大部分释放 |
| 稳态（t≈5.9 s） | 117.67 (112.23) | +11.88（相对 after_pixels） | egui 字形/布局缓存、纹理与像素缓冲保留；对应 3 轮中位 idle 110.2 MiB，差异来自采样时点与批次 |

由此，software 约 110 MiB 稳态构成：进程/框架底约 13 MB、字体系统约 64 MB（原始字体 54.25 MiB
为最大来源；CJK 19.70 MB、CJK bold 16.88 MB、Hangul 13.46 MB 三个大 face 占原始字节约 88%）、
窗口+软件表面约 26 MB、首帧后保留的 egui/纹理/布局约 12 MB；首帧瞬时还会多约 27 MB。
这解释了为什么 software 下字体是唯一值得先动的应用级大头，而窗口/egui 是继续下降的硬底。

### 大文件映射索引：真实问题与修正

`src/mapped.rs` 旧实现有两处重复内存：

- `Index.starts` 按 `len / 40` 预分配：100 MB 文件一次预留 20,971,520 字节（20 MiB），
  对少行超长文件明显过配；
- `scan` 在局部 `Vec` 中边扫边建行首索引，扫完再整体替换进共享 `Index`：扫描期间共享索引
  与本地影子**同时存在两份**（100 MB 又是约 20 MiB 影子），随后本地向量释放。

修正：`starts` 从空 `Vec` 开始、每 4 MiB 块在写锁内直接追加、扫完 `shrink_to_fit()`。100 MB
文件 1,248,305 行：旧共享容量 20,971,520 字节 + 扫描时本地影子峰值约同量级；新最终容量
9,986,440 字节（约 9.52 MiB，恰为行数×8），无影子。同阶段 `mapped_scanned` 的 Private：
旧 120,311,808（114.7 MiB，t=406 ms）→ 新 108,892,160（103.9 MiB，t=244 ms），降 11.4 MB。
3 轮 `open_100mb` 中位 143.1 → 132.7 MiB（-10.4 MiB）；Working Set 248.2 MiB 基本不变
（映射文件页仍在工作集，不计入 Private）。

大文件拟合（最新 software，Private）：`open_1mb` 129.7、`open_10mb` 154.6、`open_100mb`
132.7、idle 110.2 MiB。1–10 MiB 属自动整篇进 rope 的区间，经验线性拟合
`Private ≈ 126.9 + 2.77 × 文件MiB`（即每 MiB 文本约 2.8 MiB 内存）；>64 MiB 走映射后
不随文件字节线性增长，`open_100mb` 比 idle 只多约 22.5 MiB，其中行首索引 9.52 MiB，其余
约 13 MiB 是视图/布局等固定开销；索引随行数（8 字节/行）而不是文件字节增长。仍未解决的是
1–32 MiB 编辑模型整篇进 rope 的基本盘。

### software 模式 LSP 拆解（`lsp_rust`，`--lsp both`，3 轮中位）

| 指标 | 默认 wgpu 公平复测 | software（本轮） | 最低对手 |
|---|---:|---:|---:|
| 主进程 Private（MiB） | 447.0 | 117.5 [117.3–119.8] | winc 11.4 |
| 整树 Private（MiB） | 871.0 | 544.0 [541.8–554.4] | winc 441.6 |
| 整树 Working Set（MiB） | 951.1 | 614.1 [613.5–622.1] | winc 519.2 |
| 首窗可见时间（ms） | 212 | 258 [217–318] | ochrepad 120 |

software LSP on 时主进程 117.5 与 LSP off 的 `lsp_rust` 117.7 / idle 110.2 相差很小，说明
语言服务客户端本身没有在主进程留下量级上的增长；整树增量全部在子进程：每次运行约
424.2–437.1 MiB（r1 437.1、r2 424.2、r3 424.3），其中 rust-analyzer 约 414.5–427.3 MiB
（两次运行 414.5/414.6，一次 427.3；同批次波动），rustup 2.8、conhost 1.2、两个
rust-analyzer-proc-macro-srv 各 2.9 MiB。相对五家公平表，software 让 silens 整树从 871.0
降到 544.0（-327.0，-37.5%），名次从第 1 高降到第 3（低于 idetea 642.8、ochrepad 773.8，
高于 lite 453.2、winc 441.6，距 winc 仍 +102.4 MiB）。差距现在主要仍是主进程基线
（117.5 对 winc 11.4，约 +106 MiB）；即使把主进程降到零，仅子进程约 424 MiB 也已接近
winc 整树 441.6，因此 LSP 场景要追平还需同时削减 rust-analyzer 的启动参数/代理进程。

质量门（2027-01-02，本次改动后）：`cargo fmt --check` 通过，`cargo clippy --all-targets --
-D warnings` 零警告，`cargo test` 1999 passed / 0 failed / 2 ignored（另有 9 个集成测试通过）。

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

## 严格目标的评估（2027-01-02 更新）

严格口径不变：每个场景的占用不高于最低的对手。用户已于 2027-01-02 解除“默认渲染器不得设为
`software`”的约束（见 conventions.md「渲染器」），所以 software 可作默认候选；但按最新实测，
它仍不足以达标：

| 场景 | 及格线（最低者） | silens software 最新 | 倍数 |
|---|---:|---:|---:|
| idle | 10.8（winc） | 110.2 | 10.2× |
| open_1mb | 24.2（lite） | 129.7 | 5.4× |
| open_10mb | 38.1（winc/lite） | 154.6 | 4.1× |
| open_100mb | 26.8（winc） | 132.7 | 5.0× |
| code_8mb_rs | 35.9（winc） | 153.0 | 4.3× |
| json_4mb_json | 31.0（winc） | 157.2 | 5.1× |
| longline_4mb_txt | 31.3（winc） | 139.6 | 4.5× |
| markdown_2mb_md | 29.5（lite） | 131.3 | 4.5× |
| table_2mb_csv | 25.8（lite） | 147.1 | 5.7× |
| LSP lsp_rust 整树 | 441.6（winc） | 544.0 | 1.23× |

- 默认 wgpu/D3D12 的 idle 445.4 高于任何对手的整机占用；若默认切到 software 可降到约 110，
  但 idle 仍是 winc 10.8 的约 10 倍，全部 LSP off 场景仍是各自最低者的 4–10 倍。
- software 的 110 MiB 构成已量出：字体约 64 MB（原始 54.25 MiB）、窗口/表面约 26 MB、egui/保留
  约 12 MB、进程底约 13 MB。即使把字体按需化到只留少量脸，窗口+egui+进程底仍有约 50–60 MB，
  离 10–24 MiB 的 winc/lite 区间还差一整个轻量 UI 层；要进入该区间，仍需替换窗口/绘图层
  （eframe+egui+wgpu → Winc 式轻量自绘 UI）并把字体改为按需加载。
- LSP 整树：五家 RA 本身占 402–433 MiB；最新 software silens 整树 544.0 中主进程 117.5、
  子进程约 424–437（RA 约 415–427）。要过 winc 441.6，既要把主进程降到约 10 MiB 量级，也要
  同时降 RA 自身占用（启动参数、能力裁剪、避免多余代理进程）。
- 结论不变：严格目标 = 换壳（窗口/渲染/UI）+ 字体按需 + 存储层分块/磁盘驻留 + LSP 预算控制，
  是跨多个子系统的长期重构；映射索引去重和 Markdown 页预算只是把“自伤”和明显重复去掉，
  不改变这一架构判断。

## 仍存差距与后续选项

1. **默认渲染器与软件基线**：software 已允许作默认候选（conventions.md），切换到它可把
   空闲从 445.4 降到约 110 MiB（-75%），但软件路径整屏 CPU 重绘的手感本轮未量化，且需要
   在字体/窗口/egui 层继续下降才有量级变化；本轮未改默认值，只做归因。软件路径本身剩下的
   大头是字体安装 +63.7 MB（见上），其次是窗口/软件表面约 26 MB 与首帧后 egui 保留约 12 MB。
2. **字体按需加载/限量**：13 个 face 原始 56.9 MB，其中 CJK bold 16.88 MB + Hangul 13.46 MB
   共 30.34 MB 是中文界面主字体以外的脸，可按语言/字符按需挂载或设上限；若能在不回归中文
   界面与首次渲染的前提下延迟这两张脸，字体安装 Private 有望从约 64 MB 降到约 30–35 MB
   量级（乐观估计 idle 降到约 75–80 MiB，需实现后实测）。这是目前性价比最高的应用级优化，
   但本轮未实现，需独立改动与中文/韩文显示验收。
3. **大文件**：>64 MiB 映射已“基线 + 索引 + 固定开销”，`open_100mb` 132.7 MiB；1–32 MiB
   仍整篇进 rope（10 MB 文本 +44.4 MiB），要追平 winc/lite 需要改存储层（分块/按行缓存/
   磁盘驻留 + 编辑面按需载入），成本高。
4. **LSP 场景（software）**：整树 544.0 MiB，主进程 117.5 已与 idle 相差不大；rust-analyzer
   子进程 414–427 MiB 是整树大头，其次是主进程字体/egui 基线；进一步优化需同时看 RA 启动
   参数与主进程字体/窗口基线。

### 分项优化清单与预期效果（2027-01-02，除注明外均未实施）

基线为 software LSP off 3 轮中位：idle 110.2、open_100mb 132.7、markdown 131.3 MiB。
software 空窗口稳态 `SILENS_MEM_FACTS` 单次日志 117.5 MB（112.2 MiB），其中进程进入
12.65 MiB、egui/shell 上下文 2.83、字体安装 60.78（13 个 face 原始 54.25 MiB = 56,889,340 B，
解析/缓存约 6.5）、窗口/GDI/USER/表面 12.40、像素缓冲 12.23（两份 6.10）、首帧后
egui/纹理/布局 11.33；首帧瞬时 +26.1 MiB。字体原始字节：msyh.ttc 19,704,352 B（18.79 MiB）、
msyhbd.ttc 16,883,552 B（16.10）、malgun.ttf 13,459,196 B（12.84）、malgunbd.ttf 12,600,392 B
（约 12.01）、其余 9 个 face 约 6.5；CJK 主字重 + CJK 粗体 + Hangul 原始字节约占 88%。

| 方向 | 做法 | 预期 Private 节省 | 预期效果（估算） | 前提 / 风险 |
|---|---|---:|---|---|
| ① 去掉软件像素缓冲重复 | `software_shell.rs:100` 的 `self.pixels` 与 `software_present.rs:15-37` surface 之间省掉一份整屏缓冲与 BGRA→RRGGBB blit，直接渲染进呈现缓冲 | 约 6.10 MiB（稳定态） | 叠加②后 idle 约 69–74 MiB | 低–中风险；需要 `softbuffer`/呈现接口配合 |
| ② 按语言懒加载字体 | Hangul/CJK bold 等粗体与次要脸首次用到再读；先保留 CJK 常规与拉丁常规 | 约 24–35 MiB（CJK bold 与 Hangul 原始共 30.34 MiB 加解析开销） | 单独 idle 约 75–80 MiB | 需验收中文粗体、韩文与语言菜单显示 |
| ③ 稀疏映射检查点 | 参照 Winc `large.rs` 每 64 行/64 KiB 的检查点，替代 100 MB 文件中约 1,248,305 行的完整索引 | 约 9.4 MiB（100 MB 场景） | 100 MB 叠加①②后约 82–87 MiB | 需改动 `mapped.rs` 索引结构，均测在内存与查找速度间取舍 |
| ④ 自动完整载入阈值收紧 | `AUTO_LOAD_BYTES` 64 MiB → 16 MiB，对齐 Winc 的 `LARGE_FILE = 16 MiB` | 仅影响 16–64 MiB 文件 | 未实测 | `load_guard_tests` 同步调整；16–64 MB 编辑前需要手动载入 |
| ⑤ 磁盘驻留分块编辑 | Winc 式 LargeText：原文留磁盘，按 128 KiB 块读、行索引检查点；替代 1–32 MiB 整篇 rope | 10 MB 约 15–25 MiB | 叠加后 open_10mb 约 80–95 MiB | 成本高，牵动编辑器存储层 |
| ⑥ 字体共享/mmap | 不再整份 `fs::read` 进 `FontData::from_owned`，改 mmap 或共享底层字体 | 视实现约 40–54 MiB Private，Working Set 未证明 | 不确定 | 需要改 vendored `epaint`/字体后端，不优先 |
| ⑦ egui 缓存清理 | 清理首帧后 egui 保留的纹理/布局缓存 | 约 3–8 MiB | 局部 | 治标，不解决窗口与字体大头 |
| ⑧ 更换 UI/呈现栈 | egui+eframe(wgpu/glow)+softbuffer → CPUI 0.5.0 轻量即时模式 CPU UI | 目标整机 tens-of-MB 级（待实测） | 从根上移除 egui/GPU 栈，并给 D3D12 之外的默认路径 | 正在进行的长期重构，见 `docs/cpui-migration.md` |

其他：LSP 整树（software，`--lsp both`）544.0 MiB = 主进程约 117.5 MiB + 子进程约 424–437 MiB
（rust-analyzer 414.5–427.3、rustup 2.8、conhost 1.2、两个 proc-macro-srv 各 2.9），子进程与
winc（约 430.2）、lite（约 430.4）同级；主进程降下来后整树才可能低于 winc 441.6。

真机约束：当前窗口 1150×1390@200%，CPUI 官网的 28 MB 空闲数据是 800×600，不能直接套用；
CPUI 路线的目标是接近 Winc/lite 的整机区间，具体值以 `scripts/mem-bench` 复测为准。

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
# software 阶段日志（可选，--silens-facts 打开 SILENS_MEM_FACTS，日志写入对应 profile 目录）
target\mem-bench\mem_monitor.exe --editors silens --silens-renderer software --silens-facts --scenarios idle,open_100mb --lsp off --reps 1 --out facts.tsv --log facts_runs.tsv
# software LSP 拆解（lsp_rust，on/off）
target\mem-bench\mem_monitor.exe --editors silens --silens-renderer software --silens-facts --scenarios lsp_rust --lsp both --reps 3 --out lsp_software.tsv --log lsp_software_runs.tsv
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
