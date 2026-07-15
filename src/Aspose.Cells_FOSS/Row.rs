use super::*;

/// Represents row.
pub struct Row<'a> {
    worksheet: &'a Worksheet,
    pub(crate) row: u32,
}

impl<'a> Row<'a> {
    pub(crate) fn from_read(worksheet: &'a Worksheet, row: u32) -> Self {
        Self { worksheet, row }
    }

    /// Gets the associated value.
    pub fn index(&self) -> u32 {
        self.row
    }

    /// Gets the associated value.
    pub fn get_index(&self) -> u32 {
        self.index()
    }

    /// Gets stored row properties for this row, if present.
    pub fn properties(&self) -> Option<RowProperties> {
        self.worksheet.row_properties(self.row)
    }

    /// Gets the height.
    pub fn height(&self) -> Option<f64> {
        self.properties().and_then(|props| props.height)
    }

    /// Gets the height.
    pub fn get_height(&self) -> Option<f64> {
        self.height()
    }

    /// Gets a value indicating whether hidden.
    pub fn is_hidden(&self) -> bool {
        self.properties().map(|props| props.hidden).unwrap_or(false)
    }

    /// Gets a value indicating whether hidden.
    pub fn get_is_hidden(&self) -> bool {
        self.is_hidden()
    }
}

/// Represents row.
pub struct RowMut<'a> {
    worksheet: &'a mut Worksheet,
    pub(crate) row: u32,
}

impl<'a> RowMut<'a> {
    pub(crate) fn from_write(worksheet: &'a mut Worksheet, row: u32) -> Self {
        Self { worksheet, row }
    }

    fn as_read(&self) -> Row<'_> {
        Row::from_read(self.worksheet, self.row)
    }

    /// Gets the associated value.
    pub fn index(&self) -> u32 {
        self.row
    }

    /// Gets the associated value.
    pub fn get_index(&self) -> u32 {
        self.row
    }

    /// Gets stored row properties for this row, if present.
    pub fn properties(&self) -> Option<RowProperties> {
        self.as_read().properties()
    }

    /// Gets the height.
    pub fn height(&self) -> Option<f64> {
        self.as_read().height()
    }

    /// Gets the height.
    pub fn get_height(&self) -> Option<f64> {
        self.height()
    }

    /// Gets a value indicating whether hidden.
    pub fn is_hidden(&self) -> bool {
        self.as_read().is_hidden()
    }

    /// Gets a value indicating whether hidden.
    pub fn get_is_hidden(&self) -> bool {
        self.is_hidden()
    }

    /// Sets the height.
    pub fn set_height(&mut self, height: f64) -> Result<(), CellsError> {
        self.worksheet.set_row_height(self.row, height)
    }

    /// Clears height.
    pub fn clear_height(&mut self) -> Result<(), CellsError> {
        self.worksheet.clear_row_height(self.row);
        Ok(())
    }

    /// Sets a value indicating whether hidden.
    pub fn set_is_hidden(&mut self, value: bool) -> Result<(), CellsError> {
        self.worksheet.set_row_hidden(self.row, value);
        Ok(())
    }

    /// Hides this item.
    pub fn hide(&mut self) -> Result<(), CellsError> {
        self.set_is_hidden(true)
    }

    /// Shows this item.
    pub fn show(&mut self) -> Result<(), CellsError> {
        self.set_is_hidden(false)
    }
}
