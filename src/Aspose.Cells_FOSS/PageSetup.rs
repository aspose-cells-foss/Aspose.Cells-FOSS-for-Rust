use super::*;

#[derive(Debug, Clone, PartialEq, Default)]
/// Represents worksheet print and page-layout settings.
pub struct PageSetup {
    pub(crate) model: PageSetupModel,
    pub(crate) explicit_margins: bool,
    pub(crate) original_print_area_formula: Option<String>,
    pub(crate) original_print_titles_formula: Option<String>,
}

impl PageSetup {
    const CENTIMETERS_PER_INCH: f64 = 2.54;

    /// Initializes a new instance.
    pub fn new() -> Self {
        Self::default()
    }

    /// Gets the paper size.
    pub fn paper_size(&self) -> PaperSizeType {
        self.get_paper_size()
    }

    /// Gets the paper size.
    pub fn get_paper_size(&self) -> PaperSizeType {
        PaperSizeType::from_raw(self.model.paper_size)
    }

    /// Sets the paper size.
    pub fn set_paper_size(&mut self, value: PaperSizeType) {
        self.model.paper_size = value.to_raw();
    }

    /// Gets the page orientation.
    pub fn orientation(&self) -> PageOrientationType {
        self.get_orientation()
    }

    /// Gets the page orientation.
    pub fn get_orientation(&self) -> PageOrientationType {
        PageOrientationType::from(self.model.orientation)
    }

    /// Sets the page orientation.
    pub fn set_orientation(&mut self, value: PageOrientationType) {
        self.model.orientation = value.into();
    }

    /// Gets the first printed page number.
    pub fn first_page_number(&self) -> Option<i32> {
        self.get_first_page_number()
    }

    /// Gets the first printed page number.
    pub fn get_first_page_number(&self) -> Option<i32> {
        self.model.first_page_number
    }

    /// Sets the first printed page number.
    pub fn set_first_page_number(&mut self, value: Option<i32>) -> Result<(), CellsError> {
        if value.is_some_and(|v| v <= 0) {
            return Err(CellsError::InvalidInput(
                "FirstPageNumber must be positive.".to_string(),
            ));
        }
        self.model.first_page_number = value;
        self.model.use_first_page_number = value.map(|_| true);
        Ok(())
    }

    /// Gets the print scaling percentage.
    pub fn scale(&self) -> Option<i32> {
        self.get_scale()
    }

    /// Gets the print scaling percentage.
    pub fn get_scale(&self) -> Option<i32> {
        self.model.scale
    }

    /// Sets the print scaling percentage.
    pub fn set_scale(&mut self, value: Option<i32>) -> Result<(), CellsError> {
        if !value.is_none_or(|v| (10..=400).contains(&v)) {
            return Err(CellsError::InvalidInput(
                "Scale must be between 10 and 400.".to_string(),
            ));
        }
        self.model.scale = value;
        if value.is_some() && self.model.fit_to_page == Some(true) {
            self.model.fit_to_page = Some(false);
        }
        Ok(())
    }

    /// Gets the number of pages wide to fit when printing.
    pub fn fit_to_pages_wide(&self) -> Option<i32> {
        self.get_fit_to_pages_wide()
    }

    /// Gets the number of pages wide to fit when printing.
    pub fn get_fit_to_pages_wide(&self) -> Option<i32> {
        self.model.fit_to_width
    }

    /// Sets the number of pages wide to fit when printing.
    pub fn set_fit_to_pages_wide(&mut self, value: Option<i32>) -> Result<(), CellsError> {
        if value.is_some_and(|v| v < 0) {
            return Err(CellsError::InvalidInput(
                "FitToPagesWide must be zero or greater.".to_string(),
            ));
        }
        self.model.fit_to_width = value;
        self.update_fit_mode(value);
        Ok(())
    }

    /// Gets the number of pages tall to fit when printing.
    pub fn fit_to_pages_tall(&self) -> Option<i32> {
        self.get_fit_to_pages_tall()
    }

    /// Gets the number of pages tall to fit when printing.
    pub fn get_fit_to_pages_tall(&self) -> Option<i32> {
        self.model.fit_to_height
    }

    /// Sets the number of pages tall to fit when printing.
    pub fn set_fit_to_pages_tall(&mut self, value: Option<i32>) -> Result<(), CellsError> {
        if value.is_some_and(|v| v < 0) {
            return Err(CellsError::InvalidInput(
                "FitToPagesTall must be zero or greater.".to_string(),
            ));
        }
        self.model.fit_to_height = value;
        self.update_fit_mode(value);
        Ok(())
    }

    fn update_fit_mode(&mut self, value: Option<i32>) {
        if value.is_some() {
            self.model.fit_to_page = Some(true);
        } else if self.model.fit_to_width.is_none() && self.model.fit_to_height.is_none() {
            self.model.fit_to_page = None;
        }
    }

    /// Gets the print area reference.
    pub fn print_area(&self) -> &str {
        self.get_print_area()
    }

    /// Gets the print area reference.
    pub fn get_print_area(&self) -> &str {
        self.model.print_area.as_deref().unwrap_or("")
    }

    /// Sets the print area reference.
    pub fn set_print_area(&mut self, value: impl Into<String>) {
        self.original_print_area_formula = None;
        self.model.print_area = Self::normalize_text(value.into());
    }

    /// Gets the repeating title rows reference.
    pub fn print_title_rows(&self) -> &str {
        self.get_print_title_rows()
    }

    /// Gets the repeating title rows reference.
    pub fn get_print_title_rows(&self) -> &str {
        self.model.print_title_rows.as_deref().unwrap_or("")
    }

    /// Sets the repeating title rows reference.
    pub fn set_print_title_rows(&mut self, value: impl Into<String>) {
        self.original_print_titles_formula = None;
        self.model.print_title_rows = Self::normalize_text(value.into());
    }

    /// Gets the repeating title columns reference.
    pub fn print_title_columns(&self) -> &str {
        self.get_print_title_columns()
    }

    /// Gets the repeating title columns reference.
    pub fn get_print_title_columns(&self) -> &str {
        self.model.print_title_columns.as_deref().unwrap_or("")
    }

    /// Sets the repeating title columns reference.
    pub fn set_print_title_columns(&mut self, value: impl Into<String>) {
        self.original_print_titles_formula = None;
        self.model.print_title_columns = Self::normalize_text(value.into());
    }

    /// Gets the left margin in centimeters.
    pub fn left_margin(&self) -> f64 {
        self.get_left_margin()
    }

    /// Gets the left margin in centimeters.
    pub fn get_left_margin(&self) -> f64 {
        Self::to_centimeters(self.model.margins.left)
    }

    /// Sets the left margin in centimeters.
    pub fn set_left_margin(&mut self, value: f64) -> Result<(), CellsError> {
        self.model.margins.left = Self::validate_margin(Self::to_inches(value), "LeftMargin")?;
        Ok(())
    }

    /// Gets the right margin in centimeters.
    pub fn right_margin(&self) -> f64 {
        self.get_right_margin()
    }

    /// Gets the right margin in centimeters.
    pub fn get_right_margin(&self) -> f64 {
        Self::to_centimeters(self.model.margins.right)
    }

    /// Sets the right margin in centimeters.
    pub fn set_right_margin(&mut self, value: f64) -> Result<(), CellsError> {
        self.model.margins.right = Self::validate_margin(Self::to_inches(value), "RightMargin")?;
        Ok(())
    }

    /// Gets the top margin in centimeters.
    pub fn top_margin(&self) -> f64 {
        self.get_top_margin()
    }

    /// Gets the top margin in centimeters.
    pub fn get_top_margin(&self) -> f64 {
        Self::to_centimeters(self.model.margins.top)
    }

    /// Sets the top margin in centimeters.
    pub fn set_top_margin(&mut self, value: f64) -> Result<(), CellsError> {
        self.model.margins.top = Self::validate_margin(Self::to_inches(value), "TopMargin")?;
        Ok(())
    }

    /// Gets the bottom margin in centimeters.
    pub fn bottom_margin(&self) -> f64 {
        self.get_bottom_margin()
    }

    /// Gets the bottom margin in centimeters.
    pub fn get_bottom_margin(&self) -> f64 {
        Self::to_centimeters(self.model.margins.bottom)
    }

    /// Sets the bottom margin in centimeters.
    pub fn set_bottom_margin(&mut self, value: f64) -> Result<(), CellsError> {
        self.model.margins.bottom = Self::validate_margin(Self::to_inches(value), "BottomMargin")?;
        Ok(())
    }

    /// Gets the header margin in centimeters.
    pub fn header_margin(&self) -> f64 {
        self.get_header_margin()
    }

    /// Gets the header margin in centimeters.
    pub fn get_header_margin(&self) -> f64 {
        Self::to_centimeters(self.model.margins.header)
    }

    /// Sets the header margin in centimeters.
    pub fn set_header_margin(&mut self, value: f64) -> Result<(), CellsError> {
        self.model.margins.header = Self::validate_margin(Self::to_inches(value), "HeaderMargin")?;
        Ok(())
    }

    /// Gets the footer margin in centimeters.
    pub fn footer_margin(&self) -> f64 {
        self.get_footer_margin()
    }

    /// Gets the footer margin in centimeters.
    pub fn get_footer_margin(&self) -> f64 {
        Self::to_centimeters(self.model.margins.footer)
    }

    /// Sets the footer margin in centimeters.
    pub fn set_footer_margin(&mut self, value: f64) -> Result<(), CellsError> {
        self.model.margins.footer = Self::validate_margin(Self::to_inches(value), "FooterMargin")?;
        Ok(())
    }

    /// Gets the left margin in inches.
    pub fn left_margin_inch(&self) -> f64 {
        self.get_left_margin_inch()
    }

    /// Gets the left margin in inches.
    pub fn get_left_margin_inch(&self) -> f64 {
        self.model.margins.left
    }

    /// Sets the left margin in inches.
    pub fn set_left_margin_inch(&mut self, value: f64) -> Result<(), CellsError> {
        self.model.margins.left = Self::validate_margin(value, "LeftMarginInch")?;
        Ok(())
    }

    /// Gets the right margin in inches.
    pub fn right_margin_inch(&self) -> f64 {
        self.get_right_margin_inch()
    }

    /// Gets the right margin in inches.
    pub fn get_right_margin_inch(&self) -> f64 {
        self.model.margins.right
    }

    /// Sets the right margin in inches.
    pub fn set_right_margin_inch(&mut self, value: f64) -> Result<(), CellsError> {
        self.model.margins.right = Self::validate_margin(value, "RightMarginInch")?;
        Ok(())
    }

    /// Gets the top margin in inches.
    pub fn top_margin_inch(&self) -> f64 {
        self.get_top_margin_inch()
    }

    /// Gets the top margin in inches.
    pub fn get_top_margin_inch(&self) -> f64 {
        self.model.margins.top
    }

    /// Sets the top margin in inches.
    pub fn set_top_margin_inch(&mut self, value: f64) -> Result<(), CellsError> {
        self.model.margins.top = Self::validate_margin(value, "TopMarginInch")?;
        Ok(())
    }

    /// Gets the bottom margin in inches.
    pub fn bottom_margin_inch(&self) -> f64 {
        self.get_bottom_margin_inch()
    }

    /// Gets the bottom margin in inches.
    pub fn get_bottom_margin_inch(&self) -> f64 {
        self.model.margins.bottom
    }

    /// Sets the bottom margin in inches.
    pub fn set_bottom_margin_inch(&mut self, value: f64) -> Result<(), CellsError> {
        self.model.margins.bottom = Self::validate_margin(value, "BottomMarginInch")?;
        Ok(())
    }

    /// Gets the header margin in inches.
    pub fn header_margin_inch(&self) -> f64 {
        self.get_header_margin_inch()
    }

    /// Gets the header margin in inches.
    pub fn get_header_margin_inch(&self) -> f64 {
        self.model.margins.header
    }

    /// Sets the header margin in inches.
    pub fn set_header_margin_inch(&mut self, value: f64) -> Result<(), CellsError> {
        self.model.margins.header = Self::validate_margin(value, "HeaderMarginInch")?;
        Ok(())
    }

    /// Gets the footer margin in inches.
    pub fn footer_margin_inch(&self) -> f64 {
        self.get_footer_margin_inch()
    }

    /// Gets the footer margin in inches.
    pub fn get_footer_margin_inch(&self) -> f64 {
        self.model.margins.footer
    }

    /// Sets the footer margin in inches.
    pub fn set_footer_margin_inch(&mut self, value: f64) -> Result<(), CellsError> {
        self.model.margins.footer = Self::validate_margin(value, "FooterMarginInch")?;
        Ok(())
    }

    /// Gets the left header text.
    pub fn left_header(&self) -> &str {
        self.get_left_header()
    }

    /// Gets the left header text.
    pub fn get_left_header(&self) -> &str {
        self.model
            .header_footer
            .left_header
            .as_deref()
            .unwrap_or("")
    }

    /// Sets the left header text.
    pub fn set_left_header(&mut self, value: impl Into<String>) {
        self.model.header_footer.left_header = Self::normalize_text(value.into());
    }

    /// Gets the center header text.
    pub fn center_header(&self) -> &str {
        self.get_center_header()
    }

    /// Gets the center header text.
    pub fn get_center_header(&self) -> &str {
        self.model
            .header_footer
            .center_header
            .as_deref()
            .unwrap_or("")
    }

    /// Sets the center header text.
    pub fn set_center_header(&mut self, value: impl Into<String>) {
        self.model.header_footer.center_header = Self::normalize_text(value.into());
    }

    /// Gets the right header text.
    pub fn right_header(&self) -> &str {
        self.get_right_header()
    }

    /// Gets the right header text.
    pub fn get_right_header(&self) -> &str {
        self.model
            .header_footer
            .right_header
            .as_deref()
            .unwrap_or("")
    }

    /// Sets the right header text.
    pub fn set_right_header(&mut self, value: impl Into<String>) {
        self.model.header_footer.right_header = Self::normalize_text(value.into());
    }

    /// Gets the left footer text.
    pub fn left_footer(&self) -> &str {
        self.get_left_footer()
    }

    /// Gets the left footer text.
    pub fn get_left_footer(&self) -> &str {
        self.model
            .header_footer
            .left_footer
            .as_deref()
            .unwrap_or("")
    }

    /// Sets the left footer text.
    pub fn set_left_footer(&mut self, value: impl Into<String>) {
        self.model.header_footer.left_footer = Self::normalize_text(value.into());
    }

    /// Gets the center footer text.
    pub fn center_footer(&self) -> &str {
        self.get_center_footer()
    }

    /// Gets the center footer text.
    pub fn get_center_footer(&self) -> &str {
        self.model
            .header_footer
            .center_footer
            .as_deref()
            .unwrap_or("")
    }

    /// Sets the center footer text.
    pub fn set_center_footer(&mut self, value: impl Into<String>) {
        self.model.header_footer.center_footer = Self::normalize_text(value.into());
    }

    /// Gets the right footer text.
    pub fn right_footer(&self) -> &str {
        self.get_right_footer()
    }

    /// Gets the right footer text.
    pub fn get_right_footer(&self) -> &str {
        self.model
            .header_footer
            .right_footer
            .as_deref()
            .unwrap_or("")
    }

    /// Sets the right footer text.
    pub fn set_right_footer(&mut self, value: impl Into<String>) {
        self.model.header_footer.right_footer = Self::normalize_text(value.into());
    }

    /// Gets whether gridlines are printed.
    pub fn print_gridlines(&self) -> bool {
        self.get_print_gridlines()
    }

    /// Gets whether gridlines are printed.
    pub fn get_print_gridlines(&self) -> bool {
        self.model.print_options.grid_lines
    }

    /// Sets whether gridlines are printed.
    pub fn set_print_gridlines(&mut self, value: bool) {
        self.model.print_options.grid_lines = value;
        self.model.print_options.grid_lines_set = value.then_some(true);
    }

    /// Gets whether row and column headings are printed.
    pub fn print_headings(&self) -> bool {
        self.get_print_headings()
    }

    /// Gets whether row and column headings are printed.
    pub fn get_print_headings(&self) -> bool {
        self.model.print_options.headings
    }

    /// Sets whether row and column headings are printed.
    pub fn set_print_headings(&mut self, value: bool) {
        self.model.print_options.headings = value;
    }

    /// Gets whether content is centered horizontally on the page.
    pub fn center_horizontally(&self) -> bool {
        self.get_center_horizontally()
    }

    /// Gets whether content is centered horizontally on the page.
    pub fn get_center_horizontally(&self) -> bool {
        self.model.print_options.horizontal_centered
    }

    /// Sets whether content is centered horizontally on the page.
    pub fn set_center_horizontally(&mut self, value: bool) {
        self.model.print_options.horizontal_centered = value;
    }

    /// Gets whether content is centered vertically on the page.
    pub fn center_vertically(&self) -> bool {
        self.get_center_vertically()
    }

    /// Gets whether content is centered vertically on the page.
    pub fn get_center_vertically(&self) -> bool {
        self.model.print_options.vertical_centered
    }

    /// Sets whether content is centered vertically on the page.
    pub fn set_center_vertically(&mut self, value: bool) {
        self.model.print_options.vertical_centered = value;
    }

    /// Gets the horizontal page breaks as sorted zero-based row indexes.
    pub fn horizontal_page_breaks(&self) -> Vec<i32> {
        self.get_horizontal_page_breaks()
    }

    /// Gets the horizontal page breaks as sorted zero-based row indexes.
    pub fn get_horizontal_page_breaks(&self) -> Vec<i32> {
        Self::get_ordered_breaks(&self.model.horizontal_page_breaks)
    }

    /// Gets the vertical page breaks as sorted zero-based column indexes.
    pub fn vertical_page_breaks(&self) -> Vec<i32> {
        self.get_vertical_page_breaks()
    }

    /// Gets the vertical page breaks as sorted zero-based column indexes.
    pub fn get_vertical_page_breaks(&self) -> Vec<i32> {
        Self::get_ordered_breaks(&self.model.vertical_page_breaks)
    }

    /// Adds an item.
    pub fn add_horizontal_page_break(&mut self, row_index: i32) -> Result<(), CellsError> {
        if row_index < 0 {
            return Err(CellsError::InvalidInput(
                "Horizontal page break row index must be non-negative.".to_string(),
            ));
        }
        Self::add_distinct(&mut self.model.horizontal_page_breaks, row_index, 16_383);
        Ok(())
    }

    /// Adds an item.
    pub fn add_vertical_page_break(&mut self, column_index: i32) -> Result<(), CellsError> {
        if column_index < 0 {
            return Err(CellsError::InvalidInput(
                "Vertical page break column index must be non-negative.".to_string(),
            ));
        }
        Self::add_distinct(
            &mut self.model.vertical_page_breaks,
            column_index,
            1_048_575,
        );
        Ok(())
    }

    /// Clears horizontal page breaks.
    pub fn clear_horizontal_page_breaks(&mut self) {
        self.model.horizontal_page_breaks.clear();
    }

    /// Clears vertical page breaks.
    pub fn clear_vertical_page_breaks(&mut self) {
        self.model.vertical_page_breaks.clear();
    }

    fn get_ordered_breaks(values: &[PageBreakModel]) -> Vec<i32> {
        // Multiple partial breaks can share a row or column index.
        let mut ordered: Vec<_> = values.iter().map(|brk| brk.id).collect();
        ordered.sort_unstable();
        ordered.dedup();
        ordered
    }

    fn add_distinct(collection: &mut Vec<PageBreakModel>, id: i32, max: u32) {
        if !collection.iter().any(|brk| brk.id == id) {
            collection.push(PageBreakModel {
                id,
                min: None,
                max: Some(max),
                manual: true,
                pivot: false,
            });
        }
    }

    fn validate_margin(value: f64, property_name: &str) -> Result<f64, CellsError> {
        if value < 0.0 {
            return Err(CellsError::InvalidInput(format!(
                "{property_name} must be zero or greater."
            )));
        }
        Ok(value)
    }

    fn to_centimeters(inches: f64) -> f64 {
        inches * Self::CENTIMETERS_PER_INCH
    }

    fn to_inches(centimeters: f64) -> f64 {
        centimeters / Self::CENTIMETERS_PER_INCH
    }

    fn normalize_text(value: String) -> Option<String> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }
}
