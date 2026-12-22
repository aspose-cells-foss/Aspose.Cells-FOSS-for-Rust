use super::*;
use std::marker::PhantomData;

/// Represents the collection of Excel tables on a worksheet.
pub struct ListObjectCollection<'a> {
    pub(crate) worksheet: WorksheetPtr,
    pub(crate) _marker: PhantomData<&'a mut Worksheet>,
}

impl<'a> ListObjectCollection<'a> {
    fn worksheet(&self) -> &Worksheet {
        self.worksheet.as_ref()
    }

    fn worksheet_mut(&mut self) -> &mut Worksheet {
        self.worksheet.as_mut()
    }

    fn validate_display_name(display_name: &str) -> Result<(), CellsError> {
        if display_name.is_empty() {
            return Err(CellsError::InvalidInput(
                "Table DisplayName must be non-empty.".to_string(),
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

    fn validate_unique_display_name(
        &self,
        display_name: &str,
        skip_index: Option<usize>,
    ) -> Result<(), CellsError> {
        for (index, table) in self.worksheet().tables.iter().enumerate() {
            if Some(index) == skip_index {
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
        skip_index: Option<usize>,
    ) -> Result<(), CellsError> {
        for (index, other) in self.worksheet().tables.iter().enumerate() {
            if Some(index) == skip_index {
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

    fn build_columns(
        &self,
        start_row: i32,
        start_column: i32,
        end_column: i32,
        has_headers: bool,
    ) -> Vec<ListColumnData> {
        let column_count = (end_column - start_column + 1) as u32;
        let mut columns = default_list_columns(column_count);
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
        columns
    }

    /// Gets the number of tables on the worksheet.
    pub fn count(&self) -> usize {
        self.worksheet().tables.len()
    }

    /// Gets the number of tables on the worksheet.
    pub fn get_count(&self) -> usize {
        self.count()
    }

    /// Adds a new table covering the specified zero-based range.
    pub fn add(
        &mut self,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
        has_headers: bool,
    ) -> Result<i32, CellsError> {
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
        let index = self.count();
        let display_name = format!("Table{}", index + 1);
        Self::validate_display_name(&display_name)?;
        self.validate_unique_display_name(&display_name, None)?;
        self.validate_no_overlap(start_row, start_column, end_row, end_column, None)?;
        let columns = self.build_columns(start_row, start_column, end_column, has_headers);
        self.worksheet_mut().tables.push(ListObjectData {
            original_table_id: None,
            extra_attributes: String::new(),
            query_relationship: None,
            start_row: start_row as u32,
            start_column: start_column as u32,
            end_row: end_row as u32,
            end_column: end_column as u32,
            has_headers,
            show_totals: false,
            internal_name: None,
            display_name,
            comment: String::new(),
            show_auto_filter: has_headers,
            filter_columns_xml: String::new(),
            original_filter_ref: None,
            sort_state_xml: String::new(),
            has_unnamed_style: false,
            table_extensions_xml: String::new(),
            table_style_type: TableStyleType::TableStyleMedium2,
            table_style_name: "TableStyleMedium2".to_string(),
            show_first_column: false,
            show_last_column: false,
            show_row_stripes: true,
            show_column_stripes: false,
            columns,
        });
        Ok(index as i32)
    }

    /// Adds a new table covering the specified A1-notation range.
    pub fn add_a1(
        &mut self,
        start_cell_name: impl Into<String>,
        end_cell_name: impl Into<String>,
        has_headers: bool,
    ) -> Result<i32, CellsError> {
        let start_cell_name = start_cell_name.into();
        let end_cell_name = end_cell_name.into();
        let (start_row, start_column) = parse_a1_address(start_cell_name.trim())
            .map_err(|_| CellsError::InvalidCellReference(start_cell_name.trim().to_string()))?;
        let (end_row, end_column) = parse_a1_address(end_cell_name.trim())
            .map_err(|_| CellsError::InvalidCellReference(end_cell_name.trim().to_string()))?;
        self.add(
            start_row as i32,
            start_column as i32,
            end_row as i32,
            end_column as i32,
            has_headers,
        )
    }

    /// Gets the table at the specified zero-based index.
    pub fn get(&mut self, index: usize) -> Option<ListObject<'_>> {
        if index >= self.count() {
            return None;
        }
        Some(ListObject {
            worksheet: self.worksheet,
            index,
            _marker: PhantomData,
        })
    }

    /// Gets the table at the specified zero-based index.
    pub fn item(&mut self, index: usize) -> Option<ListObject<'_>> {
        self.get(index)
    }

    /// Gets the table with the specified display name.
    pub fn get_by_name(&mut self, name: &str) -> Option<ListObject<'_>> {
        let index = self
            .worksheet()
            .tables
            .iter()
            .position(|table| table.display_name.eq_ignore_ascii_case(name))?;
        self.get(index)
    }

    /// Gets the table with the specified display name.
    pub fn item_by_name(&mut self, name: &str) -> Option<ListObject<'_>> {
        self.get_by_name(name)
    }

    /// Removes the table at the specified zero-based index.
    pub fn remove_at(&mut self, index: usize) -> Result<(), CellsError> {
        if index >= self.count() {
            return Err(CellsError::IndexOutOfRange(
                "Table index was out of range.".to_string(),
            ));
        }
        self.worksheet_mut().tables.remove(index);
        Ok(())
    }
}
