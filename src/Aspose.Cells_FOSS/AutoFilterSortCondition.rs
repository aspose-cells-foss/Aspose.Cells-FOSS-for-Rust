use super::*;

/// Represents auto filter sort condition.
pub struct AutoFilterSortCondition<'a> {
    pub(crate) owner: &'a mut Vec<AutoFilterSortConditionData>,
    pub(crate) index: usize,
}

impl<'a> AutoFilterSortCondition<'a> {
    fn model(&self) -> &AutoFilterSortConditionData {
        &self.owner[self.index]
    }
    fn model_mut(&mut self) -> &mut AutoFilterSortConditionData {
        &mut self.owner[self.index]
    }
    /// Gets the associated value.
    pub fn get_reference(&self) -> &str {
        &self.model().reference
    }
    /// Gets a value indicating whether descending.
    pub fn get_descending(&self) -> bool {
        self.model().descending
    }
    /// Sets a value indicating whether descending.
    pub fn set_descending(&mut self, value: bool) {
        self.model_mut().descending = value;
    }
    /// Gets the sort by.
    pub fn get_sort_by(&self) -> &str {
        &self.model().sort_by
    }
    /// Sets the sort by.
    pub fn set_sort_by(&mut self, value: impl Into<String>) {
        self.model_mut().sort_by = normalize_optional_text(value);
    }
    /// Gets the custom list.
    pub fn get_custom_list(&self) -> &str {
        &self.model().custom_list
    }
    /// Sets the custom list.
    pub fn set_custom_list(&mut self, value: impl Into<String>) {
        self.model_mut().custom_list = normalize_optional_text(value);
    }
    /// Gets the differential style id.
    pub fn get_differential_style_id(&self) -> Option<u32> {
        self.model().differential_style_id
    }
    /// Sets the differential style id.
    pub fn set_differential_style_id(&mut self, value: Option<u32>) {
        self.model_mut().differential_style_id = value;
    }
    /// Gets the icon set.
    pub fn get_icon_set(&self) -> &str {
        &self.model().icon_set
    }
    /// Sets the icon set.
    pub fn set_icon_set(&mut self, value: impl Into<String>) {
        self.model_mut().icon_set = normalize_optional_text(value);
    }
    /// Gets the icon id.
    pub fn get_icon_id(&self) -> Option<u32> {
        self.model().icon_id
    }
    /// Sets the icon id.
    pub fn set_icon_id(&mut self, value: Option<u32>) {
        self.model_mut().icon_id = value;
    }
}
