# just-open Markdown 样本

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
\int_0^1 x^2 \, dx = \frac{1}{3}
$$

## 其他

- 转义：\*not italic\*
- 长链接：<https://example.com/a/very/long/path?with=query&and=more>
- 分隔线：

---

最后一行没有块级元素，用于测试尾部间距。
