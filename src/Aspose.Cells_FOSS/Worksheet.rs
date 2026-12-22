use super::*;
use std::collections::BTreeSet;

pub(crate) const ROW_DESCENT_NS: &str =
    "http://schemas.microsoft.com/office/spreadsheetml/2009/9/ac";

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ImportedFormula {
    CalculateCell,
    DataTable(String),
    Array {
        attributes: String,
        metadata_index: Option<u32>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ChartsheetData {
    pub raw_xml: String,
    pub drawing_relationship_id: String,
    pub auxiliary_relationships: Vec<RelationshipRecord>,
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

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct ColumnLayout {
    pub width: Option<f64>,
    pub hidden: bool,
    pub custom_width: bool,
    pub best_fit: bool,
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
    pub(crate) charts_modified: bool,
    pub(crate) original_drawing_relationships_xml: Option<String>,
    pub(crate) preserved_drawing_parts: Vec<PreservedPackagePart>,
    pub(crate) original_comments_relationship_id: Option<String>,
    pub(crate) original_comments_part_path: Option<String>,
    pub(crate) original_comment_vml_relationship_id: Option<String>,
    pub(crate) original_comment_vml_part_path: Option<String>,
    pub(crate) original_comments_xml: Option<String>,
    pub(crate) comment_parts: Vec<PreservedPackagePart>,
    pub(crate) original_comment_vml_xml: Option<String>,
    pub(crate) original_comments: Vec<CommentData>,
    pub(crate) raw_objects_xml: String,
    pub(crate) custom_sheet_views_xml: Option<String>,
    pub(crate) sheet_sort_state_xml: Option<String>,
    pub(crate) data_consolidate_xml: Option<String>,
    pub(crate) cell_watches_xml: Option<String>,
    pub(crate) ignored_errors_xml: Option<String>,
    pub(crate) standalone_filter_database_xml: Option<String>,
    pub(crate) standalone_conditional_formats_xml: String,
    pub(crate) sheet_calc_properties_xml: Option<String>,
    pub(crate) header_footer_drawing_id: Option<String>,
    pub(crate) preserved_extensions_xml: String,
    pub(crate) control_relationships: Vec<RelationshipRecord>,
    pub(crate) pivot_table_relationships: Vec<RelationshipRecord>,
    pub(crate) control_parts: Vec<PreservedPackagePart>,
    pub(crate) visibility: SheetVisibility,
    pub(crate) chartsheet_data: Option<ChartsheetData>,
    pub(crate) tab_color: Option<ColorValue>,
    pub(crate) original_tab_color_xml: Option<String>,
    pub(crate) original_outline_properties_xml: Option<String>,
    pub(crate) sheet_property_attributes: String,
    pub(crate) custom_properties_xml: Option<String>,
    pub(crate) web_publish_items_xml: Option<String>,
    pub(crate) show_grid_lines: bool,
    pub(crate) show_row_column_headers: bool,
    pub(crate) show_zeros: bool,
    pub(crate) right_to_left: bool,
    pub(crate) zoom_scale: i32,
    pub(crate) original_sheet_view_present: bool,
    pub(crate) workbook_view_id: u32,
    pub(crate) additional_sheet_views_xml: String,
    pub(crate) sheet_view_mode: Option<String>,
    pub(crate) sheet_view_position_attributes: String,
    pub(crate) sheet_view_selections_xml: String,
    pub(crate) display_culture: String,
    pub(crate) default_style: Rc<RefCell<CellStyle>>,
    pub(crate) cells: BTreeMap<(u32, u32), CellValue>,
    pub(crate) cell_styles: BTreeMap<(u32, u32), CellStyle>,
    pub(crate) original_cell_style_indices: BTreeMap<(u32, u32), usize>,
    // Original text and run formatting, retained only while the text is unchanged.
    pub(crate) rich_text_cells: BTreeMap<(u32, u32), (String, String)>,
    pub(crate) cell_borders: BTreeMap<(u32, u32), Border>,
    pub(crate) formula_cached_values: BTreeMap<(u32, u32), CellValue>,
    // A formula can declare its result type even when there is no cached <v>.
    pub(crate) uncached_formula_types: BTreeMap<(u32, u32), &'static str>,
    pub(crate) original_date_serials: BTreeMap<(u32, u32), (DateSystem, f64)>,
    pub(crate) imported_formulas: BTreeMap<(u32, u32), ImportedFormula>,
    pub(crate) value_metadata_indices: BTreeMap<(u32, u32), u32>,
    pub(crate) column_properties: BTreeMap<u32, ColumnLayout>,
    pub(crate) original_column_styles: BTreeMap<u32, usize>,
    pub(crate) column_outline_attributes: BTreeMap<u32, String>,
    pub(crate) row_properties: BTreeMap<u32, RowProperties>,
    pub(crate) custom_height_overrides: BTreeMap<u32, bool>,
    pub(crate) original_row_styles: BTreeMap<u32, (usize, bool)>,
    pub(crate) row_layout_attributes: BTreeMap<u32, String>,
    pub(crate) raw_sheet_format_xml: Option<String>,
    pub(crate) freeze_pane: Option<FreezePane>,
    pub(crate) original_pane_xml: Option<String>,
    pub(crate) protection: Option<WorksheetProtection>,
    pub(crate) original_sheet_protection: Option<(WorksheetProtection, String)>,
    pub(crate) protected_ranges_xml: Option<String>,
    pub(crate) scenarios_xml: Option<String>,
    pub(crate) phonetic_properties_xml: Option<String>,
    pub(crate) page_setup: PageSetup,
    pub(crate) auto_filter: AutoFilterData,
    pub(crate) hyperlinks: Vec<HyperlinkData>,
    pub(crate) comments: Vec<CommentData>,
    pub(crate) pictures: Vec<PictureData>,
    pub(crate) shapes: Vec<ShapeData>,
    pub(crate) charts: Vec<ChartData>,
    pub(crate) tables: Vec<ListObjectData>,
    pub(crate) sparkline_groups: Vec<SparklineGroupData>,
    pub(crate) original_sparklines: Option<(Vec<SparklineGroupData>, String)>,
    pub(crate) validations: Vec<ValidationModel>,
    pub(crate) validation_attributes: String,
    pub(crate) extended_validation_attributes: String,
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
            charts_modified: false,
            original_drawing_relationships_xml: None,
            preserved_drawing_parts: Vec::new(),
            original_comments_relationship_id: None,
            original_comments_part_path: None,
            original_comment_vml_relationship_id: None,
            original_comment_vml_part_path: None,
            original_comments_xml: None,
            comment_parts: Vec::new(),
            original_comment_vml_xml: None,
            original_comments: Vec::new(),
            raw_objects_xml: String::new(),
            custom_sheet_views_xml: None,
            sheet_sort_state_xml: None,
            data_consolidate_xml: None,
            cell_watches_xml: None,
            ignored_errors_xml: None,
            standalone_filter_database_xml: None,
            standalone_conditional_formats_xml: String::new(),
            sheet_calc_properties_xml: None,
            header_footer_drawing_id: None,
            preserved_extensions_xml: String::new(),
            control_relationships: Vec::new(),
            pivot_table_relationships: Vec::new(),
            control_parts: Vec::new(),
            visibility: SheetVisibility::Visible,
            chartsheet_data: None,
            tab_color: None,
            original_tab_color_xml: None,
            original_outline_properties_xml: None,
            sheet_property_attributes: String::new(),
            custom_properties_xml: None,
            web_publish_items_xml: None,
            show_grid_lines: true,
            show_row_column_headers: true,
            show_zeros: true,
            right_to_left: false,
            zoom_scale: 100,
            original_sheet_view_present: false,
            workbook_view_id: 0,
            additional_sheet_views_xml: String::new(),
            sheet_view_mode: None,
            sheet_view_position_attributes: String::new(),
            sheet_view_selections_xml: String::new(),
            display_culture: "InvariantCulture".to_string(),
            default_style,
            cells: BTreeMap::new(),
            cell_styles: BTreeMap::new(),
            original_cell_style_indices: BTreeMap::new(),
            rich_text_cells: BTreeMap::new(),
            cell_borders: BTreeMap::new(),
            formula_cached_values: BTreeMap::new(),
            uncached_formula_types: BTreeMap::new(),
            original_date_serials: BTreeMap::new(),
            imported_formulas: BTreeMap::new(),
            value_metadata_indices: BTreeMap::new(),
            column_properties: BTreeMap::new(),
            original_column_styles: BTreeMap::new(),
            column_outline_attributes: BTreeMap::new(),
            row_properties: BTreeMap::new(),
            custom_height_overrides: BTreeMap::new(),
            original_row_styles: BTreeMap::new(),
            row_layout_attributes: BTreeMap::new(),
            raw_sheet_format_xml: None,
            freeze_pane: None,
            original_pane_xml: None,
            protection: None,
            original_sheet_protection: None,
            protected_ranges_xml: None,
            scenarios_xml: None,
            phonetic_properties_xml: None,
            page_setup: PageSetup::new(),
            auto_filter: AutoFilterData::default(),
            hyperlinks: Vec::new(),
            comments: Vec::new(),
            pictures: Vec::new(),
            shapes: Vec::new(),
            charts: Vec::new(),
            tables: Vec::new(),
            sparkline_groups: Vec::new(),
            original_sparklines: None,
            validations: Vec::new(),
            validation_attributes: String::new(),
            extended_validation_attributes: String::new(),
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
        self.original_tab_color_xml = None;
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
        self.imported_formulas.remove(&(row, column));
        self.uncached_formula_types.remove(&(row, column));
        self.original_date_serials.remove(&(row, column));
        self.value_metadata_indices.remove(&(row, column));
        if !matches!(value, CellValue::Formula(_)) {
            self.formula_cached_values.remove(&(row, column));
        }
        self.cells.insert((row, column), value);
    }

    fn original_date_serial(&self, row: u32, column: u32, system: DateSystem) -> Option<f64> {
        self.original_date_serials
            .get(&(row, column))
            .filter(|(original, _)| *original == system)
            .map(|(_, serial)| *serial)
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
        self.set_cell_value(
            row,
            column,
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

    pub(crate) fn merged_ranges(&self) -> &[CellRange] {
        &self.merged_ranges
    }

    /// Gets the current freeze-pane settings, if any.
    pub fn freeze_panes(&mut self, row_split: u32, column_split: u32) {
        // Imported selections may refer to panes that no longer exist.
        self.sheet_view_selections_xml.clear();
        self.original_pane_xml = None;
        self.freeze_pane = Some(FreezePane {
            row_split,
            column_split,
        });
    }

    /// Removes any frozen panes from the worksheet view.
    pub fn unfreeze_panes(&mut self) {
        self.sheet_view_selections_xml.clear();
        self.original_pane_xml = None;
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
        let entry = self.column_properties.entry(column).or_default();
        entry.width = Some(width);
        entry.custom_width = true;
        entry.best_fit = false;
        Ok(())
    }

    /// Clears column width.
    pub fn clear_column_width(&mut self, column: u32) {
        if let Some(entry) = self.column_properties.get_mut(&column) {
            entry.width = None;
            entry.custom_width = false;
            entry.best_fit = false;
            if !entry.hidden {
                self.column_properties.remove(&column);
            }
        }
    }

    /// Sets the associated value.
    pub fn set_column_hidden(&mut self, column: u32, hidden: bool) {
        let entry = self.column_properties.entry(column).or_default();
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
        self.column_properties
            .get(&column)
            .map(|layout| ColumnProperties {
                width: layout.width,
                hidden: layout.hidden,
            })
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
        self.custom_height_overrides.remove(&row);
        let entry = self.row_properties.entry(row).or_insert(RowProperties {
            height: None,
            hidden: false,
        });
        entry.height = Some(height);
        Ok(())
    }

    /// Clears row height.
    pub fn clear_row_height(&mut self, row: u32) {
        self.custom_height_overrides.remove(&row);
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
        // Bind once, even when every row in the worksheet has a descent value.
        if self
            .row_layout_attributes
            .values()
            .any(|attrs| attrs.contains("x14ac:dyDescent"))
        {
            xml.push_str(&format!(r#" xmlns:x14ac="{ROW_DESCENT_NS}""#));
        }
        xml.push('>');
        if let Some(sheet_props) = sheet_properties_xml(
            &self.page_setup,
            self.tab_color,
            self.original_tab_color_xml.as_deref(),
            self.original_outline_properties_xml.as_deref(),
            &self.sheet_property_attributes,
        ) {
            xml.push_str(&sheet_props);
        }
        // Excel can interpret row heights differently when a loaded default
        // sheetView is omitted, even if the explicit row heights are unchanged.
        if self.original_sheet_view_present
            || self.freeze_pane.is_some()
            || !self.show_grid_lines
            || !self.show_row_column_headers
            || !self.show_zeros
            || self.right_to_left
            || self.zoom_scale != 100
        {
            xml.push_str(&format!(
                r#"<sheetViews><sheetView workbookViewId="{}""#,
                self.workbook_view_id
            ));
            xml.push_str(&self.sheet_view_position_attributes);
            if let Some(mode) = &self.sheet_view_mode {
                xml.push_str(&format!(r#" view="{}""#, xml_escape(mode)));
            }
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
            if let Some(pane_xml) = &self.original_pane_xml {
                xml.push_str(pane_xml);
            } else if let Some(pane) = self.freeze_pane {
                xml.push_str(&freeze_pane_xml(pane));
            }
            xml.push_str(&self.sheet_view_selections_xml);
            xml.push_str("</sheetView>");
            xml.push_str(&self.additional_sheet_views_xml);
            xml.push_str("</sheetViews>");
        }
        if let Some(sheet_format) = &self.raw_sheet_format_xml {
            xml.push_str(sheet_format);
        }
        let columns: BTreeSet<_> = self
            .column_properties
            .keys()
            .chain(self.original_column_styles.keys())
            .chain(self.column_outline_attributes.keys())
            .copied()
            .collect();
        if !columns.is_empty() {
            xml.push_str("<cols>");
            let layout = |column: u32| {
                let props = self
                    .column_properties
                    .get(&column)
                    .copied()
                    .unwrap_or_default();
                let style_index = self
                    .original_column_styles
                    .get(&column)
                    .copied()
                    .filter(|index| original_styles.get(*index).is_some());
                let outline = self
                    .column_outline_attributes
                    .get(&column)
                    .map(String::as_str)
                    .unwrap_or_default();
                (props, style_index, outline)
            };
            // Excel often applies a single default style all the way through XFD.
            let mut columns = columns.into_iter().peekable();
            while let Some(first) = columns.next() {
                let state = layout(first);
                let mut last = first;
                while let Some(next) = columns.next_if(|&n| n == last + 1 && layout(n) == state) {
                    last = next;
                }
                xml.push_str(&column_properties_xml(
                    first, last, state.0, state.1, state.2,
                ));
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
        for &row in self.custom_height_overrides.keys() {
            rows.entry(row).or_default();
        }
        for &row in self.original_row_styles.keys() {
            rows.entry(row).or_default();
        }
        for &row in self.row_layout_attributes.keys() {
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
            if let Some(attributes) = self.row_layout_attributes.get(&row) {
                row_attrs.push_str(attributes);
            }
            if let Some(&(index, custom_format)) = self.original_row_styles.get(&row) {
                // Loaded workbooks retain their original stylesheet and indices.
                if original_styles.get(index).is_some() {
                    row_attrs.push_str(&format!(r#" s="{index}""#));
                    if custom_format {
                        row_attrs.push_str(r#" customFormat="1""#);
                    }
                }
            }
            let height = props.and_then(|p| p.height);
            if let Some(value) = height {
                row_attrs.push_str(&format!(r#" ht="{value}""#));
            }
            if self
                .custom_height_overrides
                .get(&row)
                .copied()
                .unwrap_or(height.is_some())
            {
                row_attrs.push_str(r#" customHeight="1""#);
            }
            if props.is_some_and(|p| p.hidden) {
                row_attrs.push_str(r#" hidden="1""#);
            }
            xml.push_str(&format!("<row{row_attrs}>"));
            for column in columns {
                let addr = to_a1_address(row, column);
                let mut cell_attrs = style_attribute_for_cell(
                    (row, column),
                    self.cell_styles.get(&(row, column)),
                    &self.original_cell_style_indices,
                    original_styles,
                    &default_style,
                    style_index_map,
                );
                let has_style = !cell_attrs.is_empty();
                if let Some(index) = self.value_metadata_indices.get(&(row, column)) {
                    cell_attrs.push_str(&format!(r#" vm="{index}""#));
                }
                let value = self
                    .cells
                    .get(&(row, column))
                    .or_else(|| synthetic_table_cells.get(&(row, column)))
                    .unwrap_or(&CellValue::Empty);
                match value {
                    CellValue::String(v) => {
                        if let Some((_, rich_xml)) = self
                            .rich_text_cells
                            .get(&(row, column))
                            .filter(|(original, _)| original == v)
                        {
                            xml.push_str(&format!(
                                "<c r=\"{addr}\"{cell_attrs} t=\"inlineStr\">{rich_xml}</c>"
                            ));
                            continue;
                        }
                        let idx = shared_string_index.get(v).copied().unwrap_or(0);
                        xml.push_str(&format!(
                            "<c r=\"{addr}\"{cell_attrs} t=\"s\"><v>{idx}</v></c>"
                        ));
                    }
                    CellValue::Number(v) => {
                        let v = xlsx_workbook_worksheet_writer::XlsxNumber(*v);
                        xml.push_str(&format!("<c r=\"{addr}\"{cell_attrs}><v>{v}</v></c>"));
                    }
                    CellValue::Bool(v) => {
                        let b = if *v { 1 } else { 0 };
                        xml.push_str(&format!(
                            "<c r=\"{addr}\"{cell_attrs} t=\"b\"><v>{b}</v></c>"
                        ));
                    }
                    CellValue::DateTime(v) => {
                        let serial = self
                            .original_date_serial(row, column, date_system)
                            .unwrap_or_else(|| excel_serial_from_datetime(*v, date_system));
                        if !has_style {
                            cell_attrs.push_str(r#" s="1""#);
                        }
                        let serial = xlsx_workbook_worksheet_writer::XlsxNumber(serial);
                        xml.push_str(&format!("<c r=\"{addr}\"{cell_attrs}><v>{serial}</v></c>"));
                    }
                    CellValue::Formula(v) => {
                        let cell_ref = (row, column);
                        xml.push_str(&format!("<c r=\"{addr}\""));
                        xml.push_str(&cell_attrs);
                        let imported = self.imported_formulas.get(&cell_ref);
                        if let Some(ImportedFormula::Array {
                            metadata_index: Some(index),
                            ..
                        }) = imported
                        {
                            xml.push_str(&format!(r#" cm="{index}""#));
                        }
                        if let Some(cached) = self.formula_cached_values.get(&cell_ref) {
                            match cached {
                                CellValue::Bool(_) => xml.push_str(r#" t="b""#),
                                CellValue::String(_) => xml.push_str(r#" t="str""#),
                                CellValue::Error(_) => xml.push_str(r#" t="e""#),
                                CellValue::DateTime(_) => {
                                    if !has_style {
                                        xml.push_str(r#" s="1""#);
                                    }
                                }
                                _ => {}
                            }
                        } else if let Some(kind) = self.uncached_formula_types.get(&cell_ref) {
                            xml.push_str(&format!(r#" t="{kind}""#));
                        }
                        xml.push('>');
                        // Data tables use formula attributes instead of expression text.
                        // Ordinary formulas must not emit an empty <f></f> element.
                        match imported {
                            Some(ImportedFormula::DataTable(attributes)) => {
                                xml.push_str(&format!("<f{attributes}/>"));
                            }
                            Some(ImportedFormula::Array { attributes, .. }) => {
                                xml.push_str(&format!("<f{attributes}>{}</f>", xml_escape(v)));
                            }
                            // Array dependents can carry a calculation flag without an expression.
                            Some(ImportedFormula::CalculateCell) if v.is_empty() => {
                                xml.push_str(r#"<f ca="1"/>"#);
                            }
                            Some(ImportedFormula::CalculateCell) | None => {
                                if !v.is_empty() {
                                    let attrs = if imported.is_some() { r#" ca="1""# } else { "" };
                                    xml.push_str(&format!("<f{attrs}>{}</f>", xml_escape(v)));
                                }
                            }
                        }
                        if let Some(cached) = self.formula_cached_values.get(&cell_ref) {
                            let serial = self.original_date_serial(row, column, date_system);
                            xml.push_str(&formula_cached_value_xml(cached, date_system, serial));
                        }
                        xml.push_str("</c>");
                    }
                    CellValue::Error(v) => {
                        xml.push_str(&format!(
                            "<c r=\"{addr}\"{cell_attrs} t=\"e\"><v>{}</v></c>",
                            xml_escape(v)
                        ));
                    }
                    CellValue::Empty => {
                        xml.push_str(&format!("<c r=\"{addr}\"{cell_attrs}/>"));
                    }
                }
            }
            xml.push_str("</row>");
        }
        xml.push_str("</sheetData>");
        if let Some(calc) = &self.sheet_calc_properties_xml {
            xml.push_str(calc);
        }

        if let Some((_, original)) = self
            .original_sheet_protection
            .as_ref()
            .filter(|(state, _)| Some(*state) == self.protection)
        {
            xml.push_str(original);
        } else if let Some(protection) = self.protection.and_then(worksheet_protection_xml) {
            xml.push_str(&protection);
        }
        if let Some(ranges) = &self.protected_ranges_xml {
            xml.push_str(ranges);
        }
        if let Some(scenarios) = &self.scenarios_xml {
            xml.push_str(scenarios);
        }
        if let Some(auto_filter) = auto_filter_xml(&self.auto_filter) {
            xml.push_str(&auto_filter);
        }
        if let Some(sort_state) = &self.sheet_sort_state_xml {
            xml.push_str(sort_state);
        }
        if let Some(consolidate) = &self.data_consolidate_xml {
            xml.push_str(consolidate);
        }

        if let Some(views) = &self.custom_sheet_views_xml {
            xml.push_str(views);
        }
        if !self.merged_ranges.is_empty() {
            xml.push_str(&format!(
                "<mergeCells count=\"{}\">",
                self.merged_ranges.len()
            ));
            for range in &self.merged_ranges {
                let start = to_a1_address(range.start.row, range.start.column);
                if range.start == range.end {
                    xml.push_str(&format!(r#"<mergeCell ref="{start}"/>"#));
                } else {
                    let end = to_a1_address(range.end.row, range.end.column);
                    xml.push_str(&format!(r#"<mergeCell ref="{start}:{end}"/>"#));
                }
            }
            xml.push_str("</mergeCells>");
        }
        if let Some(properties) = &self.phonetic_properties_xml {
            xml.push_str(properties);
        }

        if let Some(conditional_formatting) =
            conditional_formatting_xml(self, differential_style_index_map)
        {
            xml.push_str(&conditional_formatting);
        }
        if let Some(data_validations) = data_validations_xml(self, false) {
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
        if let Some(properties) = &self.custom_properties_xml {
            xml.push_str(properties);
        }
        if let Some(watches) = &self.cell_watches_xml {
            xml.push_str(watches);
        }
        if let Some(errors) = &self.ignored_errors_xml {
            xml.push_str(errors);
        }
        if let Some(drawing) = worksheet_drawing_xml(self) {
            xml.push_str(&drawing);
        }
        // CT_Worksheet requires legacyDrawing before tableParts.
        if let Some(legacy_drawing) = worksheet_legacy_drawing_xml(self) {
            xml.push_str(&legacy_drawing);
        }
        if let Some(id) = &self.header_footer_drawing_id {
            xml.push_str(&format!(r#"<legacyDrawingHF r:id="{}"/>"#, xml_escape(id)));
        }
        xml.push_str(&self.raw_objects_xml);
        if let Some(items) = &self.web_publish_items_xml {
            xml.push_str(items);
        }
        if let Some(table_parts) = worksheet_table_parts_xml(self) {
            xml.push_str(&table_parts);
        }
        let sparklines = worksheet_sparklines_xml(self);
        let format_extensions =
            xlsx_workbook_conditional_formatting::conditional_formatting_extensions_xml(self);
        let extended_validations = data_validations_xml(self, true);
        if sparklines.is_some()
            || !format_extensions.is_empty()
            || extended_validations.is_some()
            || !self.preserved_extensions_xml.is_empty()
        {
            xml.push_str("<extLst>");
            xml.push_str(&format_extensions);
            if let Some(validations) = extended_validations {
                xml.push_str(&validations);
            }
            xml.push_str(sparklines.as_deref().unwrap_or_default());
            xml.push_str(&self.preserved_extensions_xml);
            xml.push_str("</extLst>");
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
