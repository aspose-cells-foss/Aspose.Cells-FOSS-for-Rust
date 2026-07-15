use super::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
/// Represents cell area.
pub struct CellArea {
    pub start_row: i32,
    pub end_row: i32,
    pub start_column: i32,
    pub end_column: i32,
}

impl CellArea {
    /// Creates a cell area from zero-based row and column bounds.
    pub fn create_cell_area(
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
    ) -> Result<CellArea, CellsError> {
        if start_row < 0 {
            return Err(CellsError::InvalidInput(
                "start_row must be non-negative".to_string(),
            ));
        }
        if start_column < 0 {
            return Err(CellsError::InvalidInput(
                "start_column must be non-negative".to_string(),
            ));
        }
        if end_row < start_row {
            return Err(CellsError::InvalidInput(
                "end_row must be >= start_row".to_string(),
            ));
        }
        if end_column < start_column {
            return Err(CellsError::InvalidInput(
                "end_column must be >= start_column".to_string(),
            ));
        }

        Ok(CellArea {
            start_row,
            start_column,
            end_row,
            end_column,
        })
    }

    /// Creates a cell area from zero-based row and column bounds.
    pub fn create_cell_area_a1(
        start_cell_name: &str,
        end_cell_name: &str,
    ) -> Result<CellArea, CellsError> {
        let start = parse_cell_ref_a1(start_cell_name)?;
        let end = parse_cell_ref_a1(end_cell_name)?;
        CellArea::create_cell_area(
            start.row.min(end.row) as i32,
            start.column.min(end.column) as i32,
            start.row.max(end.row) as i32,
            start.column.max(end.column) as i32,
        )
    }

    /// Compares this area with another area using row-major ordering.
    pub fn compare_to(&self, other: &CellArea) -> i32 {
        match self.start_row.cmp(&other.start_row) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Greater => 1,
            std::cmp::Ordering::Equal => match self.start_column.cmp(&other.start_column) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Greater => 1,
                std::cmp::Ordering::Equal => match self.end_row.cmp(&other.end_row) {
                    std::cmp::Ordering::Less => -1,
                    std::cmp::Ordering::Greater => 1,
                    std::cmp::Ordering::Equal => match self.end_column.cmp(&other.end_column) {
                        std::cmp::Ordering::Less => -1,
                        std::cmp::Ordering::Greater => 1,
                        std::cmp::Ordering::Equal => 0,
                    },
                },
            },
        }
    }
}

impl std::fmt::Display for CellArea {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "R{}C{}:R{}C{}",
            self.start_row, self.start_column, self.end_row, self.end_column
        )
    }
}

/// Parses an A1-style range into a normalized cell range.
pub fn parse_a1_range(value: &str) -> Result<CellRange, CellsError> {
    let trimmed = value.trim();
    let (left, right) = trimmed
        .split_once(':')
        .ok_or_else(|| CellsError::InvalidCellReference(value.to_string()))?;

    let mut start = parse_cell_ref_a1(left)?;
    let mut end = parse_cell_ref_a1(right)?;

    if start.row > end.row {
        std::mem::swap(&mut start.row, &mut end.row);
    }
    if start.column > end.column {
        std::mem::swap(&mut start.column, &mut end.column);
    }

    Ok(CellRange { start, end })
}

pub(crate) fn ranges_overlap(left: CellRange, right: CellRange) -> bool {
    !(left.end.row < right.start.row
        || right.end.row < left.start.row
        || left.end.column < right.start.column
        || right.end.column < left.start.column)
}
