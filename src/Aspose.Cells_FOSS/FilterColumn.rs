use super::*;

/// Represents filter column.
pub struct FilterColumn<'a> {
    pub(crate) owner: &'a mut Vec<FilterColumnData>,
    pub(crate) index: usize,
}

impl<'a> FilterColumn<'a> {
    fn model(&self) -> &FilterColumnData {
        &self.owner[self.index]
    }
    fn model_mut(&mut self) -> &mut FilterColumnData {
        &mut self.owner[self.index]
    }

    /// Gets the column index.
    pub fn column_index(&self) -> u32 {
        self.get_column_index()
    }
    /// Gets the column index.
    pub fn get_column_index(&self) -> u32 {
        self.model().column_index
    }
    /// Gets a value indicating whether hidden button.
    pub fn hidden_button(&self) -> bool {
        self.get_hidden_button()
    }
    /// Gets a value indicating whether hidden button.
    pub fn get_hidden_button(&self) -> bool {
        self.model().hidden_button
    }
    /// Sets a value indicating whether hidden button.
    pub fn set_hidden_button(&mut self, value: bool) {
        self.model_mut().hidden_button = value;
        self.model_mut().suppress_button = false;
    }

    /// Gets the filters.
    pub fn filters(&mut self) -> FilterValueCollection<'_> {
        FilterValueCollection {
            column: self.model_mut(),
        }
    }
    /// Gets the filters.
    pub fn get_filters(&mut self) -> FilterValueCollection<'_> {
        self.filters()
    }

    /// Gets the custom filters.
    pub fn custom_filters(&mut self) -> AutoFilterCustomFilterCollection<'_> {
        AutoFilterCustomFilterCollection {
            column: self.model_mut(),
        }
    }
    /// Gets the custom filters.
    pub fn get_custom_filters(&mut self) -> AutoFilterCustomFilterCollection<'_> {
        self.custom_filters()
    }

    /// Gets the color filter.
    pub fn color_filter(&mut self) -> AutoFilterColorFilter<'_> {
        AutoFilterColorFilter {
            model: &mut self.model_mut().color_filter,
        }
    }
    /// Gets the color filter.
    pub fn get_color_filter(&mut self) -> AutoFilterColorFilter<'_> {
        self.color_filter()
    }

    /// Gets the dynamic filter.
    pub fn dynamic_filter(&mut self) -> AutoFilterDynamicFilter<'_> {
        AutoFilterDynamicFilter {
            model: &mut self.model_mut().dynamic_filter,
        }
    }
    /// Gets the dynamic filter.
    pub fn get_dynamic_filter(&mut self) -> AutoFilterDynamicFilter<'_> {
        self.dynamic_filter()
    }

    /// Gets the top10.
    pub fn top10(&mut self) -> AutoFilterTop10<'_> {
        AutoFilterTop10 {
            model: &mut self.model_mut().top10,
        }
    }
    /// Gets the top10.
    pub fn get_top10(&mut self) -> AutoFilterTop10<'_> {
        self.top10()
    }

    /// Clears the current state.
    pub fn clear(&mut self) {
        self.owner[self.index] = FilterColumnData {
            column_index: self.owner[self.index].column_index,
            ..Default::default()
        };
    }
}
