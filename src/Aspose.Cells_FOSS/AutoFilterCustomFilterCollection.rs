use super::*;

/// Represents a collection of auto filter custom filter objects.
pub struct AutoFilterCustomFilterCollection<'a> {
    pub(crate) column: &'a mut FilterColumnData,
}

impl<'a> AutoFilterCustomFilterCollection<'a> {
    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.column.custom_filters.len()
    }

    /// Gets a value indicating whether match all.
    pub fn get_match_all(&self) -> bool {
        self.column.custom_filters_match_all
    }

    /// Sets a value indicating whether match all.
    pub fn set_match_all(&mut self, value: bool) {
        self.column.custom_filters_match_all = value;
    }

    /// Adds the specified item.
    pub fn add(&mut self, operator: FilterOperatorType, value: impl Into<String>) -> usize {
        self.column.custom_filters.push(AutoFilterCustomFilterData {
            operator,
            value: normalize_text(value, "value"),
        });
        self.column.custom_filters.len() - 1
    }

    /// Gets the item from the collection.
    pub fn get(&mut self, index: usize) -> Option<AutoFilterCustomFilter<'_>> {
        if index >= self.column.custom_filters.len() {
            return None;
        }
        Some(AutoFilterCustomFilter {
            owner: &mut self.column.custom_filters,
            index,
        })
    }

    /// Clears the current state.
    pub fn clear(&mut self) {
        self.column.custom_filters.clear();
    }
}
