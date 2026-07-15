#![allow(unsafe_code)]

use super::*;
use std::marker::PhantomData;

/// A sparkline group contains sparkline items that share type and settings.
pub struct SparklineGroup<'a> {
    pub(crate) owner: *mut Vec<SparklineGroupData>,
    pub(crate) index: usize,
    pub(crate) _marker: PhantomData<&'a mut Vec<SparklineGroupData>>,
}

impl<'a> SparklineGroup<'a> {
    fn owner(&self) -> &Vec<SparklineGroupData> {
        // SAFETY: The pointer comes from a live worksheet-owned collection.
        unsafe { &*self.owner }
    }

    fn owner_mut(&mut self) -> &mut Vec<SparklineGroupData> {
        // SAFETY: The mutable pointer access is scoped to this facade value.
        unsafe { &mut *self.owner }
    }

    fn model(&self) -> &SparklineGroupData {
        &self.owner()[self.index]
    }

    fn model_mut(&mut self) -> &mut SparklineGroupData {
        let index = self.index;
        &mut self.owner_mut()[index]
    }

    /// Gets the sparkline type.
    pub fn sparkline_type(&self) -> SparklineType {
        self.get_sparkline_type()
    }

    /// Gets the sparkline type.
    pub fn get_sparkline_type(&self) -> SparklineType {
        self.model().sparkline_type.clone()
    }

    /// Sets the sparkline type.
    pub fn set_sparkline_type(&mut self, value: SparklineType) {
        self.model_mut().sparkline_type = value;
    }

    /// Gets the data range for the sparkline group.
    pub fn data_range(&self) -> &str {
        self.get_data_range()
    }

    /// Gets the data range for the sparkline group.
    pub fn get_data_range(&self) -> &str {
        &self.model().data_range
    }

    /// Sets the data range for the sparkline group.
    pub fn set_data_range(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        self.model_mut().data_range = normalize_sparkline_data_range(value.into())?;
        Ok(())
    }

    /// Gets the location range where sparkline cells are placed.
    pub fn location_range(&self) -> &str {
        self.get_location_range()
    }

    /// Gets the location range where sparkline cells are placed.
    pub fn get_location_range(&self) -> &str {
        &self.model().location_range
    }

    /// Sets the location range where sparkline cells are placed.
    pub fn set_location_range(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        self.model_mut().location_range = normalize_sparkline_location_range(value.into())?;
        Ok(())
    }

    /// Removes this sparkline group from its owning worksheet.
    pub fn remove(&mut self) {
        let index = self.index;
        self.owner_mut().remove(index);
    }
}
