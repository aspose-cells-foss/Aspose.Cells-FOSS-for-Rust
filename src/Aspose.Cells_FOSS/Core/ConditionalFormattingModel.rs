use super::*;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ConditionalFormattingModel {
    pub(crate) pivot: bool,
    pub(crate) areas: Vec<CellArea>,
    pub(crate) conditions: Vec<FormatConditionModel>,
}
