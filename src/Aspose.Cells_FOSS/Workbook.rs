use super::*;

#[derive(Debug, Clone, PartialEq)]
/// Represents the root spreadsheet object used to create, load, modify, and save an XLSX workbook.
pub struct Workbook {
    pub(crate) worksheets: Vec<Worksheet>,
    pub(crate) default_style: Rc<RefCell<CellStyle>>,
    pub(crate) date_system: DateSystem,
    pub(crate) display_culture: String,
    pub(crate) protection: Option<WorkbookProtection>,
    pub(crate) defined_names: Vec<DefinedNameData>,
    pub(crate) properties: WorkbookProperties,
    pub(crate) document_properties: DocumentProperties,
    pub(crate) original_document_properties: DocumentProperties,
    pub(crate) raw_core_properties_xml: Option<String>,
    pub(crate) raw_extended_properties_xml: Option<String>,
    pub(crate) web_extension_taskpanes_path: Option<String>,
    pub(crate) custom_ui_relationships: Vec<RelationshipRecord>,
    pub(crate) raw_theme_xml: Option<String>,
    pub(crate) original_theme_relationship_id: Option<String>,
    pub(crate) original_styles_relationship_id: Option<String>,
    pub(crate) original_shared_strings_relationship_id: Option<String>,
    pub(crate) raw_file_version_xml: Option<String>,
    pub(crate) raw_file_sharing_xml: Option<String>,
    pub(crate) web_publishing_xml: Option<String>,
    pub(crate) smart_tag_properties_xml: Option<String>,
    pub(crate) ole_size_xml: Option<String>,
    pub(crate) file_recovery_xml: Option<String>,
    pub(crate) raw_external_link_base_xml: Option<String>,
    pub(crate) raw_external_references_xml: Option<String>,
    pub(crate) raw_pivot_caches_xml: Option<String>,
    pub(crate) custom_workbook_views_xml: Option<String>,
    pub(crate) global_builtin_names_xml: String,
    pub(crate) raw_workbook_extensions_xml: Option<String>,
    pub(crate) preserved_workbook_relationships: Vec<RelationshipRecord>,
    pub(crate) preserved_package_parts: Vec<PreservedPackagePart>,
    pub(crate) raw_styles_xml: Option<String>,
    pub(crate) original_styles: Vec<CellStyle>,
    pub(crate) original_differential_styles: Vec<CellStyle>,
    pub(crate) load_diagnostics: LoadDiagnostics,
}

impl Default for Workbook {
    fn default() -> Self {
        Self::new()
    }
}

impl Workbook {
    fn ensure_supported_load_format(options: &LoadOptions) -> Result<(), CellsError> {
        match options.load_format {
            LoadFormat::Auto | LoadFormat::Xlsx => Ok(()),
        }
    }

    fn ensure_supported_save_format(options: &SaveOptions) -> Result<(), CellsError> {
        match options.save_format {
            SaveFormat::Xlsx => Ok(()),
        }
    }

    fn validate_for_save_options(&self, options: &SaveOptions) -> Result<(), CellsError> {
        Self::ensure_supported_save_format(options)?;
        if options.validate_before_save {
            self.validate_for_save()?;
        }
        Ok(())
    }

    fn validate_for_save(&self) -> Result<(), CellsError> {
        self.validate_defined_names()?;
        self.validate_charts_for_save()?;
        self.validate_chartsheets_for_save()?;
        self.validate_tables_for_save()?;
        self.validate_load_diagnostics_for_save()?;
        Ok(())
    }

    /// Rejects table totals rows that Excel would treat as corrupt.
    ///
    /// A cell in a table's totals row may only hold a formula when its column
    /// declares a totals calculation (`set_totals_calculation`) or a custom
    /// totals formula (`set_totals_row_formula`); in that case the library
    /// synthesizes the required structured `SUBTOTAL` expression. A bare
    /// formula such as `=SUM(D2:D5)` left in the totals row makes Excel refuse
    /// to open the workbook, so surface it as a clear error during save rather
    /// than emitting an unreadable file.
    fn validate_tables_for_save(&self) -> Result<(), CellsError> {
        for worksheet in &self.worksheets {
            for table in &worksheet.tables {
                if !table.show_totals {
                    continue;
                }
                let totals_row = table.end_row;
                for (offset, column) in table.columns.iter().enumerate() {
                    if column.totals_calculation != TotalsCalculation::None
                        || !column.totals_row_formula.is_empty()
                    {
                        continue;
                    }
                    let coord = (totals_row, table.start_column + offset as u32);
                    if matches!(worksheet.cells.get(&coord), Some(CellValue::Formula(_))) {
                        return Err(CellsError::InvalidInput(format!(
                            "Table '{}' has a formula in totals-row cell {} for column '{}', but the column declares no totals calculation. Excel would reject this workbook. Call set_totals_calculation or set_totals_row_formula on the column so a structured SUBTOTAL is written, or clear the cell.",
                            table.display_name,
                            to_a1_address(coord.0, coord.1),
                            column.name,
                        )));
                    }
                }
            }
        }
        Ok(())
    }

    pub(crate) fn validate_defined_names(&self) -> Result<(), CellsError> {
        let mut seen = std::collections::HashSet::with_capacity(self.defined_names.len());
        for defined_name in &self.defined_names {
            self.ensure_valid_defined_name_scope(defined_name.local_sheet_index)?;
            if !seen.insert((
                defined_name.local_sheet_index,
                defined_name.name.to_ascii_lowercase(),
            )) {
                return Err(CellsError::InvalidInput(
                    "Defined name already exists in the same scope.".to_string(),
                ));
            }
        }
        Ok(())
    }

    fn validate_charts_for_save(&self) -> Result<(), CellsError> {
        for worksheet in &self.worksheets {
            for chart in &worksheet.charts {
                if chart.drawing_relationship_id.trim().is_empty() {
                    return Err(CellsError::InvalidInput(
                        "Chart drawing relationship id cannot be empty during save.".to_string(),
                    ));
                }
            }
        }
        Ok(())
    }

    fn validate_load_diagnostics_for_save(&self) -> Result<(), CellsError> {
        let lossy_issue = self
            .load_diagnostics
            .issues()
            .iter()
            .find(|issue| issue.data_loss_risk);
        if let Some(issue) = lossy_issue {
            return Err(CellsError::InvalidInput(format!(
                "Cannot save workbook because loading detected unsupported content that would cause data loss: {}",
                issue.message
            )));
        }
        Ok(())
    }

    fn validate_chartsheets_for_save(&self) -> Result<(), CellsError> {
        for worksheet in &self.worksheets {
            if worksheet.chartsheet_data.is_none() {
                continue;
            }
            let has_worksheet_content = worksheet.tab_color.is_some()
                || !worksheet.show_grid_lines
                || !worksheet.show_row_column_headers
                || !worksheet.show_zeros
                || worksheet.right_to_left
                || worksheet.zoom_scale != 100
                || !worksheet.cells.is_empty()
                || !worksheet.cell_styles.is_empty()
                || !worksheet.cell_borders.is_empty()
                || !worksheet.formula_cached_values.is_empty()
                || !worksheet.column_properties.is_empty()
                || !worksheet.row_properties.is_empty()
                || worksheet.freeze_pane.is_some()
                || worksheet.protection.is_some()
                || worksheet.page_setup != PageSetup::new()
                || worksheet.auto_filter != AutoFilterData::default()
                || !worksheet.hyperlinks.is_empty()
                || !worksheet.comments.is_empty()
                || !worksheet.pictures.is_empty()
                || !worksheet.shapes.is_empty()
                || !worksheet.charts.is_empty()
                || !worksheet.tables.is_empty()
                || !worksheet.sparkline_groups.is_empty()
                || !worksheet.validations.is_empty()
                || !worksheet.conditional_formattings.is_empty()
                || !worksheet.merged_ranges.is_empty();
            if has_worksheet_content {
                return Err(CellsError::InvalidInput(format!(
                    "Chartsheet '{}' cannot be saved after worksheet-style edits because chartsheet editing is not supported yet.",
                    worksheet.get_name()
                )));
            }
        }
        Ok(())
    }

    /// Initializes a new instance.
    pub fn new() -> Self {
        let default_style = Rc::new(RefCell::new(CellStyle::default()));
        Self {
            worksheets: vec![Worksheet::new_named("Sheet1", default_style.clone())],
            default_style,
            date_system: DateSystem::Windows1900,
            display_culture: "InvariantCulture".to_string(),
            protection: None,
            defined_names: Vec::new(),
            properties: WorkbookProperties::default(),
            document_properties: DocumentProperties::default(),
            original_document_properties: DocumentProperties::default(),
            raw_core_properties_xml: None,
            raw_extended_properties_xml: None,
            web_extension_taskpanes_path: None,
            custom_ui_relationships: Vec::new(),
            raw_theme_xml: None,
            original_theme_relationship_id: None,
            original_styles_relationship_id: None,
            original_shared_strings_relationship_id: None,
            raw_file_version_xml: None,
            raw_file_sharing_xml: None,
            web_publishing_xml: None,
            smart_tag_properties_xml: None,
            ole_size_xml: None,
            file_recovery_xml: None,
            raw_external_link_base_xml: None,
            raw_external_references_xml: None,
            raw_pivot_caches_xml: None,
            custom_workbook_views_xml: None,
            global_builtin_names_xml: String::new(),
            raw_workbook_extensions_xml: None,
            preserved_workbook_relationships: Vec::new(),
            preserved_package_parts: Vec::new(),
            raw_styles_xml: None,
            original_styles: Vec::new(),
            original_differential_styles: Vec::new(),
            load_diagnostics: LoadDiagnostics::default(),
        }
    }

    /// Adds an item.
    pub fn add_worksheet(&mut self, name: impl Into<String>) -> Result<usize, CellsError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(CellsError::InvalidSheetName);
        }
        if self
            .worksheets
            .iter()
            .any(|worksheet| worksheet.get_name().eq_ignore_ascii_case(&name))
        {
            return Err(CellsError::InvalidSheetName);
        }

        let mut worksheet = Worksheet::new_named(name, self.default_style.clone());
        worksheet.set_display_culture(self.display_culture.clone());
        self.worksheets.push(worksheet);
        Ok(self.worksheets.len() - 1)
    }

    /// Gets the worksheet with the specified name.
    pub fn worksheet(&self, name: &str) -> Result<&Worksheet, CellsError> {
        self.worksheets
            .iter()
            .find(|sheet| sheet.name.eq_ignore_ascii_case(name))
            .ok_or_else(|| CellsError::SheetNotFound(name.to_string()))
    }

    /// Gets the worksheet with the specified name, returning a `CellsException` on failure.
    pub fn worksheet_or_cells_exception(&self, name: &str) -> Result<&Worksheet, CellsException> {
        self.worksheet(name).map_err(Into::into)
    }

    /// Gets the worksheet at the specified zero-based index.
    pub fn worksheet_at(&self, index: usize) -> Result<&Worksheet, CellsError> {
        self.worksheets
            .get(index)
            .ok_or(CellsError::WorksheetIndexOutOfRange(index))
    }

    /// Gets the worksheet at the specified zero-based index, returning a `CellsException` on failure.
    pub fn worksheet_at_or_cells_exception(
        &self,
        index: usize,
    ) -> Result<&Worksheet, CellsException> {
        self.worksheet_at(index).map_err(Into::into)
    }

    pub(crate) fn worksheets(&self) -> &[Worksheet] {
        &self.worksheets
    }

    /// Gets the worksheets in workbook order.
    pub fn get_worksheets(&self) -> Worksheets<'_> {
        self.worksheets_collection()
    }

    pub(crate) fn worksheets_collection(&self) -> Worksheets<'_> {
        Worksheets::from_read(self)
    }

    /// Gets the associated value.
    pub fn get_worksheets_mut(&mut self) -> WorksheetsMut<'_> {
        WorksheetsMut::from_write(self)
    }

    pub(crate) fn worksheet_count(&self) -> usize {
        self.worksheets.len()
    }

    pub(crate) fn date_system(&self) -> DateSystem {
        self.date_system
    }

    /// Gets workbook-level settings such as the date system and display culture.
    pub fn settings(&self) -> WorkbookSettings {
        WorkbookSettings {
            date_system: self.date_system,
            display_culture: self.display_culture.clone(),
        }
    }

    /// Gets workbook-level settings such as the date system and display culture.
    pub fn get_settings(&self) -> WorkbookSettings {
        self.settings()
    }

    /// Sets workbook-level settings such as the date system and display culture.
    pub fn set_settings(&mut self, settings: WorkbookSettings) {
        self.date_system = settings.date_system;
        self.display_culture = settings.display_culture.clone();
        for worksheet in &mut self.worksheets {
            worksheet.set_display_culture(self.display_culture.clone());
        }
    }

    /// Protects the current object.
    pub fn protect(&mut self) {
        self.get_protection_mut().set_lock_structure(true);
    }

    /// Removes protection from the current object.
    pub fn unprotect(&mut self) {
        self.get_protection_mut().reset();
    }

    /// Gets the associated value.
    pub fn protection(&self) -> WorkbookProtection {
        self.protection.clone().unwrap_or_default()
    }

    /// Gets the associated value.
    pub fn get_protection(&self) -> WorkbookProtection {
        self.protection()
    }

    /// Gets the associated value.
    pub fn protection_mut(&mut self) -> &mut WorkbookProtection {
        self.get_protection_mut()
    }

    /// Gets the associated value.
    pub fn get_protection_mut(&mut self) -> &mut WorkbookProtection {
        self.protection
            .get_or_insert_with(WorkbookProtection::default)
    }

    /// Returns whether protected.
    pub fn is_protected(&self) -> bool {
        self.protection().get_is_protected()
    }

    /// Gets workbook metadata and view settings exposed by the supported public API.
    pub fn properties(&self) -> &WorkbookProperties {
        &self.properties
    }

    /// Gets workbook metadata and view settings exposed by the supported public API.
    pub fn get_properties(&self) -> &WorkbookProperties {
        self.properties()
    }

    /// Gets the associated value.
    pub fn get_properties_mut(&mut self) -> &mut WorkbookProperties {
        &mut self.properties
    }

    /// Gets the document properties facade for core and extended metadata.
    pub fn document_properties(&self) -> &DocumentProperties {
        &self.document_properties
    }

    /// Gets the document properties facade for core and extended metadata.
    pub fn get_document_properties(&self) -> &DocumentProperties {
        self.document_properties()
    }

    /// Gets the associated value.
    pub fn get_document_properties_mut(&mut self) -> &mut DocumentProperties {
        &mut self.document_properties
    }

    /// Gets the workbook-defined names collection.
    pub fn defined_names(&mut self) -> DefinedNameCollection<'_> {
        DefinedNameCollection { workbook: self }
    }

    /// Gets the workbook-defined names collection.
    pub fn get_defined_names(&mut self) -> DefinedNameCollection<'_> {
        self.defined_names()
    }

    /// Gets diagnostics collected while loading the current workbook.
    pub fn load_diagnostics(&self) -> &LoadDiagnostics {
        &self.load_diagnostics
    }

    /// Gets diagnostics collected while loading the current workbook.
    pub fn get_load_diagnostics(&self) -> &LoadDiagnostics {
        self.load_diagnostics()
    }

    /// Loads a workbook.
    pub fn load_xlsx(path: impl AsRef<Path>) -> Result<Self, CellsError> {
        Self::load_xlsx_with_options(path, &LoadOptions::default())
    }

    /// Opens an existing workbook.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, CellsError> {
        Self::load_xlsx(path)
    }

    /// Opens an existing workbook.
    pub fn open_with_options(
        path: impl AsRef<Path>,
        options: &LoadOptions,
    ) -> Result<Self, CellsError> {
        Self::load_xlsx_with_options(path, options)
    }

    /// Loads a workbook.
    pub fn load_xlsx_with_options(
        path: impl AsRef<Path>,
        options: &LoadOptions,
    ) -> Result<Self, CellsError> {
        Self::ensure_supported_load_format(options)?;
        load_workbook(path)
    }

    pub(crate) fn load_xlsx_from_reader<R: Read + Seek>(reader: R) -> Result<Self, CellsError> {
        Self::load_xlsx_from_reader_with_options(reader, &LoadOptions::default())
    }

    /// Loads an existing workbook from a stream using default load options.
    pub fn load_xlsx_from_stream<R: Read + Seek>(stream: R) -> Result<Self, CellsError> {
        Self::load_xlsx_from_reader(stream)
    }

    pub(crate) fn open_from_reader<R: Read + Seek>(reader: R) -> Result<Self, CellsError> {
        Self::load_xlsx_from_reader(reader)
    }

    /// Opens an existing workbook from a stream using default load options.
    pub fn open_from_stream<R: Read + Seek>(stream: R) -> Result<Self, CellsError> {
        Self::open_from_reader(stream)
    }

    pub(crate) fn open_from_reader_with_options<R: Read + Seek>(
        reader: R,
        options: &LoadOptions,
    ) -> Result<Self, CellsError> {
        Self::load_xlsx_from_reader_with_options(reader, options)
    }

    /// Opens an existing workbook from a stream using explicit load options.
    pub fn open_from_stream_with_options<R: Read + Seek>(
        stream: R,
        options: &LoadOptions,
    ) -> Result<Self, CellsError> {
        Self::open_from_reader_with_options(stream, options)
    }

    pub(crate) fn load_xlsx_from_reader_or_workbook_load_exception<R: Read + Seek>(
        reader: R,
    ) -> Result<Self, WorkbookLoadException> {
        Self::load_xlsx_from_reader(reader).map_err(Into::into)
    }

    /// Loads an existing workbook from a stream using default load options.
    pub fn load_xlsx_from_stream_or_workbook_load_exception<R: Read + Seek>(
        stream: R,
    ) -> Result<Self, WorkbookLoadException> {
        Self::load_xlsx_from_reader_or_workbook_load_exception(stream)
    }

    pub(crate) fn load_xlsx_from_reader_with_options<R: Read + Seek>(
        reader: R,
        options: &LoadOptions,
    ) -> Result<Self, CellsError> {
        Self::ensure_supported_load_format(options)?;
        load_workbook_from_reader(reader)
    }

    /// Loads an existing workbook from a stream using explicit load options.
    pub fn load_xlsx_from_stream_with_options<R: Read + Seek>(
        stream: R,
        options: &LoadOptions,
    ) -> Result<Self, CellsError> {
        Self::load_xlsx_from_reader_with_options(stream, options)
    }

    /// Loads a workbook.
    pub fn load_xlsx_from_bytes(bytes: &[u8]) -> Result<Self, CellsError> {
        Self::load_xlsx_from_bytes_with_options(bytes, &LoadOptions::default())
    }

    /// Loads a workbook.
    pub fn load_xlsx_from_bytes_or_workbook_load_exception(
        bytes: &[u8],
    ) -> Result<Self, WorkbookLoadException> {
        Self::load_xlsx_from_bytes(bytes).map_err(Into::into)
    }

    /// Loads a workbook.
    pub fn load_xlsx_from_bytes_with_options(
        bytes: &[u8],
        options: &LoadOptions,
    ) -> Result<Self, CellsError> {
        Self::ensure_supported_load_format(options)?;
        load_workbook_from_reader(std::io::Cursor::new(bytes))
    }

    /// Saves the workbook.
    pub fn save_xlsx(&self, path: impl AsRef<Path>) -> Result<(), CellsError> {
        self.save_xlsx_with_options(path, &SaveOptions::default())
    }

    /// Saves the workbook to a stream using explicit save options.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), CellsError> {
        self.save_xlsx(path)
    }

    /// Saves the workbook.
    pub fn save_with_format(
        &self,
        path: impl AsRef<Path>,
        format: SaveFormat,
    ) -> Result<(), CellsError> {
        self.save_xlsx_with_format(path, format)
    }

    /// Saves the workbook.
    pub fn save_with_options(
        &self,
        path: impl AsRef<Path>,
        options: &SaveOptions,
    ) -> Result<(), CellsError> {
        self.save_xlsx_with_options(path, options)
    }

    /// Saves the workbook.
    pub fn save_xlsx_with_format(
        &self,
        path: impl AsRef<Path>,
        format: SaveFormat,
    ) -> Result<(), CellsError> {
        self.save_xlsx_with_options(
            path,
            &SaveOptions {
                save_format: format,
                ..SaveOptions::default()
            },
        )
    }

    /// Saves the workbook.
    pub fn save_xlsx_with_options(
        &self,
        path: impl AsRef<Path>,
        options: &SaveOptions,
    ) -> Result<(), CellsError> {
        self.validate_for_save_options(options)?;
        save_workbook(self, path)
    }

    pub(crate) fn save_xlsx_to_writer<W: Write + Seek>(&self, writer: W) -> Result<(), CellsError> {
        self.save_xlsx_to_writer_with_options(writer, &SaveOptions::default())
    }

    /// Saves the workbook to a stream using default save options.
    pub fn save_xlsx_to_stream<W: Write + Seek>(&self, stream: W) -> Result<(), CellsError> {
        self.save_xlsx_to_writer(stream)
    }

    pub(crate) fn save_to_writer_with_format<W: Write + Seek>(
        &self,
        writer: W,
        format: SaveFormat,
    ) -> Result<(), CellsError> {
        self.save_xlsx_to_writer_with_format(writer, format)
    }

    /// Saves the workbook to a stream using the specified save format.
    pub fn save_to_stream_with_format<W: Write + Seek>(
        &self,
        stream: W,
        format: SaveFormat,
    ) -> Result<(), CellsError> {
        self.save_to_writer_with_format(stream, format)
    }

    pub(crate) fn save_to_writer_with_options<W: Write + Seek>(
        &self,
        writer: W,
        options: &SaveOptions,
    ) -> Result<(), CellsError> {
        self.save_xlsx_to_writer_with_options(writer, options)
    }

    /// Saves the workbook to a stream using explicit save options.
    pub fn save_to_stream_with_options<W: Write + Seek>(
        &self,
        stream: W,
        options: &SaveOptions,
    ) -> Result<(), CellsError> {
        self.save_to_writer_with_options(stream, options)
    }

    pub(crate) fn save_xlsx_to_writer_or_workbook_save_exception<W: Write + Seek>(
        &self,
        writer: W,
    ) -> Result<(), WorkbookSaveException> {
        self.save_xlsx_to_writer(writer).map_err(Into::into)
    }

    /// Saves the workbook to a stream and wraps failures in `WorkbookSaveException`.
    pub fn save_xlsx_to_stream_or_workbook_save_exception<W: Write + Seek>(
        &self,
        stream: W,
    ) -> Result<(), WorkbookSaveException> {
        self.save_xlsx_to_writer_or_workbook_save_exception(stream)
    }

    pub(crate) fn save_xlsx_to_writer_with_format<W: Write + Seek>(
        &self,
        writer: W,
        format: SaveFormat,
    ) -> Result<(), CellsError> {
        self.save_xlsx_to_writer_with_options(
            writer,
            &SaveOptions {
                save_format: format,
                ..SaveOptions::default()
            },
        )
    }

    /// Saves the workbook to a stream using the specified save format.
    pub fn save_xlsx_to_stream_with_format<W: Write + Seek>(
        &self,
        stream: W,
        format: SaveFormat,
    ) -> Result<(), CellsError> {
        self.save_xlsx_to_writer_with_format(stream, format)
    }

    pub(crate) fn save_xlsx_to_writer_with_options<W: Write + Seek>(
        &self,
        writer: W,
        options: &SaveOptions,
    ) -> Result<(), CellsError> {
        self.validate_for_save_options(options)?;
        save_workbook_to_writer(self, writer)
    }

    /// Saves the workbook to a stream using explicit save options.
    pub fn save_xlsx_to_stream_with_options<W: Write + Seek>(
        &self,
        stream: W,
        options: &SaveOptions,
    ) -> Result<(), CellsError> {
        self.save_xlsx_to_writer_with_options(stream, options)
    }

    /// Saves the workbook.
    pub fn save_xlsx_to_bytes(&self) -> Result<Vec<u8>, CellsError> {
        self.save_xlsx_to_bytes_with_options(&SaveOptions::default())
    }

    /// Saves the workbook.
    pub fn save_xlsx_to_bytes_or_workbook_save_exception(
        &self,
    ) -> Result<Vec<u8>, WorkbookSaveException> {
        self.save_xlsx_to_bytes().map_err(Into::into)
    }

    /// Saves the workbook.
    pub fn save_xlsx_to_bytes_with_format(
        &self,
        format: SaveFormat,
    ) -> Result<Vec<u8>, CellsError> {
        self.save_xlsx_to_bytes_with_options(&SaveOptions {
            save_format: format,
            ..SaveOptions::default()
        })
    }

    /// Saves the workbook.
    pub fn save_xlsx_to_bytes_with_options(
        &self,
        options: &SaveOptions,
    ) -> Result<Vec<u8>, CellsError> {
        self.validate_for_save_options(options)?;
        let mut cursor = std::io::Cursor::new(Vec::<u8>::new());
        save_workbook_to_writer(self, &mut cursor)?;
        Ok(cursor.into_inner())
    }

    /// Releases resources associated with the workbook instance.
    pub fn dispose(&mut self) {}

    pub(crate) fn ensure_valid_defined_name_scope(
        &self,
        local_sheet_index: Option<usize>,
    ) -> Result<(), CellsError> {
        if let Some(index) = local_sheet_index {
            if index >= self.worksheets.len() {
                return Err(CellsError::IndexOutOfRange(
                    "Defined name local sheet index was out of range.".to_string(),
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn ensure_unique_defined_name(
        &self,
        current_index: Option<usize>,
        name: &str,
        local_sheet_index: Option<usize>,
    ) -> Result<(), CellsError> {
        for (index, existing) in self.defined_names.iter().enumerate() {
            if current_index == Some(index) {
                continue;
            }
            if existing.name.eq_ignore_ascii_case(name)
                && DefinedNameUtility::same_scope(
                    existing.local_sheet_index.map(|value| value as i32),
                    local_sheet_index.map(|value| value as i32),
                )
            {
                return Err(CellsError::InvalidInput(
                    "Defined name already exists in the same scope.".to_string(),
                ));
            }
        }
        Ok(())
    }
}
