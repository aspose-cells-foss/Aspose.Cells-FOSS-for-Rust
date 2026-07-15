use super::*;

#[derive(Debug, Clone, PartialEq)]
pub struct FormatConditionModel {
    pub(crate) condition_type: FormatConditionType,
    pub(crate) operator: OperatorType,
    pub(crate) formula1: Option<String>,
    pub(crate) formula2: Option<String>,
    pub(crate) time_period: Option<String>,
    pub(crate) duplicate: bool,
    pub(crate) top: bool,
    pub(crate) percent: bool,
    pub(crate) rank: i32,
    pub(crate) above: bool,
    pub(crate) standard_deviation: i32,
    pub(crate) color_scale_count: i32,
    pub(crate) min_color: Option<String>,
    pub(crate) mid_color: Option<String>,
    pub(crate) max_color: Option<String>,
    pub(crate) bar_color: Option<String>,
    pub(crate) negative_bar_color: Option<String>,
    pub(crate) show_border: bool,
    pub(crate) direction: Option<String>,
    pub(crate) bar_length: Option<String>,
    pub(crate) icon_set_type: Option<String>,
    pub(crate) reverse_icons: bool,
    pub(crate) show_icon_only: bool,
    pub(crate) priority: i32,
    pub(crate) stop_if_true: bool,
    pub(crate) style: Style,
}

impl Default for FormatConditionModel {
    fn default() -> Self {
        Self {
            condition_type: FormatConditionType::CellValue,
            operator: OperatorType::None,
            formula1: None,
            formula2: None,
            time_period: None,
            duplicate: true,
            top: true,
            percent: false,
            rank: 0,
            above: true,
            standard_deviation: 0,
            color_scale_count: 2,
            min_color: None,
            mid_color: None,
            max_color: None,
            bar_color: None,
            negative_bar_color: None,
            show_border: false,
            direction: None,
            bar_length: None,
            icon_set_type: None,
            reverse_icons: false,
            show_icon_only: false,
            priority: 0,
            stop_if_true: false,
            style: Style::default(),
        }
    }
}
