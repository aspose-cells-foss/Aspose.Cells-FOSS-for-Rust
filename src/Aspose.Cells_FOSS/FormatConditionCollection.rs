#![allow(unsafe_code)]

use super::*;
use std::marker::PhantomData;

/// Represents a collection of format condition objects.
pub struct FormatConditionCollection<'a> {
    pub(crate) owner: *mut Vec<ConditionalFormattingModel>,
    pub(crate) index: usize,
    pub(crate) _marker: PhantomData<&'a mut Vec<ConditionalFormattingModel>>,
}

impl<'a> FormatConditionCollection<'a> {
    fn owner(&self) -> &Vec<ConditionalFormattingModel> {
        // SAFETY: The pointer comes from a live worksheet-owned collection.
        unsafe { &*self.owner }
    }

    fn owner_mut(&mut self) -> &mut Vec<ConditionalFormattingModel> {
        // SAFETY: The mutable pointer access is scoped to this facade value.
        unsafe { &mut *self.owner }
    }

    fn model(&self) -> &ConditionalFormattingModel {
        &self.owner()[self.index]
    }

    fn model_mut(&mut self) -> &mut ConditionalFormattingModel {
        let index = self.index;
        &mut self.owner_mut()[index]
    }

    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.model().conditions.len()
    }

    /// Gets the number of cell ranges covered by this conditional-formatting collection.
    pub fn range_count(&self) -> usize {
        self.model().areas.len()
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, index: usize) -> Option<FormatCondition<'_>> {
        if index >= self.model().conditions.len() {
            return None;
        }
        Some(FormatCondition {
            owner: self.owner,
            collection_index: self.index,
            condition_index: index,
            _marker: PhantomData,
        })
    }

    /// Adds the specified item.
    pub fn add(
        &mut self,
        area: CellArea,
        condition_type: FormatConditionType,
        operator_type: OperatorType,
        formula1: impl Into<String>,
        formula2: impl Into<String>,
    ) -> Result<usize, CellsError> {
        self.add_area(area)?;
        Ok(self.add_condition_with_details(condition_type, operator_type, formula1, formula2))
    }

    /// Adds an item.
    pub fn add_condition(&mut self, condition_type: FormatConditionType) -> usize {
        self.add_condition_with_details(condition_type, OperatorType::None, "", "")
    }

    /// Adds an item.
    pub fn add_condition_with_details(
        &mut self,
        condition_type: FormatConditionType,
        operator_type: OperatorType,
        formula1: impl Into<String>,
        formula2: impl Into<String>,
    ) -> usize {
        let mut condition = FormatConditionModel {
            condition_type,
            operator: operator_type,
            formula1: Self::normalize_formula(Some(formula1.into())),
            formula2: Self::normalize_formula(Some(formula2.into())),
            priority: ConditionalFormattingCollection::get_next_priority(self.owner()),
            style: Style::default(),
            ..FormatConditionModel::default()
        };
        Self::initialize_defaults(&mut condition);
        self.model_mut().conditions.push(condition);
        self.model().conditions.len() - 1
    }

    /// Adds an item.
    pub fn add_area(&mut self, area: CellArea) -> Result<(), CellsError> {
        Self::validate_area(area)?;
        self.model_mut().areas.push(area);
        Self::sort_areas(&mut self.model_mut().areas);
        Ok(())
    }

    /// Gets the associated value.
    pub fn get_cell_area(&self, index: usize) -> Result<CellArea, CellsError> {
        self.model().areas.get(index).copied().ok_or_else(|| {
            CellsError::InvalidInput(
                "Conditional formatting area index was out of range.".to_string(),
            )
        })
    }

    /// Removes an item.
    pub fn remove_area(&mut self, index: usize) -> Result<(), CellsError> {
        if index >= self.model().areas.len() {
            return Err(CellsError::InvalidInput(
                "Conditional formatting area index was out of range.".to_string(),
            ));
        }
        self.model_mut().areas.remove(index);
        let collection_index = self.index;
        Self::remove_collection_if_empty(self.owner_mut(), collection_index);
        Ok(())
    }

    /// Removes an item.
    pub fn remove_area_by_cells(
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
        let collection_index = self.index;
        Self::remove_area_internal(self.owner_mut(), collection_index, area)
    }

    /// Removes an item.
    pub fn remove_condition(&mut self, index: usize) -> Result<(), CellsError> {
        if index >= self.model().conditions.len() {
            return Err(CellsError::InvalidInput(
                "Format condition index was out of range.".to_string(),
            ));
        }
        self.model_mut().conditions.remove(index);
        let collection_index = self.index;
        Self::remove_collection_if_empty(self.owner_mut(), collection_index);
        Ok(())
    }

    pub(crate) fn remove_condition_internal(
        owner: &mut Vec<ConditionalFormattingModel>,
        collection_index: usize,
        condition_index: usize,
    ) {
        owner[collection_index].conditions.remove(condition_index);
        Self::remove_collection_if_empty(owner, collection_index);
    }

    pub(crate) fn remove_area_internal(
        owner: &mut Vec<ConditionalFormattingModel>,
        collection_index: usize,
        area: CellArea,
    ) -> Result<(), CellsError> {
        Self::validate_area(area)?;
        let replacement = Self::subtract_areas(&owner[collection_index].areas, area);
        owner[collection_index].areas = replacement;
        Self::remove_collection_if_empty(owner, collection_index);
        Ok(())
    }

    pub(crate) fn initialize_defaults(condition: &mut FormatConditionModel) {
        match condition.condition_type {
            FormatConditionType::DuplicateValues => condition.duplicate = true,
            FormatConditionType::UniqueValues => condition.duplicate = false,
            FormatConditionType::Top10 => {
                condition.top = true;
                if condition.rank == 0 {
                    condition.rank = 10;
                }
            }
            FormatConditionType::Bottom10 => {
                condition.top = false;
                if condition.rank == 0 {
                    condition.rank = 10;
                }
            }
            FormatConditionType::AboveAverage => condition.above = true,
            FormatConditionType::BelowAverage => condition.above = false,
            FormatConditionType::ColorScale if condition.color_scale_count == 0 => {
                condition.color_scale_count = 2;
            }
            FormatConditionType::DataBar if condition.bar_color.is_none() => {
                condition.bar_color = Some("FF638EC6".to_string());
            }
            FormatConditionType::IconSet if condition.icon_set_type.is_none() => {
                condition.icon_set_type = Some("3TrafficLights1".to_string());
            }
            FormatConditionType::ColorScale
            | FormatConditionType::DataBar
            | FormatConditionType::IconSet => {}
            _ => {}
        }
    }

    pub(crate) fn remove_collection_if_empty(
        owner: &mut Vec<ConditionalFormattingModel>,
        collection_index: usize,
    ) {
        let collection = &owner[collection_index];
        if (!collection.pivot && collection.areas.is_empty()) || collection.conditions.is_empty() {
            owner.remove(collection_index);
        }
    }

    pub(crate) fn normalize_formula(value: Option<String>) -> Option<String> {
        let value = value?;
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return None;
        }
        Some(trimmed.trim_start_matches('=').to_string())
    }

    pub(crate) fn normalize_text(value: Option<String>) -> Option<String> {
        let value = value?;
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return None;
        }
        Some(trimmed.to_string())
    }

    pub(crate) fn validate_area(area: CellArea) -> Result<(), CellsError> {
        if area.start_row < 0
            || area.start_column < 0
            || area.end_row < area.start_row
            || area.end_column < area.start_column
        {
            return Err(CellsError::InvalidInput(
                "Conditional formatting area must be a positive cell range.".to_string(),
            ));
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

        let overlap_first_row = source.start_row.max(removal.start_row);
        let overlap_first_column = source.start_column.max(removal.start_column);
        let overlap_last_row = source.end_row.min(removal.end_row);
        let overlap_last_column = source.end_column.min(removal.end_column);

        Self::add_if_non_empty(
            output,
            source.start_row,
            source.start_column,
            overlap_first_row - 1,
            source.end_column,
        );
        Self::add_if_non_empty(
            output,
            overlap_last_row + 1,
            source.start_column,
            source.end_row,
            source.end_column,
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
            source.end_column,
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
