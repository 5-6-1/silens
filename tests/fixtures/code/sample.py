#!/usr/bin/env python3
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
