use super::*;

/// Represents auto filter dynamic filter.
pub struct AutoFilterDynamicFilter<'a> {
    pub(crate) model: &'a mut AutoFilterDynamicFilterData,
}

impl<'a> AutoFilterDynamicFilter<'a> {
    /// Gets a value indicating whether enabled.
    pub fn get_enabled(&self) -> bool {
        self.model.enabled
    }
    /// Sets a value indicating whether enabled.
    pub fn set_enabled(&mut self, value: bool) {
        self.model.enabled = value;
    }
    /// Gets the type.
    pub fn get_type(&self) -> &str {
        &self.model.filter_type
    }
    /// Sets the type.
    pub fn set_type(&mut self, value: impl Into<String>) {
        self.model.filter_type = normalize_optional_text(value);
    }
    /// Gets the value.
    pub fn get_value(&self) -> Option<f64> {
        self.model.value
    }
    /// Sets the value.
    pub fn set_value(&mut self, value: Option<f64>) {
        self.model.value = value;
    }
    /// Gets the max value.
    pub fn get_max_value(&self) -> Option<f64> {
        self.model.max_value
    }
    /// Sets the max value.
    pub fn set_max_value(&mut self, value: Option<f64>) {
        self.model.max_value = value;
    }
}
