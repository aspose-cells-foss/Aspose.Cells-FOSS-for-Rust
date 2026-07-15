use super::*;

/// Represents column.
pub struct Column<'a> {
    worksheet: &'a Worksheet,
    pub(crate) column: u32,
}

impl<'a> Column<'a> {
    pub(crate) fn from_read(worksheet: &'a Worksheet, column: u32) -> Self {
        Self { worksheet, column }
    }

    /// Gets the associated value.
    pub fn index(&self) -> u32 {
        self.column
    }

    /// Gets the associated value.
    pub fn get_index(&self) -> u32 {
        self.index()
    }

    /// Gets stored column properties for this column, if present.
    pub fn properties(&self) -> Option<ColumnProperties> {
        self.worksheet.column_properties(self.column)
    }

    /// Gets the width.
    pub fn width(&self) -> Option<f64> {
        self.properties().and_then(|props| props.width)
    }

    /// Gets the width.
    pub fn get_width(&self) -> Option<f64> {
        self.width()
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

/// Represents column.
pub struct ColumnMut<'a> {
    worksheet: &'a mut Worksheet,
    pub(crate) column: u32,
}

impl<'a> ColumnMut<'a> {
    pub(crate) fn from_write(worksheet: &'a mut Worksheet, column: u32) -> Self {
        Self { worksheet, column }
    }

    fn as_read(&self) -> Column<'_> {
        Column::from_read(self.worksheet, self.column)
    }

    /// Gets the associated value.
    pub fn index(&self) -> u32 {
        self.column
    }

    /// Gets the associated value.
    pub fn get_index(&self) -> u32 {
        self.column
    }

    /// Gets stored column properties for this column, if present.
    pub fn properties(&self) -> Option<ColumnProperties> {
        self.as_read().properties()
    }

    /// Gets the width.
    pub fn width(&self) -> Option<f64> {
        self.as_read().width()
    }

    /// Gets the width.
    pub fn get_width(&self) -> Option<f64> {
        self.width()
    }

    /// Gets a value indicating whether hidden.
    pub fn is_hidden(&self) -> bool {
        self.as_read().is_hidden()
    }

    /// Gets a value indicating whether hidden.
    pub fn get_is_hidden(&self) -> bool {
        self.is_hidden()
    }

    /// Sets the width.
    pub fn set_width(&mut self, width: f64) -> Result<(), CellsError> {
        self.worksheet.set_column_width(self.column, width)
    }

    /// Clears width.
    pub fn clear_width(&mut self) -> Result<(), CellsError> {
        self.worksheet.clear_column_width(self.column);
        Ok(())
    }

    /// Sets a value indicating whether hidden.
    pub fn set_is_hidden(&mut self, value: bool) -> Result<(), CellsError> {
        self.worksheet.set_column_hidden(self.column, value);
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
