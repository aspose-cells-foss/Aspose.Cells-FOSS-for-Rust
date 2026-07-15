use super::*;

/// Represents auto filter color filter.
pub struct AutoFilterColorFilter<'a> {
    pub(crate) model: &'a mut AutoFilterColorFilterData,
}

impl<'a> AutoFilterColorFilter<'a> {
    /// Gets a value indicating whether enabled.
    pub fn get_enabled(&self) -> bool {
        self.model.enabled
    }

    /// Sets a value indicating whether enabled.
    pub fn set_enabled(&mut self, value: bool) {
        self.model.enabled = value;
    }

    /// Gets the differential style id.
    pub fn get_differential_style_id(&self) -> Option<u32> {
        self.model.differential_style_id
    }

    /// Sets the differential style id.
    pub fn set_differential_style_id(&mut self, value: Option<u32>) {
        self.model.differential_style_id = value;
    }

    /// Gets a value indicating whether cell color.
    pub fn get_cell_color(&self) -> bool {
        self.model.cell_color
    }

    /// Sets a value indicating whether cell color.
    pub fn set_cell_color(&mut self, value: bool) {
        self.model.cell_color = value;
    }
}
