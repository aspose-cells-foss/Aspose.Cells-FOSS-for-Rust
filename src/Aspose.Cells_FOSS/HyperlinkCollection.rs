use super::*;
use std::marker::PhantomData;

/// Encapsulates the hyperlinks defined for a worksheet.
pub struct HyperlinkCollection<'a> {
    pub(crate) worksheet: WorksheetPtr,
    pub(crate) _marker: PhantomData<&'a mut Worksheet>,
}

impl<'a> HyperlinkCollection<'a> {
    fn owner(&self) -> &Vec<HyperlinkData> {
        &self.worksheet.as_ref().hyperlinks
    }

    fn owner_mut(&mut self) -> &mut Vec<HyperlinkData> {
        &mut self.worksheet.as_mut().hyperlinks
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.owner().len()
    }

    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }

    /// Adds a hyperlink over the specified A1 range and optional display text metadata.
    pub fn add(
        &mut self,
        cell_name: impl Into<String>,
        total_rows: i32,
        total_columns: i32,
        address: impl Into<String>,
    ) -> Result<usize, CellsError> {
        let cell_name = cell_name.into();
        if total_rows <= 0 || total_columns <= 0 {
            return Err(CellsError::InvalidInput(
                "Hyperlink range dimensions must be positive.".to_string(),
            ));
        }
        let address = address.into();
        if address.trim().is_empty() {
            return Err(CellsError::InvalidInput(
                "Hyperlink address must be non-empty.".to_string(),
            ));
        }
        let (first_row, first_column) = parse_a1_address(cell_name.trim())
            .map_err(|_| CellsError::InvalidCellReference(cell_name.trim().to_string()))?;
        self.add_internal(
            first_row,
            first_column,
            total_rows as u32,
            total_columns as u32,
            address,
        )
    }

    /// Adds an item.
    pub fn add_at(
        &mut self,
        first_row: i32,
        first_column: i32,
        total_rows: i32,
        total_columns: i32,
        address: impl Into<String>,
    ) -> Result<usize, CellsError> {
        if first_row < 0 || first_column < 0 {
            return Err(CellsError::InvalidInput(
                "Hyperlink origin indices must be non-negative.".to_string(),
            ));
        }
        if total_rows <= 0 || total_columns <= 0 {
            return Err(CellsError::InvalidInput(
                "Hyperlink range dimensions must be positive.".to_string(),
            ));
        }
        let address = address.into();
        if address.trim().is_empty() {
            return Err(CellsError::InvalidInput(
                "Hyperlink address must be non-empty.".to_string(),
            ));
        }
        self.add_internal(
            first_row as u32,
            first_column as u32,
            total_rows as u32,
            total_columns as u32,
            address,
        )
    }

    fn add_internal(
        &mut self,
        first_row: u32,
        first_column: u32,
        total_rows: u32,
        total_columns: u32,
        address: String,
    ) -> Result<usize, CellsError> {
        let mut candidate = HyperlinkData {
            first_row,
            first_column,
            total_rows,
            total_columns,
            ..Default::default()
        };
        assign_hyperlink_address(&mut candidate, address);
        for hyperlink in self.owner().iter() {
            if hyperlinks_overlap(hyperlink, &candidate) {
                return Err(CellsError::InvalidInput(
                    "Hyperlink ranges must not overlap.".to_string(),
                ));
            }
        }
        self.owner_mut().push(candidate);
        Ok(self.owner().len() - 1)
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, index: usize) -> Option<Hyperlink<'_>> {
        if index >= self.owner().len() {
            return None;
        }
        Some(Hyperlink {
            owner: VecOwnerPtr::from_mut(self.owner_mut()),
            index,
            _marker: PhantomData,
        })
    }

    /// Gets the item from the collection.
    pub fn item(&mut self, index: usize) -> Option<Hyperlink<'_>> {
        self.get(index)
    }

    /// Removes an item.
    pub fn remove_at(&mut self, index: usize) -> Result<(), CellsError> {
        if index >= self.owner().len() {
            return Err(CellsError::IndexOutOfRange(
                "Hyperlink index was out of range.".to_string(),
            ));
        }
        self.owner_mut().remove(index);
        Ok(())
    }

    /// Removes all hyperlinks from the worksheet.
    pub fn clear(&mut self) {
        self.owner_mut().clear();
    }
}
