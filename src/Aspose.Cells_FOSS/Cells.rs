use super::*;

/// Provides access to worksheet cells, rows, columns, and merged ranges.
pub struct Cells<'a> {
    worksheet: &'a Worksheet,
}

impl<'a> Cells<'a> {
    pub(crate) fn from_read(worksheet: &'a Worksheet) -> Self {
        Self { worksheet }
    }

    /// Gets the item from the collection.
    pub fn get(&self, address: &str) -> Result<Cell<'_>, CellsError> {
        let (row, column) = parse_a1_address(address)?;
        Ok(Cell::from_read(self.worksheet, row, column))
    }

    /// Gets the associated value.
    pub fn get_or_cells_exception(&self, address: &str) -> Result<Cell<'_>, CellsException> {
        self.get(address).map_err(Into::into)
    }

    /// Gets the item from the collection.
    pub fn item(&self, address: &str) -> Result<Cell<'_>, CellsError> {
        self.get(address)
    }

    /// Gets the associated value.
    pub fn get_by_index(&self, row: u32, column: u32) -> Cell<'_> {
        Cell::from_read(self.worksheet, row, column)
    }

    /// Gets the item from the collection.
    pub fn item_by_index(&self, row: u32, column: u32) -> Cell<'_> {
        self.get_by_index(row, column)
    }

    /// Gets row-level settings for the worksheet.
    pub fn rows(&self) -> Rows<'_> {
        Rows::from_read(self.worksheet)
    }

    /// Gets row-level settings for the worksheet.
    pub fn get_rows(&self) -> Rows<'_> {
        self.rows()
    }

    /// Gets column-level settings for the worksheet.
    pub fn columns(&self) -> Columns<'_> {
        Columns::from_read(self.worksheet)
    }

    /// Gets column-level settings for the worksheet.
    pub fn get_columns(&self) -> Columns<'_> {
        self.columns()
    }

    /// Gets the default style of the worksheet cells scope.
    pub fn style(&self) -> Style {
        self.worksheet.default_style.borrow().clone()
    }

    /// Gets the default style of the worksheet cells scope.
    pub fn get_style(&self) -> Style {
        self.style()
    }

    /// Gets the current merged-cell regions in worksheet order.
    pub fn merged_cells(&self) -> Vec<CellArea> {
        merged_cell_areas(self.worksheet)
    }

    /// Gets the current merged-cell regions in worksheet order.
    pub fn get_merged_cells(&self) -> Vec<CellArea> {
        self.merged_cells()
    }

    /// Returns whether the specified A1-style cell currently exists.
    pub fn check_cell(&self, address: &str) -> Result<bool, CellsError> {
        let (row, column) = parse_a1_address(address)?;
        Ok(self.worksheet.get_cell_value(row, column).is_some())
    }

    /// Returns whether the specified A1-style cell currently exists, wrapping failures in `CellsException`.
    pub fn check_cell_or_cells_exception(&self, address: &str) -> Result<bool, CellsException> {
        self.check_cell(address).map_err(Into::into)
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.worksheet.cells.len()
    }

    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }
}

/// Provides access to worksheet cells, rows, columns, and merged ranges.
pub struct CellsMut<'a> {
    worksheet: &'a mut Worksheet,
}

impl<'a> CellsMut<'a> {
    pub(crate) fn from_write(worksheet: &'a mut Worksheet) -> Self {
        Self { worksheet }
    }

    fn as_read(&self) -> Cells<'_> {
        Cells::from_read(self.worksheet)
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, address: &str) -> Result<CellMut<'_>, CellsError> {
        let (row, column) = parse_a1_address(address)?;
        Ok(CellMut::from_write(self.worksheet, row, column))
    }

    /// Gets the associated value.
    pub fn get_or_cells_exception(&mut self, address: &str) -> Result<CellMut<'_>, CellsException> {
        self.get(address).map_err(Into::into)
    }

    /// Gets the item from the collection.
    pub fn item(&mut self, address: &str) -> Result<CellMut<'_>, CellsError> {
        self.get(address)
    }

    /// Gets the associated value.
    pub fn get_by_index(&mut self, row: u32, column: u32) -> CellMut<'_> {
        CellMut::from_write(self.worksheet, row, column)
    }

    /// Gets the item from the collection.
    pub fn item_by_index(&mut self, row: u32, column: u32) -> CellMut<'_> {
        self.get_by_index(row, column)
    }

    /// Gets row-level settings for the worksheet.
    pub fn rows(&mut self) -> RowsMut<'_> {
        RowsMut::from_write(self.worksheet)
    }

    /// Gets row-level settings for the worksheet.
    pub fn get_rows(&mut self) -> RowsMut<'_> {
        self.rows()
    }

    /// Gets column-level settings for the worksheet.
    pub fn columns(&mut self) -> ColumnsMut<'_> {
        ColumnsMut::from_write(self.worksheet)
    }

    /// Gets column-level settings for the worksheet.
    pub fn get_columns(&mut self) -> ColumnsMut<'_> {
        self.columns()
    }

    /// Gets the default style of the worksheet cells scope.
    pub fn style(&self) -> Style {
        self.worksheet.default_style.borrow().clone()
    }

    /// Gets the default style of the worksheet cells scope.
    pub fn get_style(&self) -> Style {
        self.style()
    }

    /// Sets the default style of the worksheet cells scope.
    pub fn set_style(&mut self, value: Style) -> Result<(), CellsError> {
        *self.worksheet.default_style.borrow_mut() = value;
        Ok(())
    }

    /// Gets the current merged-cell regions in worksheet order.
    pub fn merged_cells(&self) -> Vec<CellArea> {
        merged_cell_areas(self.worksheet)
    }

    /// Gets the current merged-cell regions in worksheet order.
    pub fn get_merged_cells(&self) -> Vec<CellArea> {
        self.merged_cells()
    }

    /// Merges a rectangular cell region using zero-based coordinates.
    pub fn merge(
        &mut self,
        first_row: i32,
        first_column: i32,
        total_rows: i32,
        total_columns: i32,
    ) -> Result<(), CellsError> {
        if first_row < 0 || first_column < 0 {
            return Err(CellsError::InvalidCellReference(format!(
                "R{first_row}C{first_column}"
            )));
        }
        if total_rows <= 0 || total_columns <= 0 {
            return Err(CellsError::InvalidCellReference(format!(
                "R{first_row}C{first_column}"
            )));
        }

        let start_row = first_row as u32;
        let start_column = first_column as u32;
        let end_row = (first_row + total_rows - 1) as u32;
        let end_column = (first_column + total_columns - 1) as u32;
        let candidate = CellRange {
            start: CellRef {
                row: start_row,
                column: start_column,
            },
            end: CellRef {
                row: end_row,
                column: end_column,
            },
        };

        if self
            .worksheet
            .merged_ranges
            .iter()
            .any(|existing| ranges_overlap(*existing, candidate))
        {
            return Err(CellsError::OverlappingMergedRange);
        }
        self.worksheet.merged_ranges.push(candidate);
        Ok(())
    }

    /// Merges the specified range and wraps failures in `CellsException`.
    pub fn merge_or_cells_exception(
        &mut self,
        first_row: i32,
        first_column: i32,
        total_rows: i32,
        total_columns: i32,
    ) -> Result<(), CellsException> {
        self.merge(first_row, first_column, total_rows, total_columns)
            .map_err(Into::into)
    }

    /// Returns whether the specified A1-style cell currently exists.
    pub fn check_cell(&self, address: &str) -> Result<bool, CellsError> {
        self.as_read().check_cell(address)
    }

    /// Returns whether the specified A1-style cell currently exists, wrapping failures in `CellsException`.
    pub fn check_cell_or_cells_exception(&self, address: &str) -> Result<bool, CellsException> {
        self.check_cell(address).map_err(Into::into)
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.worksheet.cells.len()
    }

    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }
}

fn merged_cell_areas(worksheet: &Worksheet) -> Vec<CellArea> {
    worksheet
        .merged_ranges()
        .iter()
        .map(|range| CellArea {
            start_row: range.start.row.min(range.end.row) as i32,
            start_column: range.start.column.min(range.end.column) as i32,
            end_row: range.start.row.max(range.end.row) as i32,
            end_column: range.start.column.max(range.end.column) as i32,
        })
        .collect()
}
