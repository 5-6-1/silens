//! Completion rows laid out as name, signature/detail and description columns.

use super::super::PopupItem;

pub(super) fn popup_second_column(item: &PopupItem) -> String {
    if !item.label_detail.is_empty() {
        item.label_detail.clone()
    } else if item.label_description.is_empty() {
        item.detail.clone()
    } else {
        String::new()
    }
}

pub(super) fn completion_row_text(
    item: &PopupItem, name_width: usize, detail_width: usize,
) -> String {
    let second = popup_second_column(item);
    if second.is_empty() {
        return if item.label_description.is_empty() {
            item.label.clone()
        } else {
            format!("{:<name_width$}   {}", item.label, item.label_description)
        };
    }
    if item.label_description.is_empty() {
        format!("{:<name_width$}   {second}", item.label)
    } else {
        format!(
            "{:<name_width$}   {second:<detail_width$}   {}",
            item.label, item.label_description
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_details_get_their_own_columns() {
        let item = PopupItem {
            label: "push".into(),
            label_detail: "(item: T)".into(),
            label_description: "Vec<T>".into(),
            ..Default::default()
        };
        assert_eq!(completion_row_text(&item, 8, 12), "push       (item: T)      Vec<T>");
    }

    #[test]
    fn plain_detail_keeps_the_existing_single_line() {
        let item = PopupItem {
            label: "alpha".into(),
            detail: "fn alpha() -> i32".into(),
            ..Default::default()
        };
        assert_eq!(completion_row_text(&item, 8, 12), "alpha      fn alpha() -> i32");
    }
}
