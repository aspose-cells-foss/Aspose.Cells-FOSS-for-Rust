use super::*;

#[derive(Debug, Clone, PartialEq, Default)]
/// Represents workbook view.
pub struct WorkbookView {
    pub(crate) x_window: Option<i32>,
    pub(crate) y_window: Option<i32>,
    pub(crate) window_width: Option<u32>,
    pub(crate) window_height: Option<u32>,
    pub(crate) active_tab: usize,
    pub(crate) first_sheet: Option<usize>,
    pub(crate) show_horizontal_scroll: Option<bool>,
    pub(crate) show_vertical_scroll: Option<bool>,
    pub(crate) show_sheet_tabs: Option<bool>,
    pub(crate) tab_ratio: Option<u16>,
    pub(crate) visibility: String,
    pub(crate) minimized: bool,
    pub(crate) auto_filter_date_grouping: Option<bool>,
    // The public view settings apply to the first workbook window.
    pub(crate) additional_views_xml: String,
}

impl WorkbookView {
    /// Gets the x window.
    pub fn x_window(&self) -> i32 {
        self.get_x_window()
    }

    /// Gets the x window.
    pub fn get_x_window(&self) -> i32 {
        self.x_window.unwrap_or(0)
    }

    /// Sets the x window.
    pub fn set_x_window(&mut self, value: i32) {
        self.x_window = Some(value);
    }

    /// Gets the y window.
    pub fn y_window(&self) -> i32 {
        self.get_y_window()
    }

    /// Gets the y window.
    pub fn get_y_window(&self) -> i32 {
        self.y_window.unwrap_or(0)
    }

    /// Sets the y window.
    pub fn set_y_window(&mut self, value: i32) {
        self.y_window = Some(value);
    }

    /// Gets the window width.
    pub fn window_width(&self) -> u32 {
        self.get_window_width()
    }

    /// Gets the window width.
    pub fn get_window_width(&self) -> u32 {
        self.window_width.unwrap_or(0)
    }

    /// Sets the window width.
    pub fn set_window_width(&mut self, value: u32) {
        self.window_width = Some(value);
    }

    /// Gets the window height.
    pub fn window_height(&self) -> u32 {
        self.get_window_height()
    }

    /// Gets the window height.
    pub fn get_window_height(&self) -> u32 {
        self.window_height.unwrap_or(0)
    }

    /// Sets the window height.
    pub fn set_window_height(&mut self, value: u32) {
        self.window_height = Some(value);
    }

    /// Gets the active tab.
    pub fn active_tab(&self) -> usize {
        self.get_active_tab()
    }

    /// Gets the active tab.
    pub fn get_active_tab(&self) -> usize {
        self.active_tab
    }

    /// Sets the active tab.
    pub fn set_active_tab(&mut self, value: usize) {
        self.active_tab = value;
    }

    /// Gets the first sheet.
    pub fn first_sheet(&self) -> usize {
        self.get_first_sheet()
    }

    /// Gets the first sheet.
    pub fn get_first_sheet(&self) -> usize {
        self.first_sheet.unwrap_or(0)
    }

    /// Sets the first sheet.
    pub fn set_first_sheet(&mut self, value: usize) {
        self.first_sheet = Some(value);
    }

    /// Gets a value indicating whether show horizontal scroll.
    pub fn show_horizontal_scroll(&self) -> bool {
        self.get_show_horizontal_scroll()
    }

    /// Gets a value indicating whether show horizontal scroll.
    pub fn get_show_horizontal_scroll(&self) -> bool {
        self.show_horizontal_scroll.unwrap_or(true)
    }

    /// Sets a value indicating whether show horizontal scroll.
    pub fn set_show_horizontal_scroll(&mut self, value: bool) {
        self.show_horizontal_scroll = Some(value);
    }

    /// Gets a value indicating whether show vertical scroll.
    pub fn show_vertical_scroll(&self) -> bool {
        self.get_show_vertical_scroll()
    }

    /// Gets a value indicating whether show vertical scroll.
    pub fn get_show_vertical_scroll(&self) -> bool {
        self.show_vertical_scroll.unwrap_or(true)
    }

    /// Sets a value indicating whether show vertical scroll.
    pub fn set_show_vertical_scroll(&mut self, value: bool) {
        self.show_vertical_scroll = Some(value);
    }

    /// Gets a value indicating whether show sheet tabs.
    pub fn show_sheet_tabs(&self) -> bool {
        self.get_show_sheet_tabs()
    }

    /// Gets a value indicating whether show sheet tabs.
    pub fn get_show_sheet_tabs(&self) -> bool {
        self.show_sheet_tabs.unwrap_or(true)
    }

    /// Sets a value indicating whether show sheet tabs.
    pub fn set_show_sheet_tabs(&mut self, value: bool) {
        self.show_sheet_tabs = Some(value);
    }

    /// Gets the tab ratio.
    pub fn tab_ratio(&self) -> u16 {
        self.get_tab_ratio()
    }

    /// Gets the tab ratio.
    pub fn get_tab_ratio(&self) -> u16 {
        self.tab_ratio.unwrap_or(600)
    }

    /// Sets the tab ratio.
    pub fn set_tab_ratio(&mut self, value: u16) -> Result<(), CellsError> {
        if value > 1000 {
            return Err(CellsError::InvalidInput(
                "TabRatio must be between 0 and 1000.".to_string(),
            ));
        }
        self.tab_ratio = Some(value);
        Ok(())
    }

    /// Gets the visibility.
    pub fn visibility(&self) -> &str {
        self.get_visibility()
    }

    /// Gets the visibility.
    pub fn get_visibility(&self) -> &str {
        if self.visibility.is_empty() {
            "visible"
        } else {
            &self.visibility
        }
    }

    /// Sets the visibility.
    pub fn set_visibility(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        self.visibility = normalize_visibility(value)?;
        Ok(())
    }

    /// Gets a value indicating whether minimized.
    pub fn minimized(&self) -> bool {
        self.get_minimized()
    }

    /// Gets a value indicating whether minimized.
    pub fn get_minimized(&self) -> bool {
        self.minimized
    }

    /// Sets a value indicating whether minimized.
    pub fn set_minimized(&mut self, value: bool) {
        self.minimized = value;
    }

    /// Gets a value indicating whether auto filter date grouping.
    pub fn auto_filter_date_grouping(&self) -> bool {
        self.get_auto_filter_date_grouping()
    }

    /// Gets a value indicating whether auto filter date grouping.
    pub fn get_auto_filter_date_grouping(&self) -> bool {
        self.auto_filter_date_grouping.unwrap_or(true)
    }

    /// Sets a value indicating whether auto filter date grouping.
    pub fn set_auto_filter_date_grouping(&mut self, value: bool) {
        self.auto_filter_date_grouping = Some(value);
    }

    pub(crate) fn is_default(&self) -> bool {
        self == &Self::default()
    }
}
