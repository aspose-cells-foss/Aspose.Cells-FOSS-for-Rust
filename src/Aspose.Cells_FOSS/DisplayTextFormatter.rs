use super::{display_string_for_cell, CellStyle, CellValue};

#[derive(Default, Clone, PartialEq)]
pub struct DisplayTextFormatter {}

impl DisplayTextFormatter {
    pub fn format_string_value<T: std::fmt::Display>(value: T) -> String {
        let text = value.to_string();
        if text.eq_ignore_ascii_case("true") {
            return "TRUE".to_string();
        }
        if text.eq_ignore_ascii_case("false") {
            return "FALSE".to_string();
        }
        text
    }

    pub fn format_display_value_with_cached_formula_and_culture(
        value: Option<&CellValue>,
        formula_cached_value: Option<&CellValue>,
        style: Option<&CellStyle>,
        culture: &str,
    ) -> String {
        display_string_for_cell(value, formula_cached_value, style, culture)
    }
}
