use super::*;

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct HyperlinkData {
    pub(crate) first_row: u32,
    pub(crate) first_column: u32,
    pub(crate) total_rows: u32,
    pub(crate) total_columns: u32,
    pub(crate) address: Option<String>,
    pub(crate) sub_address: Option<String>,
    pub(crate) text_to_display: Option<String>,
    pub(crate) screen_tip: Option<String>,
}

pub(crate) fn hyperlink_area(data: &HyperlinkData) -> String {
    let first = to_a1_address(data.first_row, data.first_column);
    if data.total_rows == 1 && data.total_columns == 1 {
        return first;
    }
    let last = to_a1_address(
        data.first_row + data.total_rows - 1,
        data.first_column + data.total_columns - 1,
    );
    format!("{first}:{last}")
}

pub(crate) fn hyperlink_address(data: &HyperlinkData) -> &str {
    if let Some(address) = data.address.as_deref() {
        address
    } else {
        data.sub_address.as_deref().unwrap_or("")
    }
}

pub(crate) fn assign_hyperlink_address(data: &mut HyperlinkData, value: impl Into<String>) {
    let value = value.into();
    if value.trim().is_empty() {
        data.address = None;
        data.sub_address = None;
        return;
    }

    let normalized = value.trim().to_string();
    if let Some(stripped) = normalized.strip_prefix('#') {
        data.address = None;
        data.sub_address = Some(stripped.to_string());
        return;
    }
    if normalized.contains('!') {
        data.address = None;
        data.sub_address = Some(normalized);
        return;
    }

    data.address = Some(normalized);
    data.sub_address = None;
}

pub(crate) fn normalize_hyperlink_text(value: impl Into<String>) -> Option<String> {
    let value = value.into();
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

pub(crate) fn hyperlinks_overlap(left: &HyperlinkData, right: &HyperlinkData) -> bool {
    let left_last_row = left.first_row + left.total_rows - 1;
    let left_last_column = left.first_column + left.total_columns - 1;
    let right_last_row = right.first_row + right.total_rows - 1;
    let right_last_column = right.first_column + right.total_columns - 1;

    left.first_row <= right_last_row
        && right.first_row <= left_last_row
        && left.first_column <= right_last_column
        && right.first_column <= left_last_column
}
