use super::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DefinedNameUtility;

impl DefinedNameUtility {
    pub const PRINT_AREA_DEFINED_NAME: &'static str = "_xlnm.Print_Area";
    pub const PRINT_TITLES_DEFINED_NAME: &'static str = "_xlnm.Print_Titles";
    pub const FILTER_DATABASE_DEFINED_NAME: &'static str = "_xlnm._FilterDatabase";

    pub fn is_reserved_name(name: &str) -> bool {
        name.eq_ignore_ascii_case(Self::PRINT_AREA_DEFINED_NAME)
            || name.eq_ignore_ascii_case(Self::PRINT_TITLES_DEFINED_NAME)
            || name.eq_ignore_ascii_case(Self::FILTER_DATABASE_DEFINED_NAME)
    }

    pub fn normalize_name(name: impl Into<String>) -> Result<String, CellsError> {
        let normalized = name.into().trim().to_string();
        if normalized.is_empty() {
            return Err(CellsError::InvalidInput(
                "Defined name must be non-empty.".to_string(),
            ));
        }
        if Self::is_reserved_name(&normalized) {
            return Err(CellsError::InvalidInput(
                "Built-in print defined names must be managed through PageSetup.".to_string(),
            ));
        }
        Ok(normalized)
    }

    pub fn normalize_formula(formula: impl Into<String>) -> Result<String, CellsError> {
        let mut normalized = formula.into().trim().to_string();
        if normalized.starts_with('=') {
            normalized = normalized[1..].trim().to_string();
        }
        if normalized.is_empty() {
            return Err(CellsError::InvalidInput(
                "Defined name formula must be non-empty.".to_string(),
            ));
        }
        Ok(normalized)
    }

    pub fn normalize_comment(comment: impl Into<String>) -> String {
        comment.into().trim().to_string()
    }

    pub fn same_scope(left: Option<i32>, right: Option<i32>) -> bool {
        match (left, right) {
            (None, None) => true,
            (Some(left), Some(right)) => left == right,
            _ => false,
        }
    }
}
