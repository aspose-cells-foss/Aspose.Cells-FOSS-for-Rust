use super::*;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ListColumnData {
    pub name: String,
    pub totals_calculation: TotalsCalculation,
    pub totals_row_label: String,
    pub totals_row_formula: String,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ListObjectData {
    pub original_table_id: Option<usize>,
    pub start_row: u32,
    pub start_column: u32,
    pub end_row: u32,
    pub end_column: u32,
    pub has_headers: bool,
    pub show_totals: bool,
    pub display_name: String,
    pub comment: String,
    pub show_auto_filter: bool,
    pub table_style_type: TableStyleType,
    pub table_style_name: String,
    pub show_first_column: bool,
    pub show_last_column: bool,
    pub show_row_stripes: bool,
    pub show_column_stripes: bool,
    pub columns: Vec<ListColumnData>,
}

pub(crate) fn table_style_type_to_name(style: &TableStyleType) -> Option<&'static str> {
    match style {
        TableStyleType::None => None,
        TableStyleType::TableStyleMedium2 => Some("TableStyleMedium2"),
        TableStyleType::TableStyleMedium9 => Some("TableStyleMedium9"),
        TableStyleType::TableStyleLight1 => Some("TableStyleLight1"),
        TableStyleType::TableStyleDark1 => Some("TableStyleDark1"),
        _ => Some("TableStyleMedium2"),
    }
}

pub(crate) fn table_style_type_from_name(name: &str) -> TableStyleType {
    match name.trim() {
        "" => TableStyleType::None,
        "TableStyleLight1" => TableStyleType::TableStyleLight1,
        "TableStyleMedium9" => TableStyleType::TableStyleMedium9,
        "TableStyleDark1" => TableStyleType::TableStyleDark1,
        "TableStyleMedium2" => TableStyleType::TableStyleMedium2,
        _ => TableStyleType::Custom,
    }
}

pub(crate) fn list_object_ref(model: &ListObjectData) -> String {
    format!(
        "{}:{}",
        to_a1_address(model.start_row, model.start_column),
        to_a1_address(model.end_row, model.end_column)
    )
}

pub(crate) fn totals_calculation_to_string(value: TotalsCalculation) -> &'static str {
    match value {
        TotalsCalculation::None => "none",
        TotalsCalculation::Sum => "sum",
        TotalsCalculation::Count => "count",
        TotalsCalculation::Average => "average",
        TotalsCalculation::Max => "max",
        TotalsCalculation::Min => "min",
        TotalsCalculation::StdDev => "stdDev",
        TotalsCalculation::Var => "var",
        TotalsCalculation::CountNums => "countNums",
        TotalsCalculation::Custom => "custom",
    }
}

pub(crate) fn totals_calculation_from_string(value: &str) -> TotalsCalculation {
    match value.trim() {
        "sum" => TotalsCalculation::Sum,
        "count" => TotalsCalculation::Count,
        "average" => TotalsCalculation::Average,
        "max" => TotalsCalculation::Max,
        "min" => TotalsCalculation::Min,
        "stdDev" => TotalsCalculation::StdDev,
        "var" => TotalsCalculation::Var,
        "countNums" => TotalsCalculation::CountNums,
        "custom" => TotalsCalculation::Custom,
        _ => TotalsCalculation::None,
    }
}

pub(crate) fn default_list_columns(column_count: u32) -> Vec<ListColumnData> {
    (0..column_count)
        .map(|offset| ListColumnData {
            name: format!("Column{}", offset + 1),
            totals_calculation: TotalsCalculation::None,
            totals_row_label: String::new(),
            totals_row_formula: String::new(),
        })
        .collect()
}
