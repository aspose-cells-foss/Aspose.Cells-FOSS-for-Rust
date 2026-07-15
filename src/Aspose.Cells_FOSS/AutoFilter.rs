use super::*;
use std::marker::PhantomData;

/// Represents auto filter.
pub struct AutoFilter<'a> {
    pub(crate) worksheet: WorksheetPtr,
    pub(crate) _marker: PhantomData<&'a mut Worksheet>,
}

impl<'a> AutoFilter<'a> {
    fn worksheet(&self) -> &Worksheet {
        self.worksheet.as_ref()
    }

    fn worksheet_mut(&mut self) -> &mut Worksheet {
        self.worksheet.as_mut()
    }

    /// Gets the range.
    pub fn range(&self) -> &str {
        self.get_range()
    }

    /// Gets the range.
    pub fn get_range(&self) -> &str {
        &self.worksheet().auto_filter.range
    }

    /// Sets the range.
    pub fn set_range(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        self.worksheet_mut().auto_filter.range = normalize_optional_range(value, "Range")?;
        Ok(())
    }

    /// Gets the filter columns.
    pub fn filter_columns(&mut self) -> FilterColumnCollection<'_> {
        FilterColumnCollection {
            auto_filter: &mut self.worksheet_mut().auto_filter,
        }
    }

    /// Gets the filter columns.
    pub fn get_filter_columns(&mut self) -> FilterColumnCollection<'_> {
        self.filter_columns()
    }

    /// Gets the sort state.
    pub fn sort_state(&mut self) -> AutoFilterSortState<'_> {
        AutoFilterSortState {
            state: &mut self.worksheet_mut().auto_filter.sort_state,
        }
    }

    /// Gets the sort state.
    pub fn get_sort_state(&mut self) -> AutoFilterSortState<'_> {
        self.sort_state()
    }

    /// Clears the current state.
    pub fn clear(&mut self) {
        self.worksheet_mut().auto_filter.clear();
    }
}
