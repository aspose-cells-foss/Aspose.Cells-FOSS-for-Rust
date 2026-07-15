use super::DiagnosticSeverity;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Represents load issue.
pub struct LoadIssue {
    pub code: String,
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub repair_applied: bool,
    pub data_loss_risk: bool,
    pub part_uri: Option<String>,
    pub sheet_name: Option<String>,
    pub cell_ref: Option<String>,
    pub row_index: Option<i32>,
}

impl LoadIssue {
    /// Initializes a new instance.
    pub fn new(
        code: impl Into<String>,
        severity: DiagnosticSeverity,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            severity,
            message: message.into(),
            repair_applied: false,
            data_loss_risk: false,
            part_uri: None,
            sheet_name: None,
            cell_ref: None,
            row_index: None,
        }
    }
}
