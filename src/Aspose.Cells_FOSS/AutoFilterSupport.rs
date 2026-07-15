use super::*;

pub(crate) fn normalize_optional_range(
    value: impl Into<String>,
    parameter_name: &str,
) -> Result<String, CellsError> {
    let value = value.into();
    if value.trim().is_empty() {
        return Ok(String::new());
    }
    normalize_required_range(value, parameter_name)
}

pub(crate) fn normalize_required_range(
    value: impl Into<String>,
    parameter_name: &str,
) -> Result<String, CellsError> {
    let value = value.into();
    if value.trim().is_empty() {
        return Err(CellsError::InvalidInput(format!(
            "{parameter_name} must be a valid cell or range reference."
        )));
    }
    let range = parse_a1_range(value.trim()).map_err(|_| {
        CellsError::InvalidInput(format!(
            "{parameter_name} must be a valid cell or range reference."
        ))
    })?;
    Ok(to_a1_address(range.start.row, range.start.column)
        + ":"
        + &to_a1_address(range.end.row, range.end.column))
}

pub(crate) fn normalize_text(value: impl Into<String>, _parameter_name: &str) -> String {
    value.into()
}

pub(crate) fn normalize_optional_text(value: impl Into<String>) -> String {
    let value = value.into();
    if value.trim().is_empty() {
        String::new()
    } else {
        value.trim().to_string()
    }
}

pub(crate) fn parse_operator_or_default(value: &str) -> FilterOperatorType {
    try_parse_operator(value).unwrap_or(FilterOperatorType::Equal)
}

pub(crate) fn try_parse_operator(value: &str) -> Option<FilterOperatorType> {
    match value.trim() {
        "" | "equal" => Some(FilterOperatorType::Equal),
        "lessThan" => Some(FilterOperatorType::LessThan),
        "lessThanOrEqual" => Some(FilterOperatorType::LessOrEqual),
        "notEqual" => Some(FilterOperatorType::NotEqual),
        "greaterThanOrEqual" => Some(FilterOperatorType::GreaterOrEqual),
        "greaterThan" => Some(FilterOperatorType::GreaterThan),
        _ => None,
    }
}

pub(crate) fn to_operator_name(operator_type: FilterOperatorType) -> Option<&'static str> {
    match operator_type {
        FilterOperatorType::Equal => None,
        FilterOperatorType::LessThan => Some("lessThan"),
        FilterOperatorType::LessOrEqual => Some("lessThanOrEqual"),
        FilterOperatorType::NotEqual => Some("notEqual"),
        FilterOperatorType::GreaterOrEqual => Some("greaterThanOrEqual"),
        FilterOperatorType::GreaterThan => Some("greaterThan"),
    }
}
