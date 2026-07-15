use super::*;

/// Encapsulates the workbook's worksheets and active-sheet state.
pub struct Worksheets<'a> {
    workbook: &'a Workbook,
}

pub type WorksheetCollection<'a> = Worksheets<'a>;

/// Encapsulates the workbook's worksheets and active-sheet state.
pub struct WorksheetsMut<'a> {
    workbook: &'a mut Workbook,
}

pub type WorksheetCollectionMut<'a> = WorksheetsMut<'a>;

fn find_index_by_name(workbook: &Workbook, name: &str) -> Option<usize> {
    workbook
        .worksheets
        .iter()
        .position(|sheet| sheet.name.eq_ignore_ascii_case(name))
}

impl<'a> Worksheets<'a> {
    pub(crate) fn from_read(workbook: &'a Workbook) -> Self {
        Self { workbook }
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.workbook.worksheet_count()
    }

    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }

    /// Gets the item from the collection.
    pub fn get(&self, index: usize) -> Result<&Worksheet, CellsError> {
        self.workbook
            .worksheets
            .get(index)
            .ok_or(CellsError::WorksheetIndexOutOfRange(index))
    }

    /// Gets the item from the collection.
    pub fn item(&self, index: usize) -> Result<&Worksheet, CellsError> {
        self.get(index)
    }

    /// Gets the associated value.
    pub fn get_by_name(&self, name: &str) -> Result<&Worksheet, CellsError> {
        self.workbook
            .worksheets
            .iter()
            .find(|sheet| sheet.name.eq_ignore_ascii_case(name))
            .ok_or_else(|| CellsError::SheetNotFound(name.to_string()))
    }

    /// Gets the item from the collection.
    pub fn item_by_name(&self, name: &str) -> Result<&Worksheet, CellsError> {
        self.get_by_name(name)
    }

    /// Gets the zero-based index of the active worksheet.
    pub fn active_sheet_index(&self) -> usize {
        self.workbook.properties.get_view().get_active_tab()
    }

    /// Gets the zero-based index of the active worksheet.
    pub fn get_active_sheet_index(&self) -> usize {
        self.active_sheet_index()
    }

    /// Gets the name of the active worksheet.
    pub fn active_sheet_name(&self) -> String {
        self.workbook
            .worksheets
            .get(self.active_sheet_index())
            .map(|sheet| sheet.name.clone())
            .unwrap_or_else(|| "Sheet1".to_string())
    }

    /// Gets the name of the active worksheet.
    pub fn get_active_sheet_name(&self) -> String {
        self.active_sheet_name()
    }

    /// Gets the number of items in the collection.
    pub fn len(&self) -> usize {
        self.workbook.worksheets.len()
    }

    /// Returns whether the collection is empty.
    pub fn is_empty(&self) -> bool {
        self.workbook.worksheets.is_empty()
    }
}

impl<'a> WorksheetsMut<'a> {
    pub(crate) fn from_write(workbook: &'a mut Workbook) -> Self {
        Self { workbook }
    }

    /// Adds a worksheet with the specified name and returns its index.
    pub fn add(&mut self, name: impl Into<String>) -> Result<usize, CellsError> {
        self.workbook.add_worksheet(name)
    }

    /// Adds an item.
    pub fn add_default(&mut self) -> Result<usize, CellsError> {
        let mut suffix = 1usize;
        loop {
            let candidate = format!("Sheet{suffix}");
            if find_index_by_name(self.workbook, &candidate).is_none() {
                return self.add(candidate);
            }
            suffix += 1;
        }
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.workbook.worksheet_count()
    }

    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, index: usize) -> Result<&mut Worksheet, CellsError> {
        self.workbook
            .worksheets
            .get_mut(index)
            .ok_or(CellsError::WorksheetIndexOutOfRange(index))
    }

    /// Gets the item from the collection.
    pub fn item(&mut self, index: usize) -> Result<&mut Worksheet, CellsError> {
        self.get(index)
    }

    /// Gets the associated value.
    pub fn get_by_name(&mut self, name: &str) -> Result<&mut Worksheet, CellsError> {
        let index = find_index_by_name(self.workbook, name)
            .ok_or_else(|| CellsError::SheetNotFound(name.to_string()))?;
        Ok(&mut self.workbook.worksheets[index])
    }

    /// Gets the item from the collection.
    pub fn item_by_name(&mut self, name: &str) -> Result<&mut Worksheet, CellsError> {
        self.get_by_name(name)
    }

    /// Read-only accessor by index; useful when only shared access is needed.
    pub fn get_ref(&self, index: usize) -> Result<&Worksheet, CellsError> {
        self.workbook
            .worksheets
            .get(index)
            .ok_or(CellsError::WorksheetIndexOutOfRange(index))
    }

    /// Gets the zero-based index of the active worksheet.
    pub fn active_sheet_index(&self) -> usize {
        self.workbook.properties.get_view().get_active_tab()
    }

    /// Gets the zero-based index of the active worksheet.
    pub fn get_active_sheet_index(&self) -> usize {
        self.active_sheet_index()
    }

    /// Sets the zero-based index of the active worksheet.
    pub fn set_active_sheet_index(&mut self, value: usize) -> Result<(), CellsError> {
        if value >= self.workbook.worksheets.len() {
            return Err(CellsError::WorksheetIndexOutOfRange(value));
        }
        self.workbook
            .properties
            .get_view_mut()
            .set_active_tab(value);
        Ok(())
    }

    /// Gets the name of the active worksheet.
    pub fn active_sheet_name(&self) -> String {
        self.workbook
            .worksheets
            .get(self.active_sheet_index())
            .map(|sheet| sheet.name.clone())
            .unwrap_or_else(|| "Sheet1".to_string())
    }

    /// Gets the name of the active worksheet.
    pub fn get_active_sheet_name(&self) -> String {
        self.active_sheet_name()
    }

    /// Sets the name of the active worksheet.
    pub fn set_active_sheet_name(&mut self, value: &str) -> Result<(), CellsError> {
        let index = find_index_by_name(self.workbook, value)
            .ok_or_else(|| CellsError::SheetNotFound(value.to_string()))?;
        self.set_active_sheet_index(index)
    }

    /// Removes an item.
    pub fn remove_at(&mut self, index: usize) -> Result<(), CellsError> {
        if self.workbook.worksheets.len() == 1 {
            return Err(CellsError::Unsupported("remove last worksheet"));
        }
        if index >= self.workbook.worksheets.len() {
            return Err(CellsError::WorksheetIndexOutOfRange(index));
        }

        self.workbook.worksheets.remove(index);
        let active = self.workbook.properties.get_view().get_active_tab();
        let next_active = if active > index {
            active - 1
        } else if active >= self.workbook.worksheets.len() {
            self.workbook.worksheets.len() - 1
        } else {
            active
        };
        self.workbook
            .properties
            .get_view_mut()
            .set_active_tab(next_active);

        if self.workbook.properties.get_view().get_first_sheet() >= self.workbook.worksheets.len() {
            self.workbook
                .properties
                .get_view_mut()
                .set_first_sheet(self.workbook.worksheets.len() - 1);
        }

        Ok(())
    }

    /// Removes an item.
    pub fn remove_at_name(&mut self, name: &str) -> Result<(), CellsError> {
        let index = find_index_by_name(self.workbook, name)
            .ok_or_else(|| CellsError::SheetNotFound(name.to_string()))?;
        self.remove_at(index)
    }

    /// Gets the number of items in the collection.
    pub fn len(&self) -> usize {
        self.workbook.worksheets.len()
    }

    /// Returns whether the collection is empty.
    pub fn is_empty(&self) -> bool {
        self.workbook.worksheets.is_empty()
    }
}
