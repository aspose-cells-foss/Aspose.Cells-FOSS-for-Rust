use super::*;

/// Represents a collection of filter value objects.
pub struct FilterValueCollection<'a> {
    pub(crate) values: &'a mut Vec<String>,
}

impl<'a> FilterValueCollection<'a> {
    /// Gets the number of items.
    pub fn count(&self) -> usize {
        self.values.len()
    }

    /// Adds the specified item.
    pub fn add(&mut self, value: impl Into<String>) {
        self.values.push(normalize_text(value, "value"));
    }

    /// Gets the item from the collection.
    pub fn get(&self, index: usize) -> Option<&str> {
        self.values.get(index).map(|value| value.as_str())
    }

    /// Clears the current state.
    pub fn clear(&mut self) {
        self.values.clear();
    }
}
