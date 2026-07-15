use super::DiagnosticSeverity;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Represents warning info.
pub struct WarningInfo {
    pub code: String,
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub data_loss_risk: bool,
    pub part_uri: Option<String>,
    pub sheet_name: Option<String>,
    pub cell_ref: Option<String>,
    pub row_index: Option<i32>,
}
