#![allow(unsafe_code)]

use super::*;
use std::marker::PhantomData;

/// Represents format condition.
pub struct FormatCondition<'a> {
    pub(crate) owner: *mut Vec<ConditionalFormattingModel>,
    pub(crate) collection_index: usize,
    pub(crate) condition_index: usize,
    pub(crate) _marker: PhantomData<&'a mut Vec<ConditionalFormattingModel>>,
}

impl<'a> FormatCondition<'a> {
    fn owner(&self) -> &Vec<ConditionalFormattingModel> {
        // SAFETY: The pointer comes from a live worksheet-owned collection.
        unsafe { &*self.owner }
    }

    fn owner_mut(&mut self) -> &mut Vec<ConditionalFormattingModel> {
        // SAFETY: The mutable pointer access is scoped to this facade value.
        unsafe { &mut *self.owner }
    }

    fn model(&self) -> &FormatConditionModel {
        &self.owner()[self.collection_index].conditions[self.condition_index]
    }

    fn model_mut(&mut self) -> &mut FormatConditionModel {
        let collection_index = self.collection_index;
        let condition_index = self.condition_index;
        &mut self.owner_mut()[collection_index].conditions[condition_index]
    }

    /// Gets the type.
    pub fn get_type(&self) -> FormatConditionType {
        self.model().condition_type.clone()
    }

    /// Sets the type.
    pub fn set_type(&mut self, value: FormatConditionType) {
        if self.model().condition_type != value {
            self.model_mut().original_expression_type = None;
            self.model_mut().original_text_formula = None;
            self.model_mut().original_fallback_formula = None;
        }
        self.model_mut().condition_type = value;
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
        let formula = FormatConditionCollection::normalize_formula(Some(value.into()));
        if self.model().formula1 != formula {
            self.model_mut().original_expression_type = None;
            self.model_mut().original_text_formula = None;
            self.model_mut().formula1 = formula;
        }
    }

    /// Gets the formula2.
    pub fn get_formula2(&self) -> &str {
        self.model().formula2.as_deref().unwrap_or("")
    }

    /// Sets the formula2.
    pub fn set_formula2(&mut self, value: impl Into<String>) {
        self.model_mut().formula2 =
            FormatConditionCollection::normalize_formula(Some(value.into()));
    }

    /// Gets the formula.
    pub fn get_formula(&self) -> &str {
        self.get_formula1()
    }

    /// Sets the formula.
    pub fn set_formula(&mut self, value: impl Into<String>) {
        self.set_formula1(value);
    }

    /// Gets the time period.
    pub fn get_time_period(&self) -> &str {
        self.model().time_period.as_deref().unwrap_or("")
    }

    /// Sets the time period.
    pub fn set_time_period(&mut self, value: impl Into<String>) {
        let period = FormatConditionCollection::normalize_text(Some(value.into()));
        if self.model().time_period != period {
            // The imported formula describes the old period.
            if self.model().condition_type == FormatConditionType::TimePeriod {
                self.model_mut().formula1 = None;
            }
            self.model_mut().time_period = period;
        }
    }

    /// Gets a value indicating whether duplicate.
    pub fn get_duplicate(&self) -> bool {
        self.model().duplicate
    }

    /// Sets a value indicating whether duplicate.
    pub fn set_duplicate(&mut self, value: bool) {
        if self.model().duplicate != value {
            self.model_mut().original_fallback_formula = None;
        }
        self.model_mut().duplicate = value;
    }

    /// Gets a value indicating whether top.
    pub fn get_top(&self) -> bool {
        self.model().top
    }

    /// Sets a value indicating whether top.
    pub fn set_top(&mut self, value: bool) {
        if self.model().top != value {
            self.model_mut().original_fallback_formula = None;
        }
        self.model_mut().top = value;
    }

    /// Gets a value indicating whether percent.
    pub fn get_percent(&self) -> bool {
        self.model().percent
    }

    /// Sets a value indicating whether percent.
    pub fn set_percent(&mut self, value: bool) {
        if self.model().percent != value {
            self.model_mut().original_fallback_formula = None;
        }
        self.model_mut().percent = value;
    }

    /// Gets the rank.
    pub fn get_rank(&self) -> i32 {
        self.model().rank
    }

    /// Sets the rank.
    pub fn set_rank(&mut self, value: i32) -> Result<(), CellsError> {
        if value < 0 {
            return Err(CellsError::InvalidInput(
                "Conditional formatting rank must be zero or greater.".to_string(),
            ));
        }
        if self.model().rank != value {
            self.model_mut().original_fallback_formula = None;
            self.model_mut().rank = value;
        }
        Ok(())
    }

    /// Gets a value indicating whether above.
    pub fn get_above(&self) -> bool {
        self.model().above
    }

    /// Sets a value indicating whether above.
    pub fn set_above(&mut self, value: bool) {
        self.model_mut().above = value;
    }

    /// Gets the standard deviation.
    pub fn get_standard_deviation(&self) -> i32 {
        self.model().standard_deviation
    }

    /// Sets the standard deviation.
    pub fn set_standard_deviation(&mut self, value: i32) -> Result<(), CellsError> {
        if value < 0 {
            return Err(CellsError::InvalidInput(
                "Conditional formatting standard deviation must be zero or greater.".to_string(),
            ));
        }
        self.model_mut().standard_deviation = value;
        Ok(())
    }

    /// Gets the color scale count.
    pub fn get_color_scale_count(&self) -> i32 {
        self.model().color_scale_count
    }

    /// Sets the color scale count.
    pub fn set_color_scale_count(&mut self, value: i32) -> Result<(), CellsError> {
        if !matches!(value, 2 | 3) {
            return Err(CellsError::InvalidInput(
                "ColorScaleCount must be 2 or 3.".to_string(),
            ));
        }
        self.model_mut().color_scale_count = value;
        Ok(())
    }

    /// Gets the min color.
    pub fn get_min_color(&self) -> &str {
        self.model().min_color.as_deref().unwrap_or("")
    }

    /// Sets the min color.
    pub fn set_min_color(&mut self, value: impl Into<String>) {
        self.model_mut().min_color = FormatConditionCollection::normalize_text(Some(value.into()));
    }

    /// Gets the mid color.
    pub fn get_mid_color(&self) -> &str {
        self.model().mid_color.as_deref().unwrap_or("")
    }

    /// Sets the mid color.
    pub fn set_mid_color(&mut self, value: impl Into<String>) {
        self.model_mut().mid_color = FormatConditionCollection::normalize_text(Some(value.into()));
    }

    /// Gets the max color.
    pub fn get_max_color(&self) -> &str {
        self.model().max_color.as_deref().unwrap_or("")
    }

    /// Sets the max color.
    pub fn set_max_color(&mut self, value: impl Into<String>) {
        self.model_mut().max_color = FormatConditionCollection::normalize_text(Some(value.into()));
    }

    /// Gets the bar color.
    pub fn get_bar_color(&self) -> &str {
        self.model().bar_color.as_deref().unwrap_or("")
    }

    /// Sets the bar color.
    pub fn set_bar_color(&mut self, value: impl Into<String>) {
        self.model_mut().bar_color = FormatConditionCollection::normalize_text(Some(value.into()));
    }

    /// Gets the negative bar color.
    pub fn get_negative_bar_color(&self) -> &str {
        self.model().negative_bar_color.as_deref().unwrap_or("")
    }

    /// Sets the negative bar color.
    pub fn set_negative_bar_color(&mut self, value: impl Into<String>) {
        self.model_mut().negative_bar_color =
            FormatConditionCollection::normalize_text(Some(value.into()));
    }

    /// Gets a value indicating whether show border.
    pub fn get_show_border(&self) -> bool {
        self.model().show_border
    }

    /// Sets a value indicating whether show border.
    pub fn set_show_border(&mut self, value: bool) {
        self.model_mut().show_border = value;
    }

    /// Gets the direction.
    pub fn get_direction(&self) -> &str {
        self.model().direction.as_deref().unwrap_or("")
    }

    /// Sets the direction.
    pub fn set_direction(&mut self, value: impl Into<String>) {
        self.model_mut().direction = FormatConditionCollection::normalize_text(Some(value.into()));
    }

    /// Gets the bar length.
    pub fn get_bar_length(&self) -> &str {
        self.model().bar_length.as_deref().unwrap_or("")
    }

    /// Sets the bar length.
    pub fn set_bar_length(&mut self, value: impl Into<String>) {
        self.model_mut().bar_length = FormatConditionCollection::normalize_text(Some(value.into()));
    }

    /// Gets the icon set type.
    pub fn get_icon_set_type(&self) -> &str {
        self.model().icon_set_type.as_deref().unwrap_or("")
    }

    /// Sets the icon set type.
    pub fn set_icon_set_type(&mut self, value: impl Into<String>) {
        self.model_mut().icon_set_type =
            FormatConditionCollection::normalize_text(Some(value.into()));
    }

    /// Gets a value indicating whether reverse icons.
    pub fn get_reverse_icons(&self) -> bool {
        self.model().reverse_icons
    }

    /// Sets a value indicating whether reverse icons.
    pub fn set_reverse_icons(&mut self, value: bool) {
        self.model_mut().reverse_icons = value;
    }

    /// Gets a value indicating whether show icon only.
    pub fn get_show_icon_only(&self) -> bool {
        self.model().show_icon_only
    }

    /// Sets a value indicating whether show icon only.
    pub fn set_show_icon_only(&mut self, value: bool) {
        self.model_mut().show_icon_only = value;
    }

    /// Gets the priority.
    pub fn get_priority(&self) -> i32 {
        self.model().priority
    }

    /// Sets the priority.
    pub fn set_priority(&mut self, value: i32) -> Result<(), CellsError> {
        if value <= 0 {
            return Err(CellsError::InvalidInput(
                "Conditional formatting priority must be greater than zero.".to_string(),
            ));
        }
        self.model_mut().priority = value;
        Ok(())
    }

    /// Gets a value indicating whether stop if true.
    pub fn get_stop_if_true(&self) -> bool {
        self.model().stop_if_true
    }

    /// Sets a value indicating whether stop if true.
    pub fn set_stop_if_true(&mut self, value: bool) {
        self.model_mut().stop_if_true = value;
    }

    /// Gets the style.
    pub fn style(&self) -> Style {
        self.model().style.clone()
    }

    /// Gets the style.
    pub fn get_style(&self) -> Style {
        self.style()
    }

    /// Sets the style.
    pub fn set_style(&mut self, value: Style) {
        self.model_mut().style = value;
    }

    /// Removes the specified item.
    pub fn remove(&mut self) {
        let collection_index = self.collection_index;
        let condition_index = self.condition_index;
        FormatConditionCollection::remove_condition_internal(
            self.owner_mut(),
            collection_index,
            condition_index,
        );
    }
}
