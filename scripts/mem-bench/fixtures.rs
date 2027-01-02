use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let root = PathBuf::from(std::env::args().nth(1).expect("data dir"));
    fs::create_dir_all(&root)?;

    // Plain text samples: exact target sizes, one sentence repeated.
    let sentence = "The quick brown fox jumps over the lazy dog. 0123456789 silens fair benchmark line.\n";
    for (name, size) in [
        ("sample-1mb.txt", 1_usize * 1024 * 1024),
        ("sample-10mb.txt", 10_usize * 1024 * 1024),
        ("sample-100mb.txt", 100_usize * 1024 * 1024),
    ] {
        let path = root.join(name);
        if !path.exists() {
            let f = File::create(&path)?;
            let mut w = BufWriter::with_capacity(1 << 20, f);
            let mut written: usize = 0;
            while written < size {
                let take = sentence.len().min(size - written);
                w.write_all(&sentence.as_bytes()[..take])?;
                written += take;
            }
            w.flush()?;
            println!("{}\t{} bytes", path.display(), written);
        }
    }

    // 1. Rust source, 8 MiB.
    let target: usize = 8 * 1024 * 1024;
    let code_path = root.join("code-8mb.rs");
    if !code_path.exists() {
        let f = File::create(&code_path)?;
        let mut w = BufWriter::with_capacity(1 << 20, f);
        let mut written: usize = 0;
        let mut i: usize = 0;
        while written < target.saturating_sub(1024) {
            let s = format!(
"use std::collections::BTreeMap;\n\n#[derive(Debug, Clone)]\npub struct Record{i} {{ pub id: u64, pub name: String, pub score: f64 }}\n\npub fn process_item_{i:07}(input: &Record{i}, index: usize) -> Result<u64, String> {{\n    let mut total: u64 = input.id.wrapping_mul(31).wrapping_add(index as u64);\n    for step in 0..8 {{\n        if step % 2 == 0 {{ total ^= total << 3; }} else {{ total = total.wrapping_add(step * 17); }}\n    }}\n    let label = format!(\"item-{i:07}-{{}}-{{}}\", input.name, input.score as u64);\n    let mut seen: BTreeMap<u64, usize> = BTreeMap::new();\n    seen.insert(input.id, index);\n    Ok(total.wrapping_add(label.len() as u64).wrapping_add(seen.len() as u64))\n}}\n\n");
            w.write_all(s.as_bytes())?;
            written += s.len();
            i += 1;
        }
        w.flush()?;
        println!("{}\t{} bytes", code_path.display(), written);
    }

    // 2. One continuous ASCII line, 4 MiB.
    let line_path = root.join("longline-4mb.txt");
    if !line_path.exists() {
        let chunk = b"The quick brown fox jumps over 13 lazy dogs; token=alpha-0123456789, beta=0.314159, gamma=[ABCDEF] | ";
        let f = File::create(&line_path)?;
        let mut w = BufWriter::with_capacity(1 << 20, f);
        let target: usize = 4 * 1024 * 1024;
        let mut written: usize = 0;
        while written + chunk.len() <= target {
            w.write_all(chunk)?;
            written += chunk.len();
        }
        w.write_all(&chunk[..target - written])?;
        w.flush()?;
        println!("{}\t{} bytes (one line)", line_path.display(), target);
    }

    // 3. Mixed Chinese/English Markdown, 2 MiB.
    let md_path = root.join("markdown-2mb.md");
    if !md_path.exists() {
        let f = File::create(&md_path)?;
        let mut w = BufWriter::with_capacity(1 << 20, f);
        let target: usize = 2 * 1024 * 1024;
        let mut written: usize = 0;
        let mut i: usize = 0;
        while written < target.saturating_sub(2048) {
            let s = format!(
"# 文档章节 {i}\n\n这是一个用于性能测试的 Markdown 段落，包含中文、English、**bold text** 与 `inline_code()`。\n\n## 第一节 列表与引用\n\n- 第一项：解析器与排版引擎\n- 第二项：光标、选区与滚动\n  - 嵌套项目 {i}\n- 第三项：[参考链接](https://example.com/perf/{i})\n\n> 引用文字：测量应该可复现，并且区分启动、稳定状态与交互延迟。\n\n## 第二节 代码\n\n```rust\nfn section_{i}(items: &[u64]) -> u64 {{\n    items.iter().copied().filter(|v| v % 2 == 0).sum()\n}}\n```\n\n| 指标 | 说明 | 目标 |\n|---|---|---|\n| startup | 窗口出现 | 小于 200 ms |\n| memory | 稳定私有内存 | 越低越好 |\n| latency | 输入到画面 | 小于 16 ms |\n\n---\n\n");
            w.write_all(s.as_bytes())?;
            written += s.len();
            i += 1;
        }
        w.flush()?;
        println!("{}\t{} bytes ({} sections)", md_path.display(), written, i);
    }

    // 4. Valid JSON array, roughly 4 MiB.
    let json_path = root.join("json-4mb.json");
    if !json_path.exists() {
        let f = File::create(&json_path)?;
        let mut w = BufWriter::with_capacity(1 << 20, f);
        let target: usize = 4 * 1024 * 1024;
        let mut written: usize = 2;
        w.write_all(b"[\n")?;
        let mut i: usize = 0;
        loop {
            let obj = format!(
"  {{\n    \"id\": {i},\n    \"name\": \"record-{i:07}\",\n    \"active\": {active},\n    \"score\": {score},\n    \"tags\": [\"alpha\", \"beta\", \"gamma\"],\n    \"meta\": {{\"owner\": \"team-{team}\", \"revision\": {rev}}}\n  }}",
                active = if i % 3 == 0 { "true" } else { "false" },
                score = 50 + (i % 50),
                team = i % 17,
                rev = i % 13,
            );
            if written + obj.len() + 4 > target {
                break;
            }
            let next_written = written + obj.len() + 2;
            if next_written + 260 > target {
                w.write_all(obj.as_bytes())?;
                w.write_all(b"\n")?;
                written = next_written;
                break;
            }
            w.write_all(obj.as_bytes())?;
            w.write_all(b",\n")?;
            written += obj.len() + 2;
            i += 1;
        }
        w.write_all(b"]\n")?;
        written += 2;
        w.flush()?;
        println!("{}\t{} bytes ({} objects)", json_path.display(), written, i + 1);
    }

    // 5. CSV table, 2 MiB.
    let csv_path = root.join("table-2mb.csv");
    if !csv_path.exists() {
        let f = File::create(&csv_path)?;
        let mut w = BufWriter::with_capacity(1 << 20, f);
        let header = b"department,project,owner,status,language,stars,downloads,score,updated\n";
        w.write_all(header)?;
        let target: usize = 2 * 1024 * 1024;
        let mut written: usize = header.len();
        let mut i: usize = 0;
        let statuses = ["stable", "preview", "experimental", "maintenance"];
        let langs = ["Rust", "Go", "Python", "TypeScript", "Zig"];
        while written + 160 <= target {
            let line = format!("team-{:03},project-{:06},owner-{:02},{},{},{:05},{:08},{}.{:02},2026-12-{:02}\n",
                i % 120, i, i % 37, statuses[i % statuses.len()], langs[i % langs.len()], (i * 37) % 100000, (i * 7919) % 100000000, 80 + (i % 20), i % 100, 1 + (i % 28));
            w.write_all(line.as_bytes())?;
            written += line.len();
            i += 1;
        }
        w.flush()?;
        println!("{}\t{} bytes, {} data rows", csv_path.display(), written, i);
    }
    Ok(())
}
