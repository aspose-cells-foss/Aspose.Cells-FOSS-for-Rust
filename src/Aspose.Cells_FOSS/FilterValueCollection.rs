use super::*;

/// Represents a collection of filter value objects.
pub struct FilterValueCollection<'a> {
    pub(crate) column: &'a mut FilterColumnData,
}

impl<'a> FilterValueCollection<'a> {
    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.column.filters.len()
    }

    /// Adds the specified item.
    pub fn add(&mut self, value: impl Into<String>) {
        self.column.filters.push(normalize_text(value, "value"));
    }

    /// Gets the item from the collection.
    pub fn get(&self, index: usize) -> Option<&str> {
        self.column.filters.get(index).map(String::as_str)
    }

    /// Clears the current state.
    pub fn clear(&mut self) {
        self.column.filters.clear();
        self.column.include_blanks = false;
        self.column.calendar_type = None;
        self.column.date_group_items_xml.clear();
    }
}
