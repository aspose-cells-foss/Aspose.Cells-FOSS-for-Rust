#![allow(unsafe_code)]

use super::*;
use std::marker::PhantomData;

/// Represents a collection of sparkline groups on a worksheet.
pub struct SparklineGroupCollection<'a> {
    pub(crate) worksheet: *mut Worksheet,
    pub(crate) _marker: PhantomData<&'a mut Worksheet>,
}

impl<'a> SparklineGroupCollection<'a> {
    fn owner(&self) -> &Vec<SparklineGroupData> {
        // SAFETY: The pointer comes from a live worksheet-owned collection.
        unsafe { &(*self.worksheet).sparkline_groups }
    }

    fn owner_mut(&mut self) -> &mut Vec<SparklineGroupData> {
        // SAFETY: The mutable pointer access is scoped to this facade value.
        unsafe { &mut (*self.worksheet).sparkline_groups }
    }

    /// Gets the number of sparkline groups on the worksheet.
    pub fn count(&self) -> usize {
        self.owner().len()
    }

    /// Gets the number of sparkline groups on the worksheet.
    pub fn get_count(&self) -> usize {
        self.count()
    }

    /// Adds a new sparkline group to the worksheet.
    pub fn add(
        &mut self,
        sparkline_type: SparklineType,
        data_range: impl Into<String>,
        location_range: impl Into<String>,
    ) -> Result<i32, CellsError> {
        let index = self.owner().len();
        self.owner_mut().push(SparklineGroupData {
            sparkline_type,
            data_range: normalize_sparkline_data_range(data_range.into())?,
            location_range: normalize_sparkline_location_range(location_range.into())?,
        });
        Ok(index as i32)
    }

    /// Gets the sparkline group at the specified zero-based index.
    pub fn get(&mut self, index: usize) -> Option<SparklineGroup<'_>> {
        if index >= self.owner().len() {
            return None;
        }
        Some(SparklineGroup {
            owner: self.owner_mut() as *mut Vec<SparklineGroupData>,
            index,
            _marker: PhantomData,
        })
    }

    /// Gets the sparkline group at the specified zero-based index.
    pub fn item(&mut self, index: usize) -> Option<SparklineGroup<'_>> {
        self.get(index)
    }

    /// Removes the sparkline group at the specified zero-based index.
    pub fn remove_at(&mut self, index: usize) -> Result<(), CellsError> {
        if index >= self.owner().len() {
            return Err(CellsError::IndexOutOfRange(
                "Sparkline group index was out of range.".to_string(),
            ));
        }
        self.owner_mut().remove(index);
        Ok(())
    }
}
