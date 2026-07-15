#![allow(unsafe_code)]

use super::*;
use std::marker::PhantomData;

/// Represents a collection of conditional formatting objects.
pub struct ConditionalFormattingCollection<'a> {
    pub(crate) worksheet: *mut Worksheet,
    pub(crate) _marker: PhantomData<&'a mut Worksheet>,
}

impl<'a> ConditionalFormattingCollection<'a> {
    fn owner(&self) -> &Vec<ConditionalFormattingModel> {
        // SAFETY: The pointer comes from a live worksheet-owned collection.
        unsafe { &(*self.worksheet).conditional_formattings }
    }

    fn owner_mut(&mut self) -> &mut Vec<ConditionalFormattingModel> {
        // SAFETY: The mutable pointer access is scoped to this facade value.
        unsafe { &mut (*self.worksheet).conditional_formattings }
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.owner().len()
    }

    /// Adds the specified item.
    pub fn add(&mut self) -> usize {
        self.owner_mut().push(ConditionalFormattingModel::default());
        self.owner().len() - 1
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, index: usize) -> Option<FormatConditionCollection<'_>> {
        if index >= self.owner().len() {
            return None;
        }
        Some(FormatConditionCollection {
            owner: self.owner_mut() as *mut Vec<ConditionalFormattingModel>,
            index,
            _marker: PhantomData,
        })
    }

    /// Removes an item.
    pub fn remove_at(&mut self, index: usize) -> Result<(), CellsError> {
        if index >= self.owner().len() {
            return Err(CellsError::IndexOutOfRange(
                "Conditional formatting index was out of range.".to_string(),
            ));
        }
        self.owner_mut().remove(index);
        Ok(())
    }

    /// Removes an item.
    pub fn remove_area(
        &mut self,
        start_row: i32,
        start_column: i32,
        total_rows: i32,
        total_columns: i32,
    ) -> Result<(), CellsError> {
        let area = CellArea::create_cell_area(
            start_row,
            start_column,
            start_row + total_rows - 1,
            start_column + total_columns - 1,
        )?;
        for index in (0..self.owner().len()).rev() {
            FormatConditionCollection::remove_area_internal(self.owner_mut(), index, area)?;
        }
        Ok(())
    }

    pub(crate) fn get_next_priority(collections: &[ConditionalFormattingModel]) -> i32 {
        let mut max_priority = 0;
        for collection in collections {
            for condition in &collection.conditions {
                max_priority = max_priority.max(condition.priority);
            }
        }
        max_priority + 1
    }
}
