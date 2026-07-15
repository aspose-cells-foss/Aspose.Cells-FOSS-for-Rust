use super::*;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ChartsheetData {
    pub raw_xml: String,
    pub drawing_relationship_id: String,
    pub drawing_part_path: String,
    pub drawing_xml: String,
    pub charts: Vec<ChartData>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Encapsulates a single worksheet and its supported v0.1 worksheet features.
pub struct FreezePane {
    pub row_split: u32,
    pub column_split: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
/// Encapsulates a single worksheet and its supported v0.1 worksheet features.
pub struct ColumnProperties {
    pub width: Option<f64>,
    pub hidden: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
/// Encapsulates a single worksheet and its supported v0.1 worksheet features.
pub struct RowProperties {
    pub height: Option<f64>,
    pub hidden: bool,
}

#[derive(Debug, Clone, PartialEq)]
/// Encapsulates a single worksheet and its supported v0.1 worksheet features.
pub struct Worksheet {
    pub(crate) name: String,
    pub(crate) original_sheet_id: Option<u32>,
    pub(crate) original_relationship_id: Option<String>,
    pub(crate) original_part_path: Option<String>,
    pub(crate) original_relationship_type: Option<String>,
    pub(crate) original_drawing_relationship_id: Option<String>,
    pub(crate) original_drawing_part_path: Option<String>,
    pub(crate) original_drawing_xml: Option<String>,
    pub(crate) original_drawing_relationships_xml: Option<String>,
    pub(crate) preserved_drawing_parts: Vec<PreservedPackagePart>,
    pub(crate) original_comments_relationship_id: Option<String>,
    pub(crate) original_comments_part_path: Option<String>,
    pub(crate) original_comment_vml_relationship_id: Option<String>,
    pub(crate) original_comment_vml_part_path: Option<String>,
    pub(crate) visibility: SheetVisibility,
    pub(crate) chartsheet_data: Option<ChartsheetData>,
    pub(crate) tab_color: Option<ColorValue>,
    pub(crate) show_grid_lines: bool,
    pub(crate) show_row_column_headers: bool,
    pub(crate) show_zeros: bool,
    pub(crate) right_to_left: bool,
    pub(crate) zoom_scale: i32,
    pub(crate) display_culture: String,
    pub(crate) default_style: Rc<RefCell<CellStyle>>,
    pub(crate) cells: BTreeMap<(u32, u32), CellValue>,
    pub(crate) cell_styles: BTreeMap<(u32, u32), CellStyle>,
    pub(crate) original_cell_style_indices: BTreeMap<(u32, u32), usize>,
    pub(crate) cell_borders: BTreeMap<(u32, u32), Border>,
    pub(crate) formula_cached_values: BTreeMap<(u32, u32), CellValue>,
    pub(crate) column_properties: BTreeMap<u32, ColumnProperties>,
    pub(crate) row_properties: BTreeMap<u32, RowProperties>,
    pub(crate) freeze_pane: Option<FreezePane>,
    pub(crate) protection: Option<WorksheetProtection>,
    pub(crate) page_setup: PageSetup,
    pub(crate) auto_filter: AutoFilterData,
    pub(crate) hyperlinks: Vec<HyperlinkData>,
    pub(crate) comments: Vec<CommentData>,
    pub(crate) pictures: Vec<PictureData>,
    pub(crate) shapes: Vec<ShapeData>,
    pub(crate) charts: Vec<ChartData>,
    pub(crate) tables: Vec<ListObjectData>,
    pub(crate) sparkline_groups: Vec<SparklineGroupData>,
    pub(crate) validations: Vec<ValidationModel>,
    pub(crate) conditional_formattings: Vec<ConditionalFormattingModel>,
    pub(crate) merged_ranges: Vec<CellRange>,
}

impl Worksheet {
    pub(crate) fn new_named(
        name: impl Into<String>,
        default_style: Rc<RefCell<CellStyle>>,
    ) -> Self {
        Self {
            name: name.into(),
            original_sheet_id: None,
            original_relationship_id: None,
            original_part_path: None,
            original_relationship_type: None,
            original_drawing_relationship_id: None,
            original_drawing_part_path: None,
            original_drawing_xml: None,
            original_drawing_relationships_xml: None,
            preserved_drawing_parts: Vec::new(),
            original_comments_relationship_id: None,
            original_comments_part_path: None,
            original_comment_vml_relationship_id: None,
            original_comment_vml_part_path: None,
            visibility: SheetVisibility::Visible,
            chartsheet_data: None,
            tab_color: None,
            show_grid_lines: true,
            show_row_column_headers: true,
            show_zeros: true,
            right_to_left: false,
            zoom_scale: 100,
            display_culture: "InvariantCulture".to_string(),
            default_style,
            cells: BTreeMap::new(),
            cell_styles: BTreeMap::new(),
            original_cell_style_indices: BTreeMap::new(),
            cell_borders: BTreeMap::new(),
            formula_cached_values: BTreeMap::new(),
            column_properties: BTreeMap::new(),
            row_properties: BTreeMap::new(),
            freeze_pane: None,
            protection: None,
            page_setup: PageSetup::new(),
            auto_filter: AutoFilterData::default(),
            hyperlinks: Vec::new(),
            comments: Vec::new(),
            pictures: Vec::new(),
            shapes: Vec::new(),
            charts: Vec::new(),
            tables: Vec::new(),
            sparkline_groups: Vec::new(),
            validations: Vec::new(),
            conditional_formattings: Vec::new(),
            merged_ranges: Vec::new(),
        }
    }

    /// Gets the worksheet name.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn is_chartsheet(&self) -> bool {
        self.chartsheet_data.is_some()
    }

    pub(crate) fn set_display_culture(&mut self, value: impl Into<String>) {
        self.display_culture = value.into();
    }

    /// Gets the worksheet name.
    pub fn get_name(&self) -> &str {
        self.name()
    }

    /// Sets the worksheet name.
    pub fn set_name(&mut self, name: impl Into<String>) -> Result<(), CellsError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(CellsError::InvalidSheetName);
        }
        self.name = name;
        Ok(())
    }

    /// Sets the associated value.
    pub fn set_name_or_cells_exception(
        &mut self,
        name: impl Into<String>,
    ) -> Result<(), CellsException> {
        self.set_name(name).map_err(Into::into)
    }

    /// Gets the worksheet visibility state.
    pub fn visibility_type(&self) -> VisibilityType {
        match self.visibility {
            SheetVisibility::Visible => VisibilityType::Visible,
            SheetVisibility::Hidden => VisibilityType::Hidden,
            SheetVisibility::VeryHidden => VisibilityType::VeryHidden,
        }
    }

    /// Gets the worksheet visibility state.
    pub fn get_visibility_type(&self) -> VisibilityType {
        self.visibility_type()
    }

    /// Sets the worksheet visibility state.
    pub fn set_visibility_type(&mut self, value: VisibilityType) {
        self.visibility = match value {
            VisibilityType::Visible => SheetVisibility::Visible,
            VisibilityType::Hidden => SheetVisibility::Hidden,
            VisibilityType::VeryHidden => SheetVisibility::VeryHidden,
        };
    }

    /// Gets the worksheet tab color.
    pub fn tab_color(&self) -> Color {
        self.tab_color.map(Color::from_core).unwrap_or_default()
    }

    /// Gets the worksheet tab color.
    pub fn get_tab_color(&self) -> Color {
        self.tab_color()
    }

    /// Sets the worksheet tab color.
    pub fn set_tab_color(&mut self, value: Color) {
        self.tab_color = if value == Color::default() {
            None
        } else {
            Some(value.to_core())
        };
    }

    /// Gets whether gridlines are shown in the worksheet view.
    pub fn show_gridlines(&self) -> bool {
        self.show_grid_lines
    }

    /// Gets whether gridlines are shown in the worksheet view.
    pub fn get_show_gridlines(&self) -> bool {
        self.show_gridlines()
    }

    /// Sets whether gridlines are shown in the worksheet view.
    pub fn set_show_gridlines(&mut self, value: bool) {
        self.show_grid_lines = value;
    }

    /// Gets whether row and column headers are shown in the worksheet view.
    pub fn show_row_column_headers(&self) -> bool {
        self.show_row_column_headers
    }

    /// Gets whether row and column headers are shown in the worksheet view.
    pub fn get_show_row_column_headers(&self) -> bool {
        self.show_row_column_headers()
    }

    /// Sets whether row and column headers are shown in the worksheet view.
    pub fn set_show_row_column_headers(&mut self, value: bool) {
        self.show_row_column_headers = value;
    }

    /// Gets whether zero values are shown in the worksheet view.
    pub fn show_zeros(&self) -> bool {
        self.show_zeros
    }

    /// Gets whether zero values are shown in the worksheet view.
    pub fn get_show_zeros(&self) -> bool {
        self.show_zeros()
    }

    /// Sets whether zero values are shown in the worksheet view.
    pub fn set_show_zeros(&mut self, value: bool) {
        self.show_zeros = value;
    }

    /// Gets whether the worksheet view is right-to-left.
    pub fn right_to_left(&self) -> bool {
        self.right_to_left
    }

    /// Gets whether the worksheet view is right-to-left.
    pub fn get_right_to_left(&self) -> bool {
        self.right_to_left()
    }

    /// Sets whether the worksheet view is right-to-left.
    pub fn set_right_to_left(&mut self, value: bool) {
        self.right_to_left = value;
    }

    /// Gets the worksheet zoom percentage.
    pub fn zoom(&self) -> i32 {
        self.zoom_scale
    }

    /// Gets the worksheet zoom percentage.
    pub fn get_zoom(&self) -> i32 {
        self.zoom()
    }

    /// Sets the worksheet zoom percentage.
    pub fn set_zoom(&mut self, value: i32) -> Result<(), CellsError> {
        if !(10..=400).contains(&value) {
            return Err(CellsError::InvalidZoom(value));
        }
        self.zoom_scale = value;
        Ok(())
    }

    /// Sets the associated value.
    pub fn set_zoom_or_cells_exception(&mut self, value: i32) -> Result<(), CellsException> {
        self.set_zoom(value).map_err(Into::into)
    }

    /// Sets the associated value.
    pub fn set_cell_value(&mut self, row: u32, column: u32, value: CellValue) {
        if !matches!(value, CellValue::Formula(_)) {
            self.formula_cached_values.remove(&(row, column));
        }
        self.cells.insert((row, column), value);
    }

    /// Gets the associated value.
    pub fn get_cell_value(&self, row: u32, column: u32) -> Option<&CellValue> {
        self.cells.get(&(row, column))
    }

    /// Sets the associated value.
    pub fn set_cell_string(&mut self, row: u32, column: u32, value: impl Into<String>) {
        self.set_cell_value(row, column, CellValue::String(value.into()));
    }

    /// Sets the associated value.
    pub fn set_cell_datetime(&mut self, row: u32, column: u32, value: DateTime<Utc>) {
        self.set_cell_value(row, column, CellValue::DateTime(value));
    }

    /// Sets the associated value.
    pub fn set_cell_formula(&mut self, row: u32, column: u32, value: impl Into<String>) {
        let cell_ref = (row, column);
        let preserved_value = match self.cells.get(&cell_ref) {
            Some(CellValue::Formula(_)) | None => None,
            Some(value) => Some(value.clone()),
        };
        self.set_cell_value(
            row,
            column,
            CellValue::Formula(normalize_formula(value.into())),
        );
        if let Some(value) = preserved_value {
            self.formula_cached_values.insert(cell_ref, value);
        } else {
            self.formula_cached_values.remove(&cell_ref);
        }
    }

    /// Sets the associated value.
    pub fn set_cell_formula_with_cached_value(
        &mut self,
        row: u32,
        column: u32,
        formula: impl Into<String>,
        cached_value: CellValue,
    ) {
        self.cells.insert(
            (row, column),
            CellValue::Formula(normalize_formula(formula.into())),
        );
        self.formula_cached_values
            .insert((row, column), cached_value);
    }

    /// Gets the associated value.
    pub fn get_formula_cached_value(&self, row: u32, column: u32) -> Option<&CellValue> {
        self.formula_cached_values.get(&(row, column))
    }

    /// Sets the associated value.
    pub fn set_cell_style(&mut self, row: u32, column: u32, style: CellStyle) {
        self.original_cell_style_indices.remove(&(row, column));
        self.cell_styles.insert((row, column), style);
    }

    /// Gets the associated value.
    pub fn get_cell_style(&self, row: u32, column: u32) -> Option<&CellStyle> {
        self.cell_styles.get(&(row, column))
    }

    /// Sets the associated value.
    pub fn set_cell_border(&mut self, row: u32, column: u32, border: Border) {
        self.cell_borders.insert((row, column), border);
    }

    /// Gets the associated value.
    pub fn get_cell_border(&self, row: u32, column: u32) -> Option<&Border> {
        self.cell_borders.get(&(row, column))
    }

    /// Gets the cell grid facade for the worksheet.
    pub fn cells(&self) -> Cells<'_> {
        Cells::from_read(self)
    }

    /// Gets the cell grid facade for the worksheet.
    pub fn get_cells(&self) -> Cells<'_> {
        self.cells()
    }

    /// Gets the associated value.
    pub fn get_cells_mut(&mut self) -> CellsMut<'_> {
        CellsMut::from_write(self)
    }

    /// Gets page setup settings for the worksheet.
    pub fn page_setup(&self) -> &PageSetup {
        &self.page_setup
    }

    /// Gets page setup settings for the worksheet.
    pub fn get_page_setup(&self) -> &PageSetup {
        self.page_setup()
    }

    /// Gets the associated value.
    pub fn get_page_setup_mut(&mut self) -> &mut PageSetup {
        &mut self.page_setup
    }

    /// Gets auto-filter settings for the worksheet.
    pub fn auto_filter(&mut self) -> AutoFilter<'_> {
        AutoFilter {
            worksheet: WorksheetPtr::from_mut(self),
            _marker: std::marker::PhantomData,
        }
    }

    /// Gets auto-filter settings for the worksheet.
    pub fn get_auto_filter(&mut self) -> AutoFilter<'_> {
        self.auto_filter()
    }

    /// Gets the worksheet hyperlink collection.
    pub fn hyperlinks(&mut self) -> HyperlinkCollection<'_> {
        HyperlinkCollection {
            worksheet: WorksheetPtr::from_mut(self),
            _marker: std::marker::PhantomData,
        }
    }

    /// Gets the worksheet hyperlink collection.
    pub fn get_hyperlinks(&mut self) -> HyperlinkCollection<'_> {
        self.hyperlinks()
    }

    /// Gets the collection of comments (legacy notes) on this worksheet.
    pub fn comments(&mut self) -> CommentCollection<'_> {
        CommentCollection {
            worksheet: WorksheetPtr::from_mut(self),
            _marker: std::marker::PhantomData,
        }
    }

    /// Gets the collection of comments (legacy notes) on this worksheet.
    pub fn get_comments(&mut self) -> CommentCollection<'_> {
        self.comments()
    }

    /// Gets the collection of pictures on this worksheet.
    pub fn pictures(&mut self) -> PictureCollection<'_> {
        PictureCollection {
            worksheet: WorksheetPtr::from_mut(self),
            _marker: std::marker::PhantomData,
        }
    }

    /// Gets the collection of pictures on this worksheet.
    pub fn get_pictures(&mut self) -> PictureCollection<'_> {
        self.pictures()
    }

    /// Gets the collection of drawing objects (shapes) on this worksheet.
    pub fn shapes(&mut self) -> ShapeCollection<'_> {
        ShapeCollection {
            worksheet: WorksheetPtr::from_mut(self),
            _marker: std::marker::PhantomData,
        }
    }

    /// Gets the collection of drawing objects (shapes) on this worksheet.
    pub fn get_shapes(&mut self) -> ShapeCollection<'_> {
        self.shapes()
    }

    /// Gets the collection of charts on this worksheet.
    pub fn charts(&mut self) -> ChartCollection<'_> {
        ChartCollection {
            worksheet: self as *mut Worksheet,
            _marker: std::marker::PhantomData,
        }
    }

    /// Gets the collection of charts on this worksheet.
    pub fn get_charts(&mut self) -> ChartCollection<'_> {
        self.charts()
    }

    /// Gets the collection of Excel tables on this worksheet.
    pub fn list_objects(&mut self) -> ListObjectCollection<'_> {
        ListObjectCollection {
            worksheet: WorksheetPtr::from_mut(self),
            _marker: std::marker::PhantomData,
        }
    }

    /// Gets the collection of Excel tables on this worksheet.
    pub fn get_list_objects(&mut self) -> ListObjectCollection<'_> {
        self.list_objects()
    }

    /// Gets the associated value.
    pub fn sparkline_groups(&mut self) -> SparklineGroupCollection<'_> {
        SparklineGroupCollection {
            worksheet: self as *mut Worksheet,
            _marker: std::marker::PhantomData,
        }
    }

    /// Gets the associated value.
    pub fn get_sparkline_groups(&mut self) -> SparklineGroupCollection<'_> {
        self.sparkline_groups()
    }

    /// Gets the worksheet data validation collection.
    pub fn validations(&mut self) -> ValidationCollection<'_> {
        ValidationCollection {
            worksheet: self as *mut Worksheet,
            _marker: std::marker::PhantomData,
        }
    }

    /// Gets the worksheet data validation collection.
    pub fn get_validations(&mut self) -> ValidationCollection<'_> {
        self.validations()
    }

    /// Gets the worksheet conditional formatting collection.
    pub fn conditional_formattings(&mut self) -> ConditionalFormattingCollection<'_> {
        ConditionalFormattingCollection {
            worksheet: self as *mut Worksheet,
            _marker: std::marker::PhantomData,
        }
    }

    /// Gets the worksheet conditional formatting collection.
    pub fn get_conditional_formattings(&mut self) -> ConditionalFormattingCollection<'_> {
        self.conditional_formattings()
    }

    /// Gets the associated value.
    pub fn rows(&self) -> Rows<'_> {
        Rows::from_read(self)
    }

    /// Gets the associated value.
    pub fn get_rows(&self) -> Rows<'_> {
        self.rows()
    }

    /// Gets the associated value.
    pub fn get_rows_mut(&mut self) -> RowsMut<'_> {
        RowsMut::from_write(self)
    }

    /// Gets the associated value.
    pub fn columns(&self) -> Columns<'_> {
        Columns::from_read(self)
    }

    /// Gets the associated value.
    pub fn get_columns(&self) -> Columns<'_> {
        self.columns()
    }

    /// Gets the associated value.
    pub fn get_columns_mut(&mut self) -> ColumnsMut<'_> {
        ColumnsMut::from_write(self)
    }

    pub(crate) fn merge_a1(&mut self, range: &str) -> Result<(), CellsError> {
        let candidate = parse_a1_range(range)?;
        if self
            .merged_ranges
            .iter()
            .any(|existing| ranges_overlap(*existing, candidate))
        {
            return Err(CellsError::OverlappingMergedRange);
        }

        self.merged_ranges.push(candidate);
        Ok(())
    }

    pub(crate) fn merged_ranges(&self) -> &[CellRange] {
        &self.merged_ranges
    }

    /// Gets the current freeze-pane settings, if any.
    pub fn freeze_panes(&mut self, row_split: u32, column_split: u32) {
        self.freeze_pane = Some(FreezePane {
            row_split,
            column_split,
        });
    }

    /// Removes any frozen panes from the worksheet view.
    pub fn unfreeze_panes(&mut self) {
        self.freeze_pane = None;
    }

    /// Gets the associated value.
    pub fn freeze_pane(&self) -> Option<FreezePane> {
        self.freeze_pane
    }

    /// Gets the associated value.
    pub fn get_freeze_pane(&self) -> Option<FreezePane> {
        self.freeze_pane()
    }

    /// Returns whether freeze panes.
    pub fn has_freeze_panes(&self) -> bool {
        self.freeze_pane.is_some()
    }

    /// Marks the worksheet as protected using the current protection settings.
    pub fn protect(&mut self) {
        self.get_protection_mut().set_is_protected(true);
    }

    /// Clears worksheet protection and resets supported protection flags.
    pub fn unprotect(&mut self) {
        self.get_protection_mut().reset();
    }

    /// Gets worksheet protection settings.
    pub fn protection(&self) -> WorksheetProtection {
        self.protection.unwrap_or_default()
    }

    /// Gets worksheet protection settings.
    pub fn get_protection(&self) -> WorksheetProtection {
        self.protection()
    }

    /// Gets the associated value.
    pub fn protection_mut(&mut self) -> &mut WorksheetProtection {
        self.get_protection_mut()
    }

    /// Gets the associated value.
    pub fn get_protection_mut(&mut self) -> &mut WorksheetProtection {
        self.protection
            .get_or_insert_with(WorksheetProtection::default)
    }

    /// Returns whether protected.
    pub fn is_protected(&self) -> bool {
        self.protection().sheet
    }

    fn validate_column_width(width: f64) -> Result<(), CellsError> {
        if width <= 0.0 {
            return Err(CellsError::InvalidInput(
                "Column width must be positive.".to_string(),
            ));
        }
        Ok(())
    }

    /// Sets the associated value.
    pub fn set_column_width(&mut self, column: u32, width: f64) -> Result<(), CellsError> {
        Self::validate_column_width(width)?;
        let entry = self
            .column_properties
            .entry(column)
            .or_insert(ColumnProperties {
                width: None,
                hidden: false,
            });
        entry.width = Some(width);
        Ok(())
    }

    /// Clears column width.
    pub fn clear_column_width(&mut self, column: u32) {
        if let Some(entry) = self.column_properties.get_mut(&column) {
            entry.width = None;
            if !entry.hidden {
                self.column_properties.remove(&column);
            }
        }
    }

    /// Sets the associated value.
    pub fn set_column_hidden(&mut self, column: u32, hidden: bool) {
        let entry = self
            .column_properties
            .entry(column)
            .or_insert(ColumnProperties {
                width: None,
                hidden: false,
            });
        entry.hidden = hidden;
        if entry.width.is_none() && !entry.hidden {
            self.column_properties.remove(&column);
        }
    }

    /// Hides the specified column.
    pub fn hide_column(&mut self, column: u32) {
        self.set_column_hidden(column, true);
    }

    /// Shows the specified column.
    pub fn show_column(&mut self, column: u32) {
        self.set_column_hidden(column, false);
    }

    /// Gets stored column properties for the specified column, if present.
    pub fn column_properties(&self, column: u32) -> Option<ColumnProperties> {
        self.column_properties.get(&column).copied()
    }

    fn validate_row_height(height: f64) -> Result<(), CellsError> {
        if height <= 0.0 {
            return Err(CellsError::InvalidInput(
                "Row height must be positive.".to_string(),
            ));
        }
        Ok(())
    }

    /// Sets the associated value.
    pub fn set_row_height(&mut self, row: u32, height: f64) -> Result<(), CellsError> {
        Self::validate_row_height(height)?;
        let entry = self.row_properties.entry(row).or_insert(RowProperties {
            height: None,
            hidden: false,
        });
        entry.height = Some(height);
        Ok(())
    }

    /// Clears row height.
    pub fn clear_row_height(&mut self, row: u32) {
        if let Some(entry) = self.row_properties.get_mut(&row) {
            entry.height = None;
            if !entry.hidden {
                self.row_properties.remove(&row);
            }
        }
    }

    /// Sets the associated value.
    pub fn set_row_hidden(&mut self, row: u32, hidden: bool) {
        let entry = self.row_properties.entry(row).or_insert(RowProperties {
            height: None,
            hidden: false,
        });
        entry.hidden = hidden;
        if entry.height.is_none() && !entry.hidden {
            self.row_properties.remove(&row);
        }
    }

    /// Hides the specified row.
    pub fn hide_row(&mut self, row: u32) {
        self.set_row_hidden(row, true);
    }

    /// Shows the specified row.
    pub fn show_row(&mut self, row: u32) {
        self.set_row_hidden(row, false);
    }

    /// Gets stored row properties for the specified row, if present.
    pub fn row_properties(&self, row: u32) -> Option<RowProperties> {
        self.row_properties.get(&row).copied()
    }

    pub(crate) fn to_worksheet_xml_fragment_with_index(
        &self,
        shared_string_index: &HashMap<String, usize>,
        date_system: DateSystem,
        style_index_map: &HashMap<CellStyle, usize>,
        differential_style_index_map: &HashMap<CellStyle, usize>,
        original_styles: &[CellStyle],
    ) -> String {
        let default_style = self.default_style.borrow();
        let mut xml = String::from(
            "<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"",
        );
        if worksheet_uses_relationship_namespace(self) {
            xml.push_str(
                " xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"",
            );
        }
        xml.push('>');
        if let Some(sheet_props) = sheet_properties_xml(&self.page_setup, self.tab_color) {
            xml.push_str(&sheet_props);
        }
        if self.freeze_pane.is_some()
            || !self.show_grid_lines
            || !self.show_row_column_headers
            || !self.show_zeros
            || self.right_to_left
            || self.zoom_scale != 100
        {
            xml.push_str("<sheetViews><sheetView workbookViewId=\"0\"");
            if !self.show_grid_lines {
                xml.push_str(r#" showGridLines="0""#);
            }
            if !self.show_row_column_headers {
                xml.push_str(r#" showRowColHeaders="0""#);
            }
            if !self.show_zeros {
                xml.push_str(r#" showZeros="0""#);
            }
            if self.right_to_left {
                xml.push_str(r#" rightToLeft="1""#);
            }
            if self.zoom_scale != 100 {
                xml.push_str(&format!(r#" zoomScale="{}""#, self.zoom_scale));
            }
            xml.push('>');
            if let Some(pane) = self.freeze_pane {
                xml.push_str(&freeze_pane_xml(pane));
            }
            xml.push_str("</sheetView></sheetViews>");
        }
        if !self.column_properties.is_empty() {
            xml.push_str("<cols>");
            for (column, props) in &self.column_properties {
                xml.push_str(&column_properties_xml(*column, *props));
            }
            xml.push_str("</cols>");
        }
        let mut rows: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for (row, column) in self.cells.keys() {
            rows.entry(*row).or_default().push(*column);
        }
        for (row, column) in self.cell_styles.keys() {
            let columns = rows.entry(*row).or_default();
            if !columns.contains(column) {
                columns.push(*column);
            }
        }
        for &row in self.row_properties.keys() {
            rows.entry(row).or_default();
        }
        let synthetic_table_cells = synthetic_table_cells(self);
        for (row, column) in synthetic_table_cells.keys() {
            rows.entry(*row).or_default().push(*column);
        }

        let rendered_rows: BTreeMap<u32, Vec<u32>> = rows
            .into_iter()
            .map(|(row, mut columns)| {
                columns.sort_unstable();
                columns.dedup();
                (row, columns)
            })
            .collect();

        xml.push_str("<sheetData>");
        for (row, columns) in rendered_rows {
            let props = self.row_properties.get(&row).copied();
            let mut row_attrs = format!(r#" r="{}""#, row + 1);
            if let Some(props) = props {
                if let Some(height) = props.height {
                    row_attrs.push_str(&format!(r#" ht="{height}" customHeight="1""#));
                }
                if props.hidden {
                    row_attrs.push_str(r#" hidden="1""#);
                }
            }
            xml.push_str(&format!("<row{row_attrs}>"));
            for column in columns {
                let addr = to_a1_address(row, column);
                let style_attr = style_attribute_for_cell(
                    (row, column),
                    self.cell_styles.get(&(row, column)),
                    &self.original_cell_style_indices,
                    original_styles,
                    &default_style,
                    style_index_map,
                );
                let value = self
                    .cells
                    .get(&(row, column))
                    .or_else(|| synthetic_table_cells.get(&(row, column)))
                    .unwrap_or(&CellValue::Empty);
                match value {
                    CellValue::String(v) => {
                        let idx = shared_string_index.get(v).copied().unwrap_or(0);
                        xml.push_str(&format!(
                            "<c r=\"{addr}\"{style_attr} t=\"s\"><v>{idx}</v></c>"
                        ));
                    }
                    CellValue::Number(v) => {
                        xml.push_str(&format!("<c r=\"{addr}\"{style_attr}><v>{v}</v></c>"));
                    }
                    CellValue::Bool(v) => {
                        let b = if *v { 1 } else { 0 };
                        xml.push_str(&format!(
                            "<c r=\"{addr}\"{style_attr} t=\"b\"><v>{b}</v></c>"
                        ));
                    }
                    CellValue::DateTime(v) => {
                        let serial = excel_serial_from_datetime(*v, date_system);
                        if style_attr.is_empty() {
                            xml.push_str(&format!("<c r=\"{addr}\" s=\"1\"><v>{serial}</v></c>"));
                        } else {
                            xml.push_str(&format!(
                                "<c r=\"{addr}\"{style_attr}><v>{serial}</v></c>"
                            ));
                        }
                    }
                    CellValue::Formula(v) => {
                        let cell_ref = (row, column);
                        xml.push_str(&format!("<c r=\"{addr}\""));
                        if let Some(cached) = self.formula_cached_values.get(&cell_ref) {
                            match cached {
                                CellValue::Bool(_) => xml.push_str(r#" t="b""#),
                                CellValue::String(_) => xml.push_str(r#" t="str""#),
                                CellValue::Error(_) => xml.push_str(r#" t="e""#),
                                CellValue::DateTime(_) => {
                                    if style_attr.is_empty() {
                                        xml.push_str(r#" s="1""#);
                                    } else {
                                        xml.push_str(&style_attr);
                                    }
                                }
                                _ => xml.push_str(&style_attribute_for_cell(
                                    cell_ref,
                                    self.cell_styles.get(&cell_ref),
                                    &self.original_cell_style_indices,
                                    original_styles,
                                    &default_style,
                                    style_index_map,
                                )),
                            }
                        } else {
                            xml.push_str(&style_attribute_for_cell(
                                cell_ref,
                                self.cell_styles.get(&cell_ref),
                                &self.original_cell_style_indices,
                                original_styles,
                                &default_style,
                                style_index_map,
                            ));
                        }
                        xml.push('>');
                        // Never emit an empty `<f></f>`: Excel treats a formula cell
                        // with no expression as unreadable content and offers to repair.
                        if !v.is_empty() {
                            xml.push_str(&format!("<f>{}</f>", xml_escape(v)));
                        }
                        if let Some(cached) = self.formula_cached_values.get(&cell_ref) {
                            xml.push_str(&formula_cached_value_xml(cached, date_system));
                        }
                        xml.push_str("</c>");
                    }
                    CellValue::Error(v) => {
                        xml.push_str(&format!(
                            "<c r=\"{addr}\"{style_attr} t=\"e\"><v>{}</v></c>",
                            xml_escape(v)
                        ));
                    }
                    CellValue::Empty => {
                        xml.push_str(&format!("<c r=\"{addr}\"{style_attr}/>"));
                    }
                }
            }
            xml.push_str("</row>");
        }
        xml.push_str("</sheetData>");

        if let Some(protection) = self.protection.and_then(worksheet_protection_xml) {
            xml.push_str(&protection);
        }
        if let Some(auto_filter) = auto_filter_xml(&self.auto_filter) {
            xml.push_str(&auto_filter);
        }

        if !self.merged_ranges.is_empty() {
            xml.push_str(&format!(
                "<mergeCells count=\"{}\">",
                self.merged_ranges.len()
            ));
            for range in &self.merged_ranges {
                let start = to_a1_address(range.start.row, range.start.column);
                let end = to_a1_address(range.end.row, range.end.column);
                xml.push_str(&format!("<mergeCell ref=\"{start}:{end}\"/>"));
            }
            xml.push_str("</mergeCells>");
        }

        if let Some(conditional_formatting) =
            conditional_formatting_xml(self, differential_style_index_map)
        {
            xml.push_str(&conditional_formatting);
        }
        if let Some(data_validations) = data_validations_xml(self) {
            xml.push_str(&data_validations);
        }
        if let Some(hyperlinks) = worksheet_hyperlinks_xml(self) {
            xml.push_str(&hyperlinks);
        }
        if let Some(print_options) = print_options_xml(&self.page_setup) {
            xml.push_str(&print_options);
        }
        if let Some(margins) = page_margins_xml(&self.page_setup) {
            xml.push_str(&margins);
        }
        if let Some(setup) = page_setup_xml(&self.page_setup) {
            xml.push_str(&setup);
        }
        if let Some(header_footer) = header_footer_xml(&self.page_setup) {
            xml.push_str(&header_footer);
        }
        if let Some(row_breaks) = row_breaks_xml(&self.page_setup) {
            xml.push_str(&row_breaks);
        }
        if let Some(column_breaks) = column_breaks_xml(&self.page_setup) {
            xml.push_str(&column_breaks);
        }
        if let Some(drawing) = worksheet_drawing_xml(self) {
            xml.push_str(&drawing);
        }
        if let Some(table_parts) = worksheet_table_parts_xml(self) {
            xml.push_str(&table_parts);
        }
        if let Some(legacy_drawing) = worksheet_legacy_drawing_xml(self) {
            xml.push_str(&legacy_drawing);
        }
        if let Some(sparklines) = worksheet_sparklines_xml(self) {
            xml.push_str(&sparklines);
        }

        xml.push_str("</worksheet>");
        xml
    }
}

pub(crate) fn synthetic_table_cells(worksheet: &Worksheet) -> HashMap<(u32, u32), CellValue> {
    let mut cells = HashMap::new();

    for table in &worksheet.tables {
        if table.has_headers {
            for (offset, column) in table.columns.iter().enumerate() {
                let coord = (table.start_row, table.start_column + offset as u32);
                if !worksheet.cells.contains_key(&coord) {
                    cells.insert(coord, CellValue::String(column.name.clone()));
                }
            }
        }

        if table.show_totals {
            let totals_row = table.end_row;
            for (offset, column) in table.columns.iter().enumerate() {
                let coord = (totals_row, table.start_column + offset as u32);
                if worksheet.cells.contains_key(&coord) {
                    continue;
                }

                let value = if !column.totals_row_label.is_empty()
                    && column.totals_calculation == TotalsCalculation::None
                {
                    Some(CellValue::String(column.totals_row_label.clone()))
                } else if !column.totals_row_formula.is_empty() {
                    Some(CellValue::Formula(column.totals_row_formula.clone()))
                } else {
                    subtotal_formula_for_column(column).map(CellValue::Formula)
                };

                if let Some(value) = value {
                    cells.insert(coord, value);
                }
            }
        }
    }

    cells
}

fn subtotal_formula_for_column(column: &ListColumnData) -> Option<String> {
    let function_number = match column.totals_calculation {
        TotalsCalculation::None => return None,
        TotalsCalculation::Average => 101,
        TotalsCalculation::CountNums => 102,
        TotalsCalculation::Count => 103,
        TotalsCalculation::Max => 104,
        TotalsCalculation::Min => 105,
        TotalsCalculation::StdDev => 107,
        TotalsCalculation::Sum => 109,
        TotalsCalculation::Var => 110,
        TotalsCalculation::Custom => return None,
    };
    Some(format!("SUBTOTAL({function_number},[{}])", column.name))
}
