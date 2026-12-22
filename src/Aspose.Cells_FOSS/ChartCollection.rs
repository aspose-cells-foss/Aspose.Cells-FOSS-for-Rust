#![allow(unsafe_code)]

use super::*;
use std::marker::PhantomData;

/// Represents collection of charts on a worksheet.
pub struct ChartCollection<'a> {
    pub(crate) worksheet: *mut Worksheet,
    pub(crate) _marker: PhantomData<&'a mut Worksheet>,
}

impl<'a> ChartCollection<'a> {
    fn owner(&self) -> &Vec<ChartData> {
        // SAFETY: The pointer comes from a live worksheet-owned collection.
        unsafe { &(*self.worksheet).charts }
    }

    fn owner_mut(&mut self) -> &mut Vec<ChartData> {
        // SAFETY: The mutable pointer access is scoped to this facade value.
        unsafe { &mut (*self.worksheet).charts }
    }

    /// Gets the number of charts on the worksheet.
    pub fn count(&self) -> usize {
        self.owner().len()
    }

    /// Gets the number of charts on the worksheet.
    pub fn get_count(&self) -> i32 {
        self.count() as i32
    }

    fn validate_add_request(
        chart_type: &ChartType,
        upper_left_row: i32,
        upper_left_column: i32,
        lower_right_row: i32,
        lower_right_column: i32,
    ) -> Result<(), CellsError> {
        if upper_left_row < 0 {
            return Err(CellsError::InvalidInput(
                "Chart upper-left row must be non-negative.".to_string(),
            ));
        }
        if upper_left_column < 0 {
            return Err(CellsError::InvalidInput(
                "Chart upper-left column must be non-negative.".to_string(),
            ));
        }
        if lower_right_row < upper_left_row {
            return Err(CellsError::InvalidInput(
                "Chart lower-right row must be >= upper-left row.".to_string(),
            ));
        }
        if lower_right_column < upper_left_column {
            return Err(CellsError::InvalidInput(
                "Chart lower-right column must be >= upper-left column.".to_string(),
            ));
        }
        if matches!(chart_type, ChartType::Unknown) {
            return Err(CellsError::InvalidInput(
                "Unsupported chart type for live API.".to_string(),
            ));
        }
        Ok(())
    }

    /// Adds a new chart of the specified type to the worksheet.
    ///
    /// `data_range` should be a worksheet-qualified range formula such as
    /// `"Sheet1!$B$1:$B$5"`.
    pub fn add(
        &mut self,
        chart_type: ChartType,
        data_range: String,
        upper_left_row: i32,
        upper_left_column: i32,
        lower_right_row: i32,
        lower_right_column: i32,
    ) -> Result<i32, CellsError> {
        Self::validate_add_request(
            &chart_type,
            upper_left_row,
            upper_left_column,
            lower_right_row,
            lower_right_column,
        )?;

        let index = self.owner().len();
        // Imported drawings can also contain picture and extension relationships.
        // SAFETY: The collection borrows its live owning worksheet.
        let worksheet = unsafe { &*self.worksheet };
        let original_relationships = worksheet
            .original_drawing_relationships_xml
            .as_deref()
            .map(parse_relationship_records)
            .transpose()?
            .unwrap_or_default();
        let mut number = index + 1;
        let (name, drawing_relationship_id) = loop {
            let name = format!("Chart {number}");
            let id = format!("rIdChart{number}");
            if !self
                .owner()
                .iter()
                .any(|chart| chart.name == name || chart.drawing_relationship_id == id)
                && !original_relationships
                    .iter()
                    .any(|relationship| relationship.id == id)
            {
                break (name, id);
            }
            number += 1;
        };
        let built_chart = build_chart_package(
            // SAFETY: `worksheet` points to the live owning worksheet for this collection.
            unsafe { &*self.worksheet },
            &chart_type,
            &data_range,
            &name,
        )?;
        self.owner_mut().push(ChartData {
            chart_type,
            data_range,
            upper_left_row: upper_left_row as u32,
            upper_left_column: upper_left_column as u32,
            lower_right_row: lower_right_row as u32,
            lower_right_column: lower_right_column as u32,
            name,
            raw_xml: built_chart.raw_xml,
            relationship_type:
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart"
                    .to_string(),
            drawing_relationship_id,
            target_path: String::new(),
            content_type: "application/vnd.openxmlformats-officedocument.drawingml.chart+xml"
                .to_string(),
            drawing_anchor_xml: None,
            relationships_xml: None,
            related_parts: built_chart.related_parts,
        });
        // SAFETY: The collection exclusively borrows its live owning worksheet.
        unsafe {
            (*self.worksheet).charts_modified = true;
        }
        Ok(index as i32)
    }

    /// Gets the chart at the specified zero-based index.
    pub fn get(&mut self, index: usize) -> Option<Chart<'_>> {
        if index >= self.owner().len() {
            return None;
        }
        Some(Chart {
            owner: self.owner_mut() as *mut Vec<ChartData>,
            index,
            _marker: PhantomData,
        })
    }

    /// Gets the chart at the specified zero-based index.
    pub fn item(&mut self, index: usize) -> Option<Chart<'_>> {
        self.get(index)
    }

    /// Removes the chart at the specified zero-based index.
    pub fn remove_at(&mut self, index: usize) -> Result<(), CellsError> {
        if index >= self.owner().len() {
            return Err(CellsError::IndexOutOfRange(
                "Chart index was out of range.".to_string(),
            ));
        }
        self.owner_mut().remove(index);
        // SAFETY: The collection exclusively borrows its live owning worksheet.
        unsafe {
            (*self.worksheet).charts_modified = true;
        }
        Ok(())
    }
}
