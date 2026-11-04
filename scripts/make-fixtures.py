#!/usr/bin/env python3
"""Regenerate the fixture corpus under tests/fixtures/.

Small fixtures are committed to the repository. Large ones go to
tests/fixtures/generated/, which is gitignored. Nothing outside
tests/fixtures/ is touched.

Requires Python 3.10+ with python-docx, openpyxl, python-pptx and Pillow:

    python scripts/make-fixtures.py
"""

from __future__ import annotations

import codecs
import io
import random
import zipfile
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / "tests" / "fixtures"


def write_bytes(relative: str, data: bytes) -> None:
    """Write data to tests/fixtures/<relative>, creating parents as needed."""
    path = FIXTURES / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)
    shown = str(path.relative_to(ROOT))
    print(f"  {shown:<62} {len(data):>10,} B")


def write_text(relative: str, text: str, encoding: str = "utf-8") -> None:
    write_bytes(relative, text.encode(encoding))


# --------------------------------------------------------------------------- #
# Text encodings
# --------------------------------------------------------------------------- #

def make_text_fixtures() -> None:
    write_text(
        "text/plain-utf8.txt",
        "just-open\n"
        "纯文本示例：中文、emoji 🙂🚀、行尾空格   \n"
        "tab\tseparated\tvalues\n"
        "last line\n",
    )
    write_bytes(
        "text/utf8-bom.txt",
        codecs.BOM_UTF8 + "UTF-8 with BOM\n中文内容\n".encode("utf-8"),
    )
    write_bytes("text/gbk.txt", "GBK 编码示例\n中文内容：你好，世界。\n".encode("gbk"))
    write_bytes(
        "text/utf16le.txt",
        codecs.BOM_UTF16_LE + "UTF-16LE 编码示例\n中文内容\n".encode("utf-16-le"),
    )
    write_bytes(
        "text/crlf.txt",
        b"windows line endings\r\nsecond line\r\n\xe4\xb8\xad\xe6\x96\x87\r\n",
    )
    write_bytes(
        "text/mixed-newlines.txt",
        b"line one\nline two\r\nline three\rline four\n",
    )
    write_bytes("text/empty.txt", b"")
    write_text("text/no-trailing-newline.txt", "no newline at end of file")
    write_text("text/no-extension", "无扩展名的文本文件\nno extension here\n")


# --------------------------------------------------------------------------- #
# Code and markup
# --------------------------------------------------------------------------- #

SAMPLE_PY = '''#!/usr/bin/env python3
"""A tiny module used as a syntax-highlighting fixture."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Iterable


@dataclass(frozen=True)
class Entry:
    name: str
    size: int


def total(entries: Iterable[Entry]) -> int:
    return sum(entry.size for entry in entries)


def classify(size: int) -> str:
    match size:
        case 0:
            return "empty"
        case n if n < 1024:
            return "small"
        case _:
            return "large"


if __name__ == "__main__":
    items = [Entry("笔记.md", 0), Entry("demo.py", 2048)]
    print(f"总计 {total(items)} 字节")
    for item in items:
        print(item.name, classify(item.size), "🙂")
'''

SAMPLE_TS = '''interface Entry {
  readonly name: string;
  size: number;
}

export function total(entries: readonly Entry[]): number {
  return entries.reduce((sum, entry) => sum + entry.size, 0);
}

export const first = <T>(items: readonly T[]): T | undefined => items[0];

// 中文注释：用于测试高亮与字宽
const entries: Entry[] = [
  { name: "笔记.md", size: 0 },
  { name: "demo.ts", size: 2048 },
];
console.log(`总计 ${total(entries)} 字节`, first(entries));
'''

SAMPLE_JSON = '''{
  "name": "just-open",
  "version": "0.1.0",
  "中文键": "值",
  "nested": {
    "array": [1, 2.5, -3, null, true, false],
    "escaped": "line\\nbreak\\ttab \\"quoted\\" \\u4e2d\\u6587",
    "empty": {}
  },
  "emoji": "🙂🚀"
}
'''

SAMPLE_YAML = '''# Deployment-ish fixture with anchors and a multiline string.
name: just-open
version: 0.1.0
enabled: true
retries: 3
ratio: 0.75
nothing: null
tags: [text, office, binary]
defaults: &defaults
  encoding: utf-8
  newline: lf
overrides:
  <<: *defaults
  encoding: gbk
notes: |
  第一行
  第二行：中文与 emoji 🙂
sample_date: 2026-01-05
'''

SAMPLE_TOML = '''# Cargo-ish fixture with every common value shape.
name = "just-open"
version = "0.1.0"
edition = "2024"
keywords = ["viewer", "text", "中文"]
enabled = true
ratio = 0.75
released = 2026-01-05

[package.metadata]
description = "示例：用于测试 TOML 高亮"
authors = ["just-open contributors"]

[features]
default = ["gui"]
gui = ["dep:eframe"]
office = []

[[bin]]
name = "just-open"
path = "src/main.rs"
'''

SAMPLE_SH = '''#!/usr/bin/env bash
set -euo pipefail

readonly ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

log() {
  printf '[%s] %s\\n' "$(date +%H:%M:%S)" "$*"
}

main() {
  local files=("$@")
  if [[ ${#files[@]} -eq 0 ]]; then
    log "没有参数：用法 ./demo.sh <file...>"
    return 1
  fi
  for file in "${files[@]}"; do
    log "打开 ${ROOT}/${file}"
  done
}

main "$@"
'''


def make_code_fixtures() -> None:
    write_text("code/sample.py", SAMPLE_PY)
    write_text("code/sample.ts", SAMPLE_TS)
    write_text("code/sample.json", SAMPLE_JSON)
    write_text("code/sample.yaml", SAMPLE_YAML)
    write_text("code/sample.toml", SAMPLE_TOML)
    write_text("code/sample.sh", SAMPLE_SH)


KITCHEN_SINK_MD = '''# just-open Markdown 样本

这是一个用于测试 Markdown 渲染的样本：**粗体**、*斜体*、`行内代码`、[链接](https://example.com)、
emoji 🙂🚀，以及中文与 English 混排。

## 列表

- 无序第一项
- 无序第二项
  - 嵌套项
- [x] 已完成的任务
- [ ] 未完成的任务

1. 有序第一项
2. 有序第二项

> 引用：文字必须可选中、可搜索。
> 第二行引用。

## 代码块

```python
def hello(name: str) -> None:
    print(f"你好，{name} 🙂")
```

```rust
fn main() {
    println!("hi");
}
```

## 表格

| 类型 | 示例 | 说明 |
|---|---|---|
| 文本 | `.md` | 纯文本 |
| 容器 | `.docx` | 归档结构 |
| 二进制 | `.dll` | 十六进制 |

## 数学

行内公式 $E = mc^2$，块级公式：

$$
\\int_0^1 x^2 \\, dx = \\frac{1}{3}
$$

## 其他

- 转义：\\*not italic\\*
- 长链接：<https://example.com/a/very/long/path?with=query&and=more>
- 分隔线：

---

最后一行没有块级元素，用于测试尾部间距。
'''


def make_markdown_fixture() -> None:
    write_text("markdown/kitchen-sink.md", KITCHEN_SINK_MD)


# --------------------------------------------------------------------------- #
# Images
# --------------------------------------------------------------------------- #

def make_image_fixtures() -> bytes:
    from PIL import Image, ImageDraw

    image = Image.new("RGB", (64, 64), "#ffffff")
    draw = ImageDraw.Draw(image)
    for y in range(0, 64, 8):
        for x in range(0, 64, 8):
            if (x // 8 + y // 8) % 2 == 0:
                draw.rectangle((x, y, x + 7, y + 7), fill="#2f6fed")
    draw.rectangle((0, 0, 63, 63), outline="#1f2937")

    png_buffer = io.BytesIO()
    image.save(png_buffer, format="PNG")
    png_bytes = png_buffer.getvalue()
    write_bytes("image/sample.png", png_bytes)

    jpg_buffer = io.BytesIO()
    image.save(jpg_buffer, format="JPEG", quality=85)
    write_bytes("image/sample.jpg", jpg_buffer.getvalue())

    write_text(
        "image/sample.svg",
        '''<svg xmlns="http://www.w3.org/2000/svg" width="200" height="120" viewBox="0 0 200 120">
  <rect width="200" height="120" fill="#f8fafc"/>
  <circle cx="40" cy="40" r="24" fill="#2f6fed"/>
  <rect x="80" y="24" width="96" height="32" rx="6" fill="#1f2937"/>
  <text x="128" y="46" font-family="sans-serif" font-size="16" fill="#ffffff"
        text-anchor="middle">just-open</text>
  <text x="100" y="96" font-family="sans-serif" font-size="14" fill="#334155"
        text-anchor="middle">矢量示例 · SVG</text>
</svg>
''',
    )
    return png_bytes


# --------------------------------------------------------------------------- #
# Binary
# --------------------------------------------------------------------------- #

def make_binary_fixtures() -> None:
    write_bytes(
        "binary/sample.bin",
        b"JUSTOPEN\x00" + bytes(range(256)) * 4 + b"\n",
    )

    dll = bytearray(4096)
    dll[0:2] = b"MZ"
    dll[0x3C:0x40] = (0x80).to_bytes(4, "little")
    dll[0x40:0x50] = b"PE\x00\x00FAKE\x00\x00\x00\x00"
    marker = b"This is a fixture, not a real DLL."
    dll[0x80:0x80 + len(marker)] = marker
    write_bytes("binary/sample.dll", bytes(dll))


# --------------------------------------------------------------------------- #
# Container (zip)
# --------------------------------------------------------------------------- #

def make_zip(png_bytes: bytes) -> None:
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w") as archive:
        def add(name: str, data: bytes) -> None:
            info = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o100644 << 16
            archive.writestr(info, data)

        directory = zipfile.ZipInfo("docs/", date_time=(1980, 1, 1, 0, 0, 0))
        directory.external_attr = (0o040755 << 16) | 0x10
        archive.writestr(directory, b"")

        add("README.txt", "容器样本：解压后应得到 4 个文件和一个目录。\n".encode("utf-8"))
        add("docs/note.md", "# 内部 Markdown\n\n点进容器后再按内容显示。\n".encode("utf-8"))
        add("data/values.csv", "name,value\nalpha,1\nbeta,2\n".encode("utf-8"))
        add("image/sample.png", png_bytes)
        add("binary/blob.bin", bytes(range(256)))

    write_bytes("container/sample.zip", buffer.getvalue())


# --------------------------------------------------------------------------- #
# Office (docx / xlsx / pptx)
# --------------------------------------------------------------------------- #

def make_docx(png_path: Path) -> None:
    from docx import Document
    from docx.shared import Inches

    document = Document()
    document.core_properties.title = "just-open DOCX fixture"
    document.core_properties.author = "just-open"

    document.add_heading("just-open 示例文档", level=0)
    document.add_paragraph("用于测试 DOCX 结构化预览：标题、列表、表格、图片与分页。")

    document.add_heading("文本与格式", level=1)
    paragraph = document.add_paragraph()
    paragraph.add_run("粗体").bold = True
    paragraph.add_run("、")
    paragraph.add_run("斜体").italic = True
    paragraph.add_run("、")
    mono = paragraph.add_run("等宽字体")
    mono.font.name = "Consolas"

    document.add_heading("列表", level=2)
    for item in ("第一项", "第二项", "第三项"):
        document.add_paragraph(item, style="List Bullet")
    for item in ("步骤一", "步骤二"):
        document.add_paragraph(item, style="List Number")

    document.add_heading("表格", level=2)
    table = document.add_table(rows=3, cols=3)
    table.style = "Table Grid"
    values = (("名称", "数量", "说明"), ("alpha", "1", "第一行"), ("beta", "2", "第二行"))
    for row_index, row in enumerate(values):
        for column_index, value in enumerate(row):
            table.cell(row_index, column_index).text = value

    document.add_heading("图片", level=2)
    document.add_picture(str(png_path), width=Inches(1.5))

    document.add_page_break()
    document.add_heading("第二页", level=1)
    document.add_paragraph("用于测试分页与页内结构。")

    buffer = io.BytesIO()
    document.save(buffer)
    write_bytes("office/sample.docx", buffer.getvalue())


def make_xlsx() -> None:
    from openpyxl import Workbook
    from openpyxl.styles import Alignment, Font, PatternFill
    from openpyxl.utils import get_column_letter

    workbook = Workbook()
    sheet = workbook.active
    sheet.title = "数据"

    sheet.merge_cells("A1:E1")
    sheet["A1"] = "示例工作簿"
    sheet["A1"].font = Font(size=14, bold=True)
    sheet["A1"].alignment = Alignment(horizontal="center")

    headers = ("日期", "名称", "数量", "单价", "金额")
    for column, header in enumerate(headers, start=1):
        cell = sheet.cell(row=2, column=column, value=header)
        cell.font = Font(bold=True)
        cell.fill = PatternFill("solid", fgColor="DDEBF7")

    rows = (
        (date(2026, 1, 5), "笔记本", 2, 12.5),
        (date(2026, 1, 6), "中性笔", 10, 2.0),
        (date(2026, 1, 7), "文件夹", 3, 8.8),
        (date(2026, 1, 8), "马克杯", 1, 39.0),
    )
    for offset, (day, name, quantity, price) in enumerate(rows):
        row = 3 + offset
        sheet.cell(row=row, column=1, value=day).number_format = "yyyy-mm-dd"
        sheet.cell(row=row, column=2, value=name)
        sheet.cell(row=row, column=3, value=quantity)
        sheet.cell(row=row, column=4, value=price).number_format = '"¥"#,##0.00'
        sheet.cell(row=row, column=5, value=f"=C{row}*D{row}").number_format = '"¥"#,##0.00'

    total_row = 3 + len(rows)
    sheet.cell(row=total_row, column=2, value="合计").font = Font(bold=True)
    for column in (3, 5):
        letter = get_column_letter(column)
        cell = sheet.cell(
            row=total_row,
            column=column,
            value=f"=SUM({letter}3:{letter}{total_row - 1})",
        )
        cell.font = Font(bold=True)

    sheet.freeze_panes = "A3"
    for column, width in enumerate((12, 18, 8, 10, 12), start=1):
        sheet.column_dimensions[get_column_letter(column)].width = width

    notes = workbook.create_sheet("说明")
    notes["A1"] = "说明"
    notes["A1"].font = Font(bold=True, size=12)
    notes["A2"] = (
        "这个工作簿用于测试 xlsx 结构预览：多工作表、合并单元格、日期、"
        "货币格式、公式与中文。公式没有缓存值，读取时可能为空。"
    )
    notes["A2"].alignment = Alignment(wrap_text=True, vertical="top")
    notes.column_dimensions["A"].width = 60

    buffer = io.BytesIO()
    workbook.save(buffer)
    write_bytes("office/sample.xlsx", buffer.getvalue())


def make_pptx(png_path: Path) -> None:
    from pptx import Presentation
    from pptx.util import Inches

    presentation = Presentation()

    slide = presentation.slides.add_slide(presentation.slide_layouts[0])
    slide.shapes.title.text = "just-open 示例演示"
    slide.placeholders[1].text = "PPTX 结构预览样本"
    slide.notes_slide.notes_text_frame.text = "备注：用于测试演讲者备注提取。"

    slide = presentation.slides.add_slide(presentation.slide_layouts[1])
    slide.shapes.title.text = "要点"
    frame = slide.placeholders[1].text_frame
    frame.text = "第一点：标题与正文"
    for text in ("第二点：中文与 emoji 🙂", "第三点：多级列表"):
        paragraph = frame.add_paragraph()
        paragraph.text = text
        paragraph.level = 1

    slide = presentation.slides.add_slide(presentation.slide_layouts[5])
    slide.shapes.title.text = "表格"
    table = slide.shapes.add_table(
        3, 2, Inches(1), Inches(1.8), Inches(6), Inches(1.8)
    ).table
    values = (("名称", "数量"), ("alpha", "1"), ("beta", "2"))
    for row_index, row in enumerate(values):
        for column_index, value in enumerate(row):
            table.cell(row_index, column_index).text = value

    slide = presentation.slides.add_slide(presentation.slide_layouts[5])
    slide.shapes.title.text = "图片"
    slide.shapes.add_picture(str(png_path), Inches(1), Inches(1.8), width=Inches(2))

    buffer = io.BytesIO()
    presentation.save(buffer)
    write_bytes("office/sample.pptx", buffer.getvalue())


# --------------------------------------------------------------------------- #
# Large generated fixtures (gitignored)
# --------------------------------------------------------------------------- #

def make_generated_fixtures() -> None:
    levels = ("INFO", "WARN", "ERROR", "DEBUG")
    modules = ("app", "viewer", "decode", "render")
    lines = []
    for index in range(20_000):
        lines.append(
            f"2026-01-01T{index // 3600 % 24:02d}:{index // 60 % 60:02d}:{index % 60:02d}Z "
            f"{levels[index % 4]:<5} {modules[index % 4]}[{1000 + index % 50}] "
            f"第 {index} 行：打开 sample-{index % 97}.txt"
        )
    write_bytes("generated/twenty-thousand-lines.log", ("\n".join(lines) + "\n").encode("utf-8"))

    long_line = ("The quick brown fox 敏捷的棕色狐狸 " * 8000) + "\n"
    write_bytes("generated/long-line.txt", long_line.encode("utf-8"))

    write_bytes("generated/random-1mb.bin", random.Random(20261027).randbytes(1024 * 1024))


def main() -> None:
    FIXTURES.mkdir(parents=True, exist_ok=True)

    print("text")
    make_text_fixtures()

    print("code / markdown")
    make_code_fixtures()
    make_markdown_fixture()

    print("image")
    png_bytes = make_image_fixtures()

    print("binary")
    make_binary_fixtures()

    print("container")
    make_zip(png_bytes)

    print("office")
    make_docx(FIXTURES / "image/sample.png")
    make_xlsx()
    make_pptx(FIXTURES / "image/sample.png")

    print("generated (gitignored)")
    make_generated_fixtures()

    print("done")


if __name__ == "__main__":
    main()
