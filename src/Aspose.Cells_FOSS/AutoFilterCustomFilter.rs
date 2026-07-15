use super::*;

/// Represents auto filter custom filter.
pub struct AutoFilterCustomFilter<'a> {
    pub(crate) owner: &'a mut Vec<AutoFilterCustomFilterData>,
    pub(crate) index: usize,
}

impl<'a> AutoFilterCustomFilter<'a> {
    fn model(&self) -> &AutoFilterCustomFilterData {
        &self.owner[self.index]
    }

    fn model_mut(&mut self) -> &mut AutoFilterCustomFilterData {
        &mut self.owner[self.index]
    }

    /// Gets the operator.
    pub fn get_operator(&self) -> FilterOperatorType {
        self.model().operator.clone()
    }

    /// Sets the operator.
    pub fn set_operator(&mut self, value: FilterOperatorType) {
        self.model_mut().operator = value;
    }

    /// Gets the value.
    pub fn get_value(&self) -> &str {
        &self.model().value
    }

    /// Sets the value.
    pub fn set_value(&mut self, value: impl Into<String>) {
        self.model_mut().value = normalize_text(value, "value");
    }
}
