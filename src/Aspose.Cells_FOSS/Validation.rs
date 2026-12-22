#![allow(unsafe_code)]

use super::*;
use std::marker::PhantomData;

/// Represents validation.
pub struct Validation<'a> {
    pub(crate) owner: *mut Vec<ValidationModel>,
    pub(crate) index: usize,
    pub(crate) _marker: PhantomData<&'a mut Vec<ValidationModel>>,
}

impl<'a> Validation<'a> {
    fn owner(&self) -> &Vec<ValidationModel> {
        // SAFETY: The pointer comes from a live worksheet-owned collection.
        unsafe { &*self.owner }
    }

    fn owner_mut(&mut self) -> &mut Vec<ValidationModel> {
        // SAFETY: The mutable pointer access is scoped to this facade value.
        unsafe { &mut *self.owner }
    }

    fn model(&self) -> &ValidationModel {
        &self.owner()[self.index]
    }

    fn model_mut(&mut self) -> &mut ValidationModel {
        let index = self.index;
        &mut self.owner_mut()[index]
    }

    /// Gets the areas to which this validation applies.
    pub fn areas(&self) -> Vec<CellArea> {
        self.model().areas.clone()
    }

    /// Gets the type.
    pub fn get_type(&self) -> ValidationType {
        self.model().validation_type.clone()
    }

    /// Sets the type.
    pub fn set_type(&mut self, value: ValidationType) {
        self.model_mut().is_checkbox = false;
        if value != ValidationType::List {
            self.model_mut().alternate_list_xml = None;
        }
        self.model_mut().validation_type = value;
    }

    /// Gets the alert style.
    pub fn get_alert_style(&self) -> ValidationAlertType {
        self.model().alert_style.clone()
    }

    /// Sets the alert style.
    pub fn set_alert_style(&mut self, value: ValidationAlertType) {
        self.model_mut().alert_style = value;
    }

    /// Gets the operator.
    pub fn get_operator(&self) -> OperatorType {
        self.model().operator.clone()
    }

    /// Sets the operator.
    pub fn set_operator(&mut self, value: OperatorType) {
        self.model_mut().operator = value;
    }

    /// Gets the formula1.
    pub fn get_formula1(&self) -> &str {
        self.model().formula1.as_deref().unwrap_or("")
    }

    /// Sets the formula1.
    pub fn set_formula1(&mut self, value: impl Into<String>) {
        self.model_mut().alternate_list_xml = None;
        self.model_mut().formula1 = Self::normalize_formula(Some(value.into()));
    }

    /// Gets the formula2.
    pub fn get_formula2(&self) -> &str {
        self.model().formula2.as_deref().unwrap_or("")
    }

    /// Sets the formula2.
    pub fn set_formula2(&mut self, value: impl Into<String>) {
        self.model_mut().formula2 = Self::normalize_formula(Some(value.into()));
    }

    /// Gets a value indicating whether ignore blank.
    pub fn get_ignore_blank(&self) -> bool {
        self.model().ignore_blank
    }

    /// Sets a value indicating whether ignore blank.
    pub fn set_ignore_blank(&mut self, value: bool) {
        self.model_mut().ignore_blank = value;
    }

    /// Gets a value indicating whether in cell drop down.
    pub fn get_in_cell_drop_down(&self) -> bool {
        self.model().in_cell_drop_down
    }

    /// Sets a value indicating whether in cell drop down.
    pub fn set_in_cell_drop_down(&mut self, value: bool) {
        self.model_mut().in_cell_drop_down = value;
    }

    /// Gets the input title.
    pub fn get_input_title(&self) -> &str {
        self.model().input_title.as_deref().unwrap_or("")
    }

    /// Sets the input title.
    pub fn set_input_title(&mut self, value: impl Into<String>) {
        self.model_mut().input_title = Self::normalize_text(Some(value.into()));
    }

    /// Gets the input message.
    pub fn get_input_message(&self) -> &str {
        self.model().input_message.as_deref().unwrap_or("")
    }

    /// Sets the input message.
    pub fn set_input_message(&mut self, value: impl Into<String>) {
        self.model_mut().input_message = Self::normalize_text(Some(value.into()));
    }

    /// Gets the error title.
    pub fn get_error_title(&self) -> &str {
        self.model().error_title.as_deref().unwrap_or("")
    }

    /// Sets the error title.
    pub fn set_error_title(&mut self, value: impl Into<String>) {
        self.model_mut().error_title = Self::normalize_text(Some(value.into()));
    }

    /// Gets the error message.
    pub fn get_error_message(&self) -> &str {
        self.model().error_message.as_deref().unwrap_or("")
    }

    /// Sets the error message.
    pub fn set_error_message(&mut self, value: impl Into<String>) {
        self.model_mut().error_message = Self::normalize_text(Some(value.into()));
    }

    /// Gets a value indicating whether show input.
    pub fn get_show_input(&self) -> bool {
        self.model().show_input
    }

    /// Sets a value indicating whether show input.
    pub fn set_show_input(&mut self, value: bool) {
        self.model_mut().show_input = value;
    }

    /// Gets a value indicating whether show error.
    pub fn get_show_error(&self) -> bool {
        self.model().show_error
    }

    /// Sets a value indicating whether show error.
    pub fn set_show_error(&mut self, value: bool) {
        self.model_mut().show_error = value;
    }

    /// Adds an item.
    pub fn add_area(&mut self, area: CellArea) -> Result<(), CellsError> {
        let index = self.index;
        ValidationCollection::add_area_to_validation(self.owner_mut(), index, area)
    }

    /// Removes an item.
    pub fn remove_area(&mut self, area: CellArea) -> Result<(), CellsError> {
        let index = self.index;
        ValidationCollection::remove_area_from_validation(self.owner_mut(), index, area)
    }

    fn normalize_formula(value: Option<String>) -> Option<String> {
        let value = value?;
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return None;
        }
        Some(trimmed.trim_start_matches('=').to_string())
    }

    fn normalize_text(value: Option<String>) -> Option<String> {
        let value = value?;
        if value.is_empty() { None } else { Some(value) }
    }
}
