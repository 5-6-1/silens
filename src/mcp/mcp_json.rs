//! The shapes the control channel's tab-separated answers take on the wire.
//!
//! A host wants fields, not a table it has to split, so every resource that is JSON gets its
//! conversion here. One file, because these are the only places a column position is decided.

use serde_json::{Value, json};

/// The `tabs` answer as objects, in the order the window reports them.
pub(crate) fn tabs_of(answer: &str) -> Value {
    // An object with one named list, not a bare array: `matches` already answers with an object,
    // and a host that iterates `tabs` should not have to know which resources are arrays today.
    json!({"tabs": answer.lines().filter_map(row_of).collect::<Vec<Value>>()})
}

/// The active tab alone, or `null` when nothing is open.
pub(crate) fn active_tab(answer: &str) -> Value {
    answer.lines().filter(|line| line.starts_with('*')).find_map(row_of).unwrap_or(Value::Null)
}

/// One `tabs` row: `*0<TAB>dirty<TAB>默认<TAB>path`.
fn row_of(line: &str) -> Option<Value> {
    let mut fields = line.split('\t');
    let head = fields.next()?;
    let active = head.starts_with('*');
    let index = head.trim_start_matches('*').parse::<usize>().ok()?;
    let dirty = fields.next()? == "dirty";
    let config = fields.next()?.to_owned();
    let path = fields.next().unwrap_or_default().to_owned();
    Some(json!({"index": index, "active": active, "dirty": dirty, "config": config, "path": path}))
}

/// The `matches` answer as objects: `matches<TAB>3<TAB>搜索中` then `row<TAB>column` rows.
pub(crate) fn matches_of(answer: &str) -> Value {
    let mut lines = answer.lines();
    let head: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let count = head.get(1).and_then(|count| count.parse::<usize>().ok()).unwrap_or(0);
    let scanning = head.get(2).is_some_and(|flag| *flag == "搜索中");
    let hits: Vec<Value> = lines.filter_map(place_of).collect();
    json!({"count": count, "scanning": scanning, "matches": hits})
}

/// One hit: a 1-based row and a character column.
fn place_of(line: &str) -> Option<Value> {
    let mut fields = line.split('\t');
    let row = fields.next()?.parse::<usize>().ok()?;
    let column = fields.next()?.parse::<usize>().ok()?;
    Some(json!({"row": row, "column": column}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tab_row_becomes_fields_instead_of_a_table() {
        let answer = "*1\tdirty\tMarkdown\tC:\\notes\\a b.md\n0\tclean\t默认\t\n";
        let tabs = tabs_of(answer);
        assert!(tabs["tabs"].is_array(), "the list is named: {tabs}");
        assert_eq!(tabs["tabs"][0]["path"], "C:\\notes\\a b.md", "a path with a space stays whole");
        assert_eq!(tabs["tabs"][0]["config"], "Markdown");
        assert_eq!(tabs["tabs"][0]["active"], true);
        assert_eq!(tabs["tabs"][1]["active"], false);
        assert_eq!(tabs["tabs"][1]["dirty"], false);
        assert_eq!(active_tab(answer)["index"], 1);
        assert_eq!(active_tab("0\tclean\t默认\t\n"), Value::Null, "nothing open");
    }

    #[test]
    fn a_match_answer_becomes_a_count_and_places() {
        let answer = "matches\t2\t搜索中\n12\t4\n40\t0\n";
        let parsed = matches_of(answer);
        assert_eq!(parsed["count"], 2);
        assert_eq!(parsed["scanning"], true, "the scan is still walking");
        assert_eq!(parsed["matches"][0]["row"], 12);
        assert_eq!(parsed["matches"][0]["column"], 4);
        assert_eq!(parsed["matches"][1]["column"], 0);
        let quiet = matches_of("matches\t0\n");
        assert_eq!(quiet["matches"].as_array().map(Vec::len), Some(0));
        assert_eq!(quiet["scanning"], false);
    }
}
