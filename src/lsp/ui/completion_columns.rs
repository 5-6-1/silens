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

pub(super) fn completion_second_width(item: &PopupItem) -> usize {
    popup_second_column(item).chars().count()
}

fn split_return(detail: &str) -> Option<(&str, &str)> {
    let (signature, returned) = detail.rsplit_once(" -> ")?;
    let signature = signature.trim();
    let returned = returned.trim();
    (!signature.is_empty() && !returned.is_empty()).then_some((signature, returned))
}

pub(super) fn completion_row_text(
    item: &PopupItem, name_width: usize, detail_width: usize,
) -> String {
    let name = fit(&item.label, name_width);
    let second = fit(&popup_second_column(item), detail_width);
    if second.is_empty() {
        return if item.label_description.is_empty() {
            name
        } else {
            format!("{name:<name_width$}   {}", fit(&item.label_description, 24))
        };
    }
    if item.label_description.is_empty() {
        if item.label_detail.is_empty()
            && let Some((signature, returned)) = split_return(&item.detail)
        {
            let signature = fit(signature, detail_width);
            return format!(
                "{name:<name_width$}   {signature:<detail_width$}   {}",
                fit(returned, 16)
            );
        }
        format!("{name:<name_width$}   {second}")
    } else {
        format!(
            "{:<name_width$}   {second:<detail_width$}   {}",
            name,
            fit(&item.label_description, 24)
        )
    }
}

fn fit(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(width.saturating_sub(1)).collect();
    out.push('…');
    out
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
    fn plain_detail_separates_the_return_type() {
        let item = PopupItem {
            label: "alpha".into(),
            detail: "fn alpha() -> i32".into(),
            ..Default::default()
        };
        assert_eq!(completion_row_text(&item, 8, 10), "alpha      fn alpha()   i32");
    }

    #[test]
    fn long_columns_end_with_an_ellipsis_instead_of_overflowing() {
        let item = PopupItem {
            label: "very_long_completion_name".into(),
            label_detail: "(first: String, second: usize)".into(),
            label_description: "some::deeply::nested::module::Type".into(),
            ..Default::default()
        };
        assert_eq!(
            completion_row_text(&item, 8, 12),
            "very_lo…   (first: Str…   some::deeply::nested::m…"
        );
    }
}
