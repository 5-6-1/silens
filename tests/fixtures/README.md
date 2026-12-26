# 测试样本

这里的文件用来喂给解码器、渲染器和容器遍历逻辑。它们不是产品资源，不要"优化"它们。

## 两条规则

1. **字节精确**：BOM、GBK、UTF-16、CRLF 本身就是被测对象。`.gitattributes` 里的
   `tests/fixtures/** -text` 阻止 Git 做换行归一化，所以 diff 看起来是二进制，这是故意的。
2. **小的入库，大的生成**：小样本提交进仓库；大样本由 `scripts/make-fixtures.py` 写进
   `generated/`，该目录已 gitignore。

## 目录

| 路径 | 内容 | 用途 |
|---|---|---|
| `text/plain-utf8.txt` | UTF-8 无 BOM，LF，中文 + emoji + 制表符 + 行尾空格 | 基线文本 |
| `text/utf8-bom.txt` | UTF-8 BOM | BOM 识别 |
| `text/gbk.txt` | GBK 中文 | 传统编码解码 |
| `text/utf16le.txt` | UTF-16LE BOM | 双字节编码 |
| `text/crlf.txt` | CRLF | 换行符识别 |
| `text/mixed-newlines.txt` | LF / CRLF / CR 混用 | 混合换行处理 |
| `text/empty.txt` | 0 字节 | 空文件边界 |
| `text/no-trailing-newline.txt` | 末行无换行 | 行数统计与保存 |
| `text/no-extension` | 无扩展名的文本 | "未知文件当文本试" |
| `code/sample.py` `sample.ts` `sample.json` `sample.yaml` `sample.toml` `sample.sh` | 各语言典型结构 | 语法高亮 |
| `markdown/kitchen-sink.md` | 标题、列表、引用、表格、代码块、数学、任务列表 | Markdown 渲染 |
| `image/sample.png` `sample.jpg` `sample.svg` | 64×64 棋盘图；200×120 SVG | 位图 / 矢量图 |
| `binary/sample.bin` | 0x00–0xFF 各 4 次 + 头部 | 十六进制视图 |
| `binary/sample.dll` | 4 KB，MZ 头 + 填充 | 扩展名判为二进制 |
| `container/sample.zip` | 5 个文件 + 1 个目录，含中文、图片、二进制 | 容器遍历 / 嵌套显示 |
| `office/sample.docx` | 标题、段落、粗斜体、列表、3×3 表格、图片、分页 | 归档容器样本（按 ZIP 成员列出） |
| `office/sample.xlsx` | 两个工作表、合并单元格、日期、货币、公式 | 归档容器样本（按 ZIP 成员列出） |
| `office/sample.pptx` | 4 页：标题、要点、表格、图片；含备注 | 归档容器样本（按 ZIP 成员列出） |

`office/*` 是真实的 Office Open XML 包，当前程序把它们按普通 ZIP 归档遍历成员，不解析文档布局，也不显示公式结构。样本里的公式没有缓存值（生成工具不计算），将来做 Office 预览时需要单独处理。

## 生成的样本

`python scripts/make-fixtures.py` 会写：

| 路径 | 内容 | 大小量级 |
|---|---|---|
| `generated/twenty-thousand-lines.log` | 20,000 行日志，中文 + 时间戳 | ~2 MB |
| `generated/long-line.txt` | 单行约 230 KB | ~230 KB |
| `generated/random-1mb.bin` | 固定种子的 1 MiB 随机字节 | 1 MiB |

脚本需要 Python 3.10+ 以及 `python-docx`、`openpyxl`、`python-pptx`、`Pillow`；
不重新生成时不需要它们，样本已经在仓库里。

## 增加样本时

1. 小文件放进上表，并补一行说明。
2. 大文件走 `generated/`，不要提交。
3. 不要用工具"修复"这些文件的换行或编码。
