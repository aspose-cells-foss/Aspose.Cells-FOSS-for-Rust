use super::*;

#[derive(Debug, Clone, PartialEq)]
pub struct ValidationModel {
    pub(crate) is_x14: bool,
    pub(crate) is_checkbox: bool,
    pub(crate) ime_mode: Option<String>,
    pub(crate) alternate_list_xml: Option<String>,
    pub areas: Vec<CellArea>,
    pub validation_type: ValidationType,
    pub alert_style: ValidationAlertType,
    pub operator: OperatorType,
    pub formula1: Option<String>,
    pub formula2: Option<String>,
    pub ignore_blank: bool,
    pub in_cell_drop_down: bool,
    pub input_title: Option<String>,
    pub input_message: Option<String>,
    pub error_title: Option<String>,
    pub error_message: Option<String>,
    pub show_input: bool,
    pub show_error: bool,
}

impl Default for ValidationModel {
    fn default() -> Self {
        Self {
            is_x14: false,
            is_checkbox: false,
            ime_mode: None,
            alternate_list_xml: None,
            areas: Vec::new(),
            validation_type: ValidationType::AnyValue,
            alert_style: ValidationAlertType::Stop,
            operator: OperatorType::None,
            formula1: None,
            formula2: None,
            ignore_blank: false,
            in_cell_drop_down: true,
            input_title: None,
            input_message: None,
            error_title: None,
            error_message: None,
            show_input: false,
            show_error: false,
        }
    }
}
