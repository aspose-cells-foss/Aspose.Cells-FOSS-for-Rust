use super::*;

/// Represents a collection of filter column objects.
pub struct FilterColumnCollection<'a> {
    pub(crate) auto_filter: &'a mut AutoFilterData,
}

impl<'a> FilterColumnCollection<'a> {
    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.auto_filter.filter_columns.len()
    }
    /// Gets the number of items.
    pub fn get_count(&self) -> usize {
        self.count()
    }

    /// Adds the specified item.
    pub fn add(&mut self, column_index: i32) -> Result<usize, CellsError> {
        if column_index < 0 {
            return Err(CellsError::InvalidInput(
                "Column index must be non-negative.".to_string(),
            ));
        }
        let column_index = column_index as u32;
        if self
            .auto_filter
            .filter_columns
            .iter()
            .any(|col| col.column_index == column_index)
        {
            return Err(CellsError::InvalidInput(
                "Filter column already exists.".to_string(),
            ));
        }
        self.auto_filter.filter_columns.push(FilterColumnData {
            column_index,
            ..Default::default()
        });
        self.auto_filter
            .filter_columns
            .sort_by_key(|column| column.column_index);
        self.auto_filter
            .filter_columns
            .iter()
            .position(|column| column.column_index == column_index)
            .ok_or_else(|| CellsError::InvalidInput("Filter column should exist.".to_string()))
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, index: usize) -> Option<FilterColumn<'_>> {
        if index >= self.auto_filter.filter_columns.len() {
            return None;
        }
        Some(FilterColumn {
            owner: &mut self.auto_filter.filter_columns,
            index,
        })
    }

    /// Gets the item from the collection.
    pub fn item(&mut self, index: usize) -> Option<FilterColumn<'_>> {
        self.get(index)
    }

    /// Removes an item.
    pub fn remove_at(&mut self, index: usize) -> Result<(), CellsError> {
        if index >= self.auto_filter.filter_columns.len() {
            return Err(CellsError::IndexOutOfRange(
                "Filter column index was out of range.".to_string(),
            ));
        }
        self.auto_filter.filter_columns.remove(index);
        Ok(())
    }

    /// Clears the current state.
    pub fn clear(&mut self) {
        self.auto_filter.filter_columns.clear();
    }
}
