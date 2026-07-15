use super::*;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ConditionalFormattingModel {
    pub(crate) areas: Vec<CellArea>,
    pub(crate) conditions: Vec<FormatConditionModel>,
}
