use super::*;
use std::marker::PhantomData;

/// Represents an Excel table (structured reference / ListObject).
///
/// Tables provide structured data with built-in filtering, sorting, and
/// styling. They can include header rows, totals rows, and table banding.
pub struct ListObject<'a> {
    pub(crate) worksheet: WorksheetPtr,
    pub(crate) index: usize,
    pub(crate) _marker: PhantomData<&'a mut Worksheet>,
}

impl<'a> ListObject<'a> {
    fn worksheet(&self) -> &Worksheet {
        self.worksheet.as_ref()
    }

    fn validate_display_name(display_name: &str) -> Result<(), CellsError> {
        if display_name.is_empty() {
            return Err(CellsError::InvalidInput(
                "Table DisplayName must be non-empty.".to_string(),
            ));
        }
        if display_name.chars().any(|ch| ch.is_whitespace()) {
            return Err(CellsError::InvalidInput(
                "Table DisplayName must not contain spaces.".to_string(),
            ));
        }
        let Some(first) = display_name.chars().next() else {
            return Err(CellsError::InvalidInput(
                "Table DisplayName must be non-empty.".to_string(),
            ));
        };
        if !(first.is_ascii_alphabetic() || first == '_' || first == '\\') {
            return Err(CellsError::InvalidInput(format!(
                "Table DisplayName '{}' must start with a letter or underscore.",
                display_name
            )));
        }
        Ok(())
    }

    fn validate_unique_display_name(&self, display_name: &str) -> Result<(), CellsError> {
        for (index, table) in self.worksheet().tables.iter().enumerate() {
            if index == self.index {
                continue;
            }
            if table.display_name.eq_ignore_ascii_case(display_name) {
                return Err(CellsError::InvalidInput(format!(
                    "A table with display name '{}' already exists in this worksheet.",
                    display_name
                )));
            }
        }
        Ok(())
    }

    fn ranges_overlap(first: (i32, i32, i32, i32), second: (i32, i32, i32, i32)) -> bool {
        first.0 <= second.2 && second.0 <= first.2 && first.1 <= second.3 && second.1 <= first.3
    }

    fn validate_no_overlap(
        &self,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
    ) -> Result<(), CellsError> {
        for (index, other) in self.worksheet().tables.iter().enumerate() {
            if index == self.index {
                continue;
            }
            if Self::ranges_overlap(
                (start_row, start_column, end_row, end_column),
                (
                    other.start_row as i32,
                    other.start_column as i32,
                    other.end_row as i32,
                    other.end_column as i32,
                ),
            ) {
                return Err(CellsError::InvalidInput(format!(
                    "The table range overlaps with existing table '{}'.",
                    other.display_name
                )));
            }
        }
        Ok(())
    }

    fn model(&self) -> &ListObjectData {
        &self.worksheet().tables[self.index]
    }

    fn model_mut(&mut self) -> &mut ListObjectData {
        let index = self.index;
        &mut self.worksheet.as_mut().tables[index]
    }

    /// Gets the user-visible table name.
    pub fn display_name(&self) -> &str {
        self.get_display_name()
    }

    /// Gets the user-visible table name.
    pub fn get_display_name(&self) -> &str {
        &self.model().display_name
    }

    /// Sets the user-visible table name.
    pub fn set_display_name(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        let value = value.into();
        Self::validate_display_name(&value)?;
        self.validate_unique_display_name(&value)?;
        let model = self.model_mut();
        model.display_name = value;
        Ok(())
    }

    /// Gets an optional comment for the table.
    pub fn comment(&self) -> &str {
        self.get_comment()
    }

    /// Gets an optional comment for the table.
    pub fn get_comment(&self) -> &str {
        &self.model().comment
    }

    /// Sets an optional comment for the table.
    pub fn set_comment(&mut self, value: impl Into<String>) {
        self.model_mut().comment = value.into();
    }

    /// Gets the zero-based row index of the first row.
    pub fn start_row(&self) -> u32 {
        self.get_start_row()
    }

    /// Gets the zero-based row index of the first row.
    pub fn get_start_row(&self) -> u32 {
        self.model().start_row
    }

    /// Gets the zero-based column index of the first column.
    pub fn start_column(&self) -> u32 {
        self.get_start_column()
    }

    /// Gets the zero-based column index of the first column.
    pub fn get_start_column(&self) -> u32 {
        self.model().start_column
    }

    /// Gets the zero-based row index of the last row.
    pub fn end_row(&self) -> u32 {
        self.get_end_row()
    }

    /// Gets the zero-based row index of the last row.
    pub fn get_end_row(&self) -> u32 {
        self.model().end_row
    }

    /// Gets the zero-based column index of the last column.
    pub fn end_column(&self) -> u32 {
        self.get_end_column()
    }

    /// Gets the zero-based column index of the last column.
    pub fn get_end_column(&self) -> u32 {
        self.model().end_column
    }

    /// Gets the table range in A1 notation.
    pub fn data_range(&self) -> String {
        self.get_data_range()
    }

    /// Gets the table range in A1 notation.
    pub fn get_data_range(&self) -> String {
        list_object_ref(self.model())
    }

    /// Gets whether the first row of the table range is a header row.
    pub fn show_header_row(&self) -> bool {
        self.get_show_header_row()
    }

    /// Gets whether the first row of the table range is a header row.
    pub fn get_show_header_row(&self) -> bool {
        self.model().has_headers
    }

    /// Sets whether the first row of the table range is a header row.
    pub fn set_show_header_row(&mut self, value: bool) {
        let model = self.model_mut();
        if model.has_headers != value {
            model.original_filter_ref = None;
            model.sort_state_xml.clear();
        }
        model.has_headers = value;
        model.show_auto_filter = value;
    }

    /// Gets whether the last row of the table range is a totals row.
    pub fn show_totals(&self) -> bool {
        self.get_show_totals()
    }

    /// Gets whether the last row of the table range is a totals row.
    pub fn get_show_totals(&self) -> bool {
        self.model().show_totals
    }

    /// Sets whether the last row of the table range is a totals row.
    pub fn set_show_totals(&mut self, value: bool) {
        let model = self.model_mut();
        if value == model.show_totals {
            return;
        }
        if value {
            model.end_row += 1;
        } else if model.end_row > model.start_row {
            model.end_row -= 1;
        }
        model.show_totals = value;
    }

    /// Gets whether the header row shows auto-filter drop-down buttons.
    pub fn show_auto_filter_enabled(&self) -> bool {
        self.get_show_auto_filter()
    }

    /// Gets whether the header row shows auto-filter drop-down buttons.
    pub fn get_show_auto_filter(&self) -> bool {
        self.model().show_auto_filter
    }

    /// Shows the auto-filter drop-down buttons on the table header row.
    pub fn show_auto_filter(&mut self) {
        self.model_mut().show_auto_filter = true;
    }

    /// Hides the auto-filter drop-down buttons from the table header row.
    pub fn remove_auto_filter(&mut self) {
        self.model_mut().show_auto_filter = false;
    }

    /// Gets the built-in table style type.
    pub fn table_style_type(&self) -> TableStyleType {
        self.get_table_style_type()
    }

    /// Gets the built-in table style type.
    pub fn get_table_style_type(&self) -> TableStyleType {
        self.model().table_style_type.clone()
    }

    /// Sets the built-in table style type.
    pub fn set_table_style_type(&mut self, value: TableStyleType) {
        let model = self.model_mut();
        model.table_style_type = value.clone();
        if value != TableStyleType::Custom {
            model.table_style_name = table_style_type_to_name(&value)
                .unwrap_or_default()
                .to_string();
        }
    }

    /// Gets the raw table style name stored in SpreadsheetML.
    pub fn table_style_name(&self) -> &str {
        self.get_table_style_name()
    }

    /// Gets the raw table style name stored in SpreadsheetML.
    pub fn get_table_style_name(&self) -> &str {
        &self.model().table_style_name
    }

    /// Sets the raw table style name stored in SpreadsheetML.
    pub fn set_table_style_name(&mut self, value: impl Into<String>) {
        let value = value.into();
        let model = self.model_mut();
        model.table_style_name = value.clone();
        model.table_style_type = table_style_type_from_name(&value);
    }

    /// Gets whether the first column receives highlight formatting.
    pub fn show_table_style_first_column(&self) -> bool {
        self.get_show_table_style_first_column()
    }

    /// Gets whether the first column receives highlight formatting.
    pub fn get_show_table_style_first_column(&self) -> bool {
        self.model().show_first_column
    }

    /// Sets whether the first column receives highlight formatting.
    pub fn set_show_table_style_first_column(&mut self, value: bool) {
        self.model_mut().show_first_column = value;
    }

    /// Gets whether the last column receives highlight formatting.
    pub fn show_table_style_last_column(&self) -> bool {
        self.get_show_table_style_last_column()
    }

    /// Gets whether the last column receives highlight formatting.
    pub fn get_show_table_style_last_column(&self) -> bool {
        self.model().show_last_column
    }

    /// Sets whether the last column receives highlight formatting.
    pub fn set_show_table_style_last_column(&mut self, value: bool) {
        self.model_mut().show_last_column = value;
    }

    /// Gets whether alternating row stripes are shown.
    pub fn show_table_style_row_stripes(&self) -> bool {
        self.get_show_table_style_row_stripes()
    }

    /// Gets whether alternating row stripes are shown.
    pub fn get_show_table_style_row_stripes(&self) -> bool {
        self.model().show_row_stripes
    }

    /// Sets whether alternating row stripes are shown.
    pub fn set_show_table_style_row_stripes(&mut self, value: bool) {
        self.model_mut().show_row_stripes = value;
    }

    /// Gets whether alternating column stripes are shown.
    pub fn show_table_style_column_stripes(&self) -> bool {
        self.get_show_table_style_column_stripes()
    }

    /// Gets whether alternating column stripes are shown.
    pub fn get_show_table_style_column_stripes(&self) -> bool {
        self.model().show_column_stripes
    }

    /// Sets whether alternating column stripes are shown.
    pub fn set_show_table_style_column_stripes(&mut self, value: bool) {
        self.model_mut().show_column_stripes = value;
    }

    /// Gets the collection of columns in this table.
    pub fn list_columns(&mut self) -> ListColumnCollection<'_> {
        ListColumnCollection {
            columns: VecOwnerPtr::from_mut(&mut self.model_mut().columns),
            _marker: PhantomData,
        }
    }

    /// Gets the collection of columns in this table.
    pub fn get_list_columns(&mut self) -> ListColumnCollection<'_> {
        self.list_columns()
    }

    /// Resizes the table to the specified range.
    pub fn resize(
        &mut self,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
        has_headers: bool,
    ) -> Result<(), CellsError> {
        if start_row < 0 || start_column < 0 {
            return Err(CellsError::InvalidInput(
                "Table start indices must be non-negative.".to_string(),
            ));
        }
        if end_row < start_row || end_column < start_column {
            return Err(CellsError::InvalidInput(
                "Table end must not precede start.".to_string(),
            ));
        }
        self.validate_no_overlap(start_row, start_column, end_row, end_column)?;
        let mut columns = default_list_columns((end_column - start_column + 1) as u32);
        for (offset, column) in columns.iter_mut().enumerate() {
            column.name = self
                .worksheet()
                .cells
                .get(&(start_row as u32, (start_column as usize + offset) as u32))
                .and_then(|value| match value {
                    CellValue::String(text) if has_headers && !text.is_empty() => {
                        Some(text.clone())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| format!("Column{}", offset + 1));
        }
        let model = self.model_mut();
        model.start_row = start_row as u32;
        model.start_column = start_column as u32;
        model.end_row = end_row as u32;
        model.end_column = end_column as u32;
        model.has_headers = has_headers;
        model.show_auto_filter = has_headers;
        // Imported filter and sort ranges refer to the previous layout.
        model.original_filter_ref = None;
        model.sort_state_xml.clear();
        model.filter_columns_xml.clear();
        model.columns = columns;
        Ok(())
    }

    /// Removes the table structure, leaving the cell data in place.
    pub fn convert_to_range(&mut self) {
        let index = self.index;
        self.worksheet.as_mut().tables.remove(index);
    }
}
