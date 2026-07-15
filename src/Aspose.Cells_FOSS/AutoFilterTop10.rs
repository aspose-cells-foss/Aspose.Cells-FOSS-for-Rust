use super::*;

/// Represents auto filter top10.
pub struct AutoFilterTop10<'a> {
    pub(crate) model: &'a mut AutoFilterTop10Data,
}

impl<'a> AutoFilterTop10<'a> {
    /// Gets a value indicating whether enabled.
    pub fn get_enabled(&self) -> bool {
        self.model.enabled
    }
    /// Sets a value indicating whether enabled.
    pub fn set_enabled(&mut self, value: bool) {
        self.model.enabled = value;
    }
    /// Gets a value indicating whether top.
    pub fn get_top(&self) -> bool {
        self.model.top
    }
    /// Sets a value indicating whether top.
    pub fn set_top(&mut self, value: bool) {
        self.model.top = value;
    }
    /// Gets a value indicating whether percent.
    pub fn get_percent(&self) -> bool {
        self.model.percent
    }
    /// Sets a value indicating whether percent.
    pub fn set_percent(&mut self, value: bool) {
        self.model.percent = value;
    }
    /// Gets the value.
    pub fn get_value(&self) -> Option<f64> {
        self.model.value
    }
    /// Sets the value.
    pub fn set_value(&mut self, value: Option<f64>) {
        self.model.value = value;
    }
    /// Gets the filter value.
    pub fn get_filter_value(&self) -> Option<f64> {
        self.model.filter_value
    }
    /// Sets the filter value.
    pub fn set_filter_value(&mut self, value: Option<f64>) {
        self.model.filter_value = value;
    }
}
