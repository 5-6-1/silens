interface Entry {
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
