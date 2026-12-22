use super::*;

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct AutoFilterData {
    pub(crate) range: String,
    pub(crate) filter_columns: Vec<FilterColumnData>,
    pub(crate) sort_state: AutoFilterSortStateData,
}

impl AutoFilterData {
    pub(crate) fn clear(&mut self) {
        self.range.clear();
        self.filter_columns.clear();
        self.sort_state = AutoFilterSortStateData::default();
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct FilterColumnData {
    pub(crate) column_index: u32,
    pub(crate) hidden_button: bool,
    pub(crate) suppress_button: bool,
    pub(crate) include_blanks: bool,
    pub(crate) filters: Vec<String>,
    pub(crate) calendar_type: Option<String>,
    pub(crate) date_group_items_xml: String,
    pub(crate) icon_filter: Option<(String, Option<u32>)>,
    pub(crate) custom_filters_match_all: bool,
    pub(crate) custom_filters: Vec<AutoFilterCustomFilterData>,
    pub(crate) color_filter: AutoFilterColorFilterData,
    pub(crate) dynamic_filter: AutoFilterDynamicFilterData,
    pub(crate) top10: AutoFilterTop10Data,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct AutoFilterCustomFilterData {
    pub(crate) operator: FilterOperatorType,
    pub(crate) value: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct AutoFilterColorFilterData {
    pub(crate) enabled: bool,
    pub(crate) differential_style_id: Option<u32>,
    pub(crate) cell_color: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct AutoFilterDynamicFilterData {
    pub(crate) enabled: bool,
    pub(crate) filter_type: String,
    pub(crate) value: Option<f64>,
    pub(crate) max_value: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct AutoFilterTop10Data {
    pub(crate) enabled: bool,
    pub(crate) top: bool,
    pub(crate) percent: bool,
    pub(crate) value: Option<f64>,
    pub(crate) filter_value: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct AutoFilterSortStateData {
    pub(crate) reference: String,
    pub(crate) case_sensitive: bool,
    pub(crate) sort_method: String,
    pub(crate) sort_conditions: Vec<AutoFilterSortConditionData>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct AutoFilterSortConditionData {
    pub(crate) reference: String,
    pub(crate) descending: bool,
    pub(crate) sort_by: String,
    pub(crate) custom_list: String,
    pub(crate) differential_style_id: Option<u32>,
    pub(crate) icon_set: String,
    pub(crate) icon_id: Option<u32>,
}
