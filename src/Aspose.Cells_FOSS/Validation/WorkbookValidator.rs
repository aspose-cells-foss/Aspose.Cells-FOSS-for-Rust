#[derive(Default, Clone, PartialEq)]
pub struct WorkbookValidator {
}

impl WorkbookValidator {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn validate_for_save(&self, workbook_model: serde_json::Value, package_model: serde_json::Value) -> IReadOnlyList<ValidationMessage> {
        return Vec::new();
    }

}

