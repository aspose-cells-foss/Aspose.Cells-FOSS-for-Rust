#![allow(unsafe_code)]

use super::*;
use std::marker::PhantomData;

/// Represents a chart embedded in a worksheet.
///
/// Charts can be created programmatically or loaded from existing XLSX files.
/// Some modern Excel chart types are supported only when loaded from existing
/// files and cannot be created through [`ChartCollection::add`].
pub struct Chart<'a> {
    pub(crate) owner: *mut Vec<ChartData>,
    pub(crate) index: usize,
    pub(crate) _marker: PhantomData<&'a mut Vec<ChartData>>,
}

impl<'a> Chart<'a> {
    fn owner(&self) -> &Vec<ChartData> {
        // SAFETY: The pointer comes from a live worksheet-owned collection.
        unsafe { &*self.owner }
    }

    fn owner_mut(&mut self) -> &mut Vec<ChartData> {
        // SAFETY: The mutable pointer access is scoped to this facade value.
        unsafe { &mut *self.owner }
    }

    fn model(&self) -> &ChartData {
        &self.owner()[self.index]
    }

    fn model_mut(&mut self) -> &mut ChartData {
        let index = self.index;
        &mut self.owner_mut()[index]
    }

    /// Gets the chart display name.
    pub fn name(&self) -> &str {
        self.get_name()
    }

    /// Gets the chart display name.
    pub fn get_name(&self) -> &str {
        &self.model().name
    }

    /// Sets the chart display name.
    pub fn set_name(&mut self, value: impl Into<String>) {
        let value = value.into();
        self.model_mut().name = value.clone();
        if self.model().relationship_type
            == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart"
        {
            let updated_xml = update_chart_title_xml(&self.model().raw_xml, &value);
            self.model_mut().raw_xml = updated_xml;
        }
    }

    /// Gets the chart type.
    pub fn chart_type(&self) -> ChartType {
        self.get_chart_type()
    }

    /// Gets the chart type.
    pub fn get_chart_type(&self) -> ChartType {
        self.model().chart_type.clone()
    }

    /// Gets the chart data range formula.
    pub fn data_range(&self) -> &str {
        self.get_data_range()
    }

    /// Gets the chart data range formula.
    pub fn get_data_range(&self) -> &str {
        &self.model().data_range
    }

    /// Gets the zero-based upper-left row of the chart anchor.
    pub fn upper_left_row(&self) -> i32 {
        self.get_upper_left_row()
    }

    /// Gets the zero-based upper-left row of the chart anchor.
    pub fn get_upper_left_row(&self) -> i32 {
        self.model().upper_left_row as i32
    }

    /// Gets the zero-based upper-left column of the chart anchor.
    pub fn upper_left_column(&self) -> i32 {
        self.get_upper_left_column()
    }

    /// Gets the zero-based upper-left column of the chart anchor.
    pub fn get_upper_left_column(&self) -> i32 {
        self.model().upper_left_column as i32
    }

    /// Gets the zero-based lower-right row of the chart anchor.
    pub fn lower_right_row(&self) -> i32 {
        self.get_lower_right_row()
    }

    /// Gets the zero-based lower-right row of the chart anchor.
    pub fn get_lower_right_row(&self) -> i32 {
        self.model().lower_right_row as i32
    }

    /// Gets the zero-based lower-right column of the chart anchor.
    pub fn lower_right_column(&self) -> i32 {
        self.get_lower_right_column()
    }

    /// Gets the zero-based lower-right column of the chart anchor.
    pub fn get_lower_right_column(&self) -> i32 {
        self.model().lower_right_column as i32
    }

    /// Gets the width extent in EMU.
    pub fn get_extent_cx(&self) -> i64 {
        609_600
    }

    /// Gets the height extent in EMU.
    pub fn get_extent_cy(&self) -> i64 {
        190_500
    }

    /// Deletes the chart from its owning worksheet.
    pub fn delete(&mut self) {
        let index = self.index;
        self.owner_mut().remove(index);
    }
}
