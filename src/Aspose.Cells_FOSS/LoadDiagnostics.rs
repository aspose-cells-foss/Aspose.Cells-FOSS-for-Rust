use super::LoadIssue;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Represents load diagnostics.
pub struct LoadDiagnostics {
    issues: Vec<LoadIssue>,
}

impl LoadDiagnostics {
    /// Adds an item.
    pub fn add(&mut self, issue: LoadIssue) {
        self.issues.push(issue);
    }

    /// Gets the issues collected while loading the workbook.
    pub fn issues(&self) -> &[LoadIssue] {
        &self.issues
    }

    /// Returns whether repairs.
    pub fn has_repairs(&self) -> bool {
        self.issues.iter().any(|issue| issue.repair_applied)
    }

    /// Returns whether data loss risk.
    pub fn has_data_loss_risk(&self) -> bool {
        self.issues.iter().any(|issue| issue.data_loss_risk)
    }
}
