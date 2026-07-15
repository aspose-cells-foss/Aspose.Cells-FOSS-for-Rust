use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SparklineGroupData {
    pub(crate) sparkline_type: SparklineType,
    pub(crate) data_range: String,
    pub(crate) location_range: String,
}

pub(crate) fn sparkline_type_to_xml(value: &SparklineType) -> &'static str {
    match value {
        SparklineType::Line => "line",
        SparklineType::Column => "column",
        SparklineType::WinLoss => "stacked",
    }
}

pub(crate) fn sparkline_type_from_xml(value: &str) -> SparklineType {
    match value {
        "column" => SparklineType::Column,
        "stacked" => SparklineType::WinLoss,
        _ => SparklineType::Line,
    }
}

pub(crate) fn normalize_sparkline_data_range(
    value: impl Into<String>,
) -> Result<String, CellsError> {
    let value = value.into().trim().to_string();
    if value.is_empty() {
        return Err(CellsError::InvalidInput(
            "data_range must be a valid sparkline source range.".to_string(),
        ));
    }
    Ok(value)
}

pub(crate) fn normalize_sparkline_location_range(
    value: impl Into<String>,
) -> Result<String, CellsError> {
    let value = value.into();
    let trimmed = value.trim().to_string();
    if trimmed.is_empty() {
        return Err(CellsError::InvalidInput(
            "location_range must be a valid cell or range reference.".to_string(),
        ));
    }
    if parse_a1_range(&trimmed).is_ok() || parse_cell_ref_a1(&trimmed).is_ok() {
        return Ok(trimmed);
    }
    Err(CellsError::InvalidInput(
        "location_range must be a valid cell or range reference.".to_string(),
    ))
}
