#![allow(unsafe_code)]

use super::*;
use std::marker::PhantomData;

/// Represents a collection of validation objects.
pub struct ValidationCollection<'a> {
    pub(crate) worksheet: *mut Worksheet,
    pub(crate) _marker: PhantomData<&'a mut Worksheet>,
}

impl<'a> ValidationCollection<'a> {
    fn owner(&self) -> &Vec<ValidationModel> {
        // SAFETY: The pointer comes from a live worksheet-owned collection.
        unsafe { &(*self.worksheet).validations }
    }

    fn owner_mut(&mut self) -> &mut Vec<ValidationModel> {
        // SAFETY: The mutable pointer access is scoped to this facade value.
        unsafe { &mut (*self.worksheet).validations }
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.owner().len()
    }

    /// Adds the specified item.
    pub fn add(&mut self, area: CellArea) -> Result<usize, CellsError> {
        Self::validate_area(area)?;
        Self::ensure_no_overlap(self.owner(), None, area)?;

        let mut validation = ValidationModel::default();
        validation.areas.push(area);
        self.owner_mut().push(validation);
        Ok(self.owner().len() - 1)
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, index: usize) -> Option<Validation<'_>> {
        if index >= self.owner().len() {
            return None;
        }
        Some(Validation {
            owner: self.owner_mut() as *mut Vec<ValidationModel>,
            index,
            _marker: PhantomData,
        })
    }

    /// Gets the associated value.
    pub fn get_validation_in_cell(
        &mut self,
        row: i32,
        column: i32,
    ) -> Result<Option<Validation<'_>>, CellsError> {
        if row < 0 || column < 0 {
            return Err(CellsError::InvalidInput(
                "Row and column indices must be non-negative.".to_string(),
            ));
        }
        let index = self.owner().iter().position(|validation| {
            validation
                .areas
                .iter()
                .any(|area| Self::contains(*area, row, column))
        });
        let Some(index) = index else {
            return Ok(None);
        };
        Ok(Some(Validation {
            owner: self.owner_mut() as *mut Vec<ValidationModel>,
            index,
            _marker: PhantomData,
        }))
    }

    /// Removes an item.
    pub fn remove_a_cell(&mut self, row: i32, column: i32) -> Result<(), CellsError> {
        if row < 0 || column < 0 {
            return Err(CellsError::InvalidInput(
                "Row and column indices must be non-negative.".to_string(),
            ));
        }
        self.remove_area(CellArea::create_cell_area(row, column, row, column)?)
    }

    /// Removes an item.
    pub fn remove_area(&mut self, area: CellArea) -> Result<(), CellsError> {
        Self::validate_area(area)?;
        for index in (0..self.owner().len()).rev() {
            let replacement = Self::subtract_areas(&self.owner()[index].areas, area);
            self.owner_mut()[index].areas = replacement;
            if self.owner()[index].areas.is_empty() {
                self.owner_mut().remove(index);
            }
        }
        Ok(())
    }

    pub(crate) fn add_area_to_validation(
        owner: &mut [ValidationModel],
        index: usize,
        area: CellArea,
    ) -> Result<(), CellsError> {
        Self::validate_area(area)?;
        Self::ensure_no_overlap(owner, Some(index), area)?;
        if owner[index]
            .areas
            .iter()
            .any(|existing| Self::areas_overlap(*existing, area))
        {
            return Err(CellsError::InvalidInput(
                "Validation areas must not overlap.".to_string(),
            ));
        }
        owner[index].areas.push(area);
        Self::sort_areas(&mut owner[index].areas);
        Ok(())
    }

    pub(crate) fn remove_area_from_validation(
        owner: &mut Vec<ValidationModel>,
        index: usize,
        area: CellArea,
    ) -> Result<(), CellsError> {
        Self::validate_area(area)?;
        let replacement = Self::subtract_areas(&owner[index].areas, area);
        owner[index].areas = replacement;
        if owner[index].areas.is_empty() {
            owner.remove(index);
        }
        Ok(())
    }

    pub(crate) fn validate_area(area: CellArea) -> Result<(), CellsError> {
        if area.start_row < 0
            || area.start_column < 0
            || area.end_row < area.start_row
            || area.end_column < area.start_column
        {
            return Err(CellsError::InvalidInput(
                "Validation area must be a positive cell range.".to_string(),
            ));
        }
        Ok(())
    }

    pub(crate) fn ensure_no_overlap(
        validations: &[ValidationModel],
        current_index: Option<usize>,
        candidate: CellArea,
    ) -> Result<(), CellsError> {
        for (validation_index, validation) in validations.iter().enumerate() {
            if current_index == Some(validation_index) {
                continue;
            }
            for area in &validation.areas {
                if Self::areas_overlap(*area, candidate) {
                    return Err(CellsError::InvalidInput(
                        "Validation areas must not overlap.".to_string(),
                    ));
                }
            }
        }
        Ok(())
    }

    pub(crate) fn subtract_areas(source_areas: &[CellArea], removal: CellArea) -> Vec<CellArea> {
        let mut remaining = Vec::new();
        for area in source_areas {
            Self::subtract_area(*area, removal, &mut remaining);
        }
        Self::sort_areas(&mut remaining);
        remaining
    }

    pub(crate) fn subtract_area(source: CellArea, removal: CellArea, output: &mut Vec<CellArea>) {
        if !Self::areas_overlap(source, removal) {
            output.push(source);
            return;
        }

        let source_last_row = source.end_row;
        let source_last_column = source.end_column;
        let removal_last_row = removal.end_row;
        let removal_last_column = removal.end_column;

        let overlap_first_row = source.start_row.max(removal.start_row);
        let overlap_first_column = source.start_column.max(removal.start_column);
        let overlap_last_row = source_last_row.min(removal_last_row);
        let overlap_last_column = source_last_column.min(removal_last_column);

        Self::add_if_non_empty(
            output,
            source.start_row,
            source.start_column,
            overlap_first_row - 1,
            source_last_column,
        );
        Self::add_if_non_empty(
            output,
            overlap_last_row + 1,
            source.start_column,
            source_last_row,
            source_last_column,
        );
        Self::add_if_non_empty(
            output,
            overlap_first_row,
            source.start_column,
            overlap_last_row,
            overlap_first_column - 1,
        );
        Self::add_if_non_empty(
            output,
            overlap_first_row,
            overlap_last_column + 1,
            overlap_last_row,
            source_last_column,
        );
    }

    pub(crate) fn add_if_non_empty(
        areas: &mut Vec<CellArea>,
        first_row: i32,
        first_column: i32,
        last_row: i32,
        last_column: i32,
    ) {
        if last_row < first_row || last_column < first_column {
            return;
        }
        areas.push(CellArea {
            start_row: first_row.min(last_row),
            start_column: first_column.min(last_column),
            end_row: first_row.max(last_row),
            end_column: first_column.max(last_column),
        });
    }

    pub(crate) fn areas_overlap(left: CellArea, right: CellArea) -> bool {
        left.start_row <= right.end_row
            && right.start_row <= left.end_row
            && left.start_column <= right.end_column
            && right.start_column <= left.end_column
    }

    pub(crate) fn contains(area: CellArea, row: i32, column: i32) -> bool {
        row >= area.start_row
            && row <= area.end_row
            && column >= area.start_column
            && column <= area.end_column
    }

    pub(crate) fn sort_areas(areas: &mut [CellArea]) {
        areas.sort_by(|left, right| match Self::compare_areas(*left, *right) {
            value if value < 0 => std::cmp::Ordering::Less,
            value if value > 0 => std::cmp::Ordering::Greater,
            _ => std::cmp::Ordering::Equal,
        });
    }

    pub(crate) fn compare_areas(left: CellArea, right: CellArea) -> i32 {
        match left.start_row.cmp(&right.start_row) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Greater => 1,
            std::cmp::Ordering::Equal => match left.start_column.cmp(&right.start_column) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Greater => 1,
                std::cmp::Ordering::Equal => {
                    let left_rows = left.end_row - left.start_row;
                    let right_rows = right.end_row - right.start_row;
                    match left_rows.cmp(&right_rows) {
                        std::cmp::Ordering::Less => -1,
                        std::cmp::Ordering::Greater => 1,
                        std::cmp::Ordering::Equal => {
                            let left_columns = left.end_column - left.start_column;
                            let right_columns = right.end_column - right.start_column;
                            match left_columns.cmp(&right_columns) {
                                std::cmp::Ordering::Less => -1,
                                std::cmp::Ordering::Greater => 1,
                                std::cmp::Ordering::Equal => 0,
                            }
                        }
                    }
                }
            },
        }
    }
}
