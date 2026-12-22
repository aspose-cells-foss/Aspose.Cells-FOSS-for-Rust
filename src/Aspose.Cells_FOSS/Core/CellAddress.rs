use super::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CellAddress {
    pub row_index: u32,
    pub column_index: u32,
}

impl CellAddress {
    pub(crate) fn new(row_index: u32, column_index: u32) -> Self {
        Self {
            row_index,
            column_index,
        }
    }

    pub(crate) fn parse(cell_reference: &str) -> Result<Self, CellsError> {
        let trimmed = cell_reference.trim();
        // Absolute and mixed references address the same cell. Accept one
        // anchor immediately before each component, never inside a component.
        let trimmed = trimmed.strip_prefix('$').unwrap_or(trimmed);
        if trimmed.is_empty() {
            return Err(CellsError::InvalidCellReference(cell_reference.to_string()));
        }

        let mut split_at = 0usize;
        for (idx, ch) in trimmed.char_indices() {
            if ch.is_ascii_alphabetic() {
                split_at = idx + ch.len_utf8();
            } else {
                break;
            }
        }

        if split_at == 0 || split_at >= trimmed.len() {
            return Err(CellsError::InvalidCellReference(cell_reference.to_string()));
        }

        let (col_part, row_part) = trimmed.split_at(split_at);
        let row_part = row_part.strip_prefix('$').unwrap_or(row_part);
        if !row_part.chars().all(|c| c.is_ascii_digit()) {
            return Err(CellsError::InvalidCellReference(cell_reference.to_string()));
        }

        let mut column_index = 0u32;
        for ch in col_part.chars() {
            let upper = ch.to_ascii_uppercase();
            if !upper.is_ascii_uppercase() {
                return Err(CellsError::InvalidCellReference(cell_reference.to_string()));
            }
            column_index = column_index
                .checked_mul(26)
                .and_then(|value| value.checked_add((upper as u32) - ('A' as u32) + 1))
                .ok_or_else(|| CellsError::InvalidCellReference(cell_reference.to_string()))?;
        }

        let row_1_based = row_part
            .parse::<u32>()
            .map_err(|_| CellsError::InvalidCellReference(cell_reference.to_string()))?;
        if row_1_based == 0 {
            return Err(CellsError::InvalidCellReference(cell_reference.to_string()));
        }

        Ok(Self::new(row_1_based - 1, column_index - 1))
    }

    pub(crate) fn column_index_to_name(column_index: u32) -> String {
        let mut index = column_index + 1;
        let mut characters = Vec::new();
        while index > 0 {
            index -= 1;
            characters.push((b'A' + (index % 26) as u8) as char);
            index /= 26;
        }
        characters.iter().rev().collect()
    }
}

impl std::fmt::Display for CellAddress {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}{}",
            Self::column_index_to_name(self.column_index),
            self.row_index + 1
        )
    }
}

pub(crate) fn parse_a1_address(address: &str) -> Result<(u32, u32), CellsError> {
    let parsed = CellAddress::parse(address)?;
    Ok((parsed.row_index, parsed.column_index))
}

/// Parses an A1-style cell reference into zero-based row and column coordinates.
pub fn parse_cell_ref_a1(address: &str) -> Result<CellRef, CellsError> {
    let parsed = CellAddress::parse(address)?;
    Ok(CellRef {
        row: parsed.row_index,
        column: parsed.column_index,
    })
}

pub(crate) fn to_a1_address(row: u32, column: u32) -> String {
    CellAddress::new(row, column).to_string()
}
