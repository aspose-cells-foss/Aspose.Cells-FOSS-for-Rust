use super::*;
use std::marker::PhantomData;

/// Represents the collection of comments (legacy notes) on a worksheet.
pub struct CommentCollection<'a> {
    pub(crate) worksheet: WorksheetPtr,
    pub(crate) _marker: PhantomData<&'a mut Worksheet>,
}

impl<'a> CommentCollection<'a> {
    fn owner(&self) -> &Vec<CommentData> {
        &self.worksheet.as_ref().comments
    }

    fn owner_mut(&mut self) -> &mut Vec<CommentData> {
        &mut self.worksheet.as_mut().comments
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.owner().len()
    }

    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }

    /// Adds an empty comment at the given A1-style cell reference and returns it.
    pub fn add(&mut self, row: i32, column: i32) -> Result<usize, CellsError> {
        if row < 0 {
            return Err(CellsError::InvalidInput(
                "Comment row index must be non-negative.".to_string(),
            ));
        }
        if column < 0 {
            return Err(CellsError::InvalidInput(
                "Comment column index must be non-negative.".to_string(),
            ));
        }
        self.add_internal(row as u32, column as u32)
    }

    /// Adds an item.
    pub fn add_a1(&mut self, cell_name: impl Into<String>) -> Result<usize, CellsError> {
        let cell_name = cell_name.into();
        let (row, column) = parse_a1_address(cell_name.trim())
            .map_err(|_| CellsError::InvalidCellReference(cell_name.trim().to_string()))?;
        self.add_internal(row, column)
    }

    fn add_internal(&mut self, row: u32, column: u32) -> Result<usize, CellsError> {
        if self.find_index(row, column).is_some() {
            return Err(CellsError::InvalidInput(
                "Comment for the target cell already exists.".to_string(),
            ));
        }
        self.owner_mut().push(CommentData {
            row,
            column,
            ..Default::default()
        });
        Ok(self.owner().len() - 1)
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, index: usize) -> Option<Comment<'_>> {
        if index >= self.owner().len() {
            return None;
        }
        Some(Comment {
            owner: VecOwnerPtr::from_mut(self.owner_mut()),
            index,
            _marker: PhantomData,
        })
    }

    /// Gets the item from the collection.
    pub fn item(&mut self, index: usize) -> Option<Comment<'_>> {
        self.get(index)
    }

    /// Gets the associated value.
    pub fn get_by_cell_name(
        &mut self,
        cell_name: impl Into<String>,
    ) -> Result<Option<Comment<'_>>, CellsError> {
        let cell_name = cell_name.into();
        let (row, column) = parse_a1_address(cell_name.trim())
            .map_err(|_| CellsError::InvalidCellReference(cell_name.trim().to_string()))?;
        let Some(index) = self.find_index(row, column) else {
            return Ok(None);
        };
        Ok(Some(Comment {
            owner: VecOwnerPtr::from_mut(self.owner_mut()),
            index,
            _marker: PhantomData,
        }))
    }

    /// Gets the item from the collection.
    pub fn item_by_cell_name(
        &mut self,
        cell_name: impl Into<String>,
    ) -> Result<Option<Comment<'_>>, CellsError> {
        self.get_by_cell_name(cell_name)
    }

    /// Removes an item.
    pub fn remove_at(&mut self, index: usize) -> Result<(), CellsError> {
        if index >= self.owner().len() {
            return Err(CellsError::IndexOutOfRange(
                "Comment index was out of range.".to_string(),
            ));
        }
        self.owner_mut().remove(index);
        Ok(())
    }

    /// Removes an item.
    pub fn remove_at_cell_name(&mut self, cell_name: impl Into<String>) -> Result<(), CellsError> {
        let cell_name = cell_name.into();
        let (row, column) = parse_a1_address(cell_name.trim())
            .map_err(|_| CellsError::InvalidCellReference(cell_name.trim().to_string()))?;
        if let Some(index) = self.find_index(row, column) {
            self.owner_mut().remove(index);
        }
        Ok(())
    }

    /// Clears the current state.
    pub fn clear(&mut self) {
        self.owner_mut().clear();
    }

    fn find_index(&self, row: u32, column: u32) -> Option<usize> {
        self.owner()
            .iter()
            .position(|comment| comment.row == row && comment.column == column)
    }
}
