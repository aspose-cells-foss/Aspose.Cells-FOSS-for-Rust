use super::*;

pub(crate) fn normalize_show_objects(value: impl Into<String>) -> Result<String, CellsError> {
    normalize_choice(value, "showObjects", &["all", "placeholders", "none"])
}

pub(crate) fn normalize_update_links(value: impl Into<String>) -> Result<String, CellsError> {
    normalize_choice(value, "updateLinks", &["userSet", "never", "always"])
}

pub(crate) fn normalize_visibility(value: impl Into<String>) -> Result<String, CellsError> {
    normalize_choice(value, "visibility", &["visible", "hidden", "veryHidden"])
}

pub(crate) fn normalize_calculation_mode(value: impl Into<String>) -> Result<String, CellsError> {
    normalize_choice(value, "calcMode", &["auto", "manual", "autoNoTable"])
}

pub(crate) fn normalize_reference_mode(value: impl Into<String>) -> Result<String, CellsError> {
    normalize_choice(value, "refMode", &["A1", "R1C1"])
}

fn normalize_choice(
    value: impl Into<String>,
    property_name: &str,
    allowed: &[&str],
) -> Result<String, CellsError> {
    let value = value.into();
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }

    for candidate in allowed {
        if candidate.eq_ignore_ascii_case(trimmed) {
            return Ok((*candidate).to_string());
        }
    }

    Err(CellsError::InvalidInput(format!(
        "Unsupported {property_name} value '{value}'."
    )))
}
