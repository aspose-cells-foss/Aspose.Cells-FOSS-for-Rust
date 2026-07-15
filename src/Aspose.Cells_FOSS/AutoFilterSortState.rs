use super::*;

/// Represents auto filter sort state.
pub struct AutoFilterSortState<'a> {
    pub(crate) state: &'a mut AutoFilterSortStateData,
}

impl<'a> AutoFilterSortState<'a> {
    /// Gets the associated value.
    pub fn get_reference(&self) -> &str {
        &self.state.reference
    }
    /// Sets the associated value.
    pub fn set_reference(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        self.state.reference = normalize_optional_range(value, "Ref")?;
        Ok(())
    }
    /// Gets a value indicating whether case sensitive.
    pub fn get_case_sensitive(&self) -> bool {
        self.state.case_sensitive
    }
    /// Sets a value indicating whether case sensitive.
    pub fn set_case_sensitive(&mut self, value: bool) {
        self.state.case_sensitive = value;
    }
    /// Gets the sort method.
    pub fn get_sort_method(&self) -> &str {
        &self.state.sort_method
    }
    /// Sets the sort method.
    pub fn set_sort_method(&mut self, value: impl Into<String>) {
        self.state.sort_method = normalize_optional_text(value);
    }
    /// Gets the sort conditions.
    pub fn sort_conditions(&mut self) -> AutoFilterSortConditionCollection<'_> {
        AutoFilterSortConditionCollection {
            owner: &mut self.state.sort_conditions,
        }
    }
    /// Gets the sort conditions.
    pub fn get_sort_conditions(&mut self) -> AutoFilterSortConditionCollection<'_> {
        self.sort_conditions()
    }
}
