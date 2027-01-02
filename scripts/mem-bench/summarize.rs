//! Summarize mem_monitor full_raw.tsv into median comparison tables.
//! std-only; run with: rustc --edition 2024 -O summarize.rs && summarize full_raw.tsv full_summary.md

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Write;

#[derive(Clone, Default)]
struct Row {
    checkpoint_ms: f64,
    at_ms: f64,
    main_priv: f64,
    main_ws: f64,
    main_peak_ws: f64,
    tree_priv: f64,
    tree_ws: f64,
    tree_peak_ws: f64,
    main_cpu: f64,
    window_ms: f64,
    children: String,
}

const EDITORS: [&str; 5] = ["silens", "idetea", "lite", "winc", "ochrepad"];

fn f(s: &str) -> f64 {
    s.trim().parse::<f64>().unwrap_or(f64::NAN)
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    if n == 0 {
        return f64::NAN;
    }
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let input = args.get(1).map(String::as_str).unwrap_or("full_raw.tsv");
    let output = args.get(2).map(String::as_str).unwrap_or("full_summary.md");
    let text = fs::read_to_string(input).expect("read raw tsv");

    // key: (editor, scenario, lsp, rep) -> (checkpoint_ms, Row)
    let mut last: BTreeMap<(String, String, String, i32), (f64, Row)> = BTreeMap::new();
    for line in text.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 20 {
            continue;
        }
        let key = (c[0].to_string(), c[1].to_string(), c[2].to_string(), c[3].parse().unwrap_or(0));
        let row = Row {
            checkpoint_ms: f(c[4]),
            at_ms: f(c[6]),
            main_priv: f(c[10]),
            main_ws: f(c[9]),
            main_peak_ws: f(c[11]),
            tree_priv: f(c[14]),
            tree_ws: f(c[13]),
            tree_peak_ws: f(c[15]),
            main_cpu: f(c[12]),
            window_ms: f(c[7]),
            children: c[19].trim().to_string(),
        };
        let replace = match last.get(&key) {
            Some((_, old)) => row.at_ms >= old.at_ms,
            None => true,
        };
        if replace {
            last.insert(key, (row.checkpoint_ms, row));
        }
    }

    // (editor, scenario, lsp) -> rep -> Row (final checkpoint)
    let mut groups: BTreeMap<(String, String, String), BTreeMap<i32, Row>> = BTreeMap::new();
    for ((editor, scenario, lsp, rep), (_, row)) in last {
        groups.entry((editor, scenario, lsp)).or_default().insert(rep, row);
    }

    // ordered scenario list (first seen in raw order for lsp off using silens rows)
    let mut scenarios: Vec<String> = Vec::new();
    for line in text.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() >= 20 && !scenarios.iter().any(|s| s == c[1]) {
            scenarios.push(c[1].to_string());
        }
    }

    let mut out = String::new();
    let metric = |rows: &BTreeMap<i32, Row>, lsp: &str, name: &str| -> f64 {
        let vals: Vec<f64> = rows
            .values()
            .map(|r| match name {
                "main_priv" => r.main_priv,
                "tree_priv" => r.tree_priv,
                "main_ws" => r.main_ws,
                "tree_ws" => r.tree_ws,
                "main_peak" => r.main_peak_ws,
                "tree_peak" => r.tree_peak_ws,
                "window" => r.window_ms,
                "main_cpu" => r.main_cpu,
                "checkpoint" => r.checkpoint_ms,
                _ => r.main_priv,
            })
            .collect();
        let _ = lsp;
        median(vals)
    };
    let val = |rows: &BTreeMap<i32, Row>, name: &str| -> Vec<f64> {
        rows.values()
            .map(|r| match name {
                "main_priv" => r.main_priv,
                "tree_priv" => r.tree_priv,
                "main_ws" => r.main_ws,
                "tree_ws" => r.tree_ws,
                "main_peak" => r.main_peak_ws,
                "tree_peak" => r.tree_peak_ws,
                "window" => r.window_ms,
                "main_cpu" => r.main_cpu,
                _ => r.main_priv,
            })
            .collect()
    };
    let fmt = |m: f64, vals: Vec<f64>| -> String {
        if vals.is_empty() {
            return "—".to_owned();
        }
        let lo = vals.iter().cloned().fold(f64::INFINITY, f64::min);
        let hi = vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        format!("{m:.1} [{lo:.1}–{hi:.1}]")
    };

    out.push_str("# memory benchmark summary (medians across reps, final checkpoint)\n\n");
    out.push_str("Values are MiB (Private Bytes / Working Set), median [min–max] across repetition runs; final checkpoint per scenario (1000/3000/8000 ms for file scenarios, 35000 ms for lsp_rust). LSP on = whole process tree (main + children).\n\n");

    for lsp in ["off", "on"] {
        for (name, title) in [
            ("main_priv", "main process Private Bytes"),
            ("tree_priv", "process tree Private Bytes"),
            ("main_ws", "main process Working Set"),
            ("tree_ws", "process tree Working Set"),
            ("window", "time to visible window (ms)"),
        ] {
            out.push_str(&format!("## LSP {lsp} · {title}\n\n| scenario |"));
            for e in EDITORS {
                out.push_str(&format!(" {e} |"));
            }
            out.push_str("\n|---|");
            for _ in EDITORS {
                out.push_str("---|");
            }
            out.push('\n');
            for sc in &scenarios {
                let mut has = false;
                for e in EDITORS {
                    if groups.contains_key(&(e.to_string(), sc.clone(), lsp.to_string())) {
                        has = true;
                    }
                }
                if !has {
                    continue;
                }
                out.push_str(&format!("| {sc} |"));
                for e in EDITORS {
                    let key = (e.to_string(), sc.clone(), lsp.to_string());
                    if let Some(rows) = groups.get(&key) {
                        let m = metric(rows, lsp, name);
                        out.push_str(&format!(" {} |", fmt(m, val(rows, name))));
                    } else {
                        out.push_str(" — |");
                    }
                }
                out.push('\n');
            }
            out.push('\n');
        }
    }

    // winners per scenario (LSP off main private, LSP on tree private)
    out.push_str("## best editor per scenario (lowest median)\n\n| scenario | LSP off main Private | silens / best | LSP on tree Private | silens / best |\n|---|---|---|---|---|\n");
    for sc in &scenarios {
        let mut cells = Vec::new();
        for (lsp, metric_name) in [("off", "main_priv"), ("on", "tree_priv")] {
            let mut best: Option<(String, f64)> = None;
            for e in EDITORS {
                let key = (e.to_string(), sc.clone(), lsp.to_string());
                if let Some(rows) = groups.get(&key) {
                    let m = metric(rows, lsp, metric_name);
                    if best.as_ref().is_none_or(|(_, b)| m < *b) {
                        best = Some((e.to_string(), m));
                    }
                }
            }
            if let Some((be, bv)) = best {
                let silens = groups
                    .get(&(String::from("silens"), sc.clone(), lsp.to_string()))
                    .map(|rows| metric(rows, lsp, metric_name));
                let ratio = silens.map(|s| s / bv);
                cells.push(format!(
                    "{} {:.1} | {}",
                    be,
                    bv,
                    ratio.map_or_else(|| "—".to_owned(), |r| format!("{r:.2}× ({:.1} MiB)", silens.unwrap_or(f64::NAN)))
                ));
            } else {
                cells.push("— | —".to_owned());
            }
        }
        out.push_str(&format!("| {sc} | {} | {} |\n", cells[0], cells[1]));
    }

    // LSP on detail at final checkpoint: children breakdown for silens and others
    out.push_str("\n## LSP on · final checkpoint children (rep 1..N, private MiB via tree minus main)\n\n");
    for e in EDITORS {
        for sc in &scenarios {
            let key = (e.to_string(), sc.clone(), "on".to_string());
            if let Some(rows) = groups.get(&key) {
                for (rep, r) in rows {
                    let extra = r.tree_priv - r.main_priv;
                    out.push_str(&format!(
                        "- {e} {sc} r{rep}: main {:.1}, tree {:.1}, children+ {extra:.1}; children: {}\n",
                        r.main_priv, r.tree_priv, r.children
                    ));
                }
            }
        }
    }

    let mut file = fs::File::create(output).expect("create summary");
    file.write_all(out.as_bytes()).expect("write summary");
    println!("{out}");
    println!("(written to {output})");
}