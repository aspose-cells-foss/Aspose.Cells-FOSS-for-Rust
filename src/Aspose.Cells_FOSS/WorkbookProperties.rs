use super::*;

#[derive(Debug, Clone, PartialEq, Default)]
/// Represents workbook properties.
pub struct WorkbookProperties {
    pub(crate) code_name: String,
    pub(crate) date_compatibility: Option<bool>,
    pub(crate) show_objects: String,
    pub(crate) filter_privacy: bool,
    pub(crate) show_border_unselected_tables: bool,
    pub(crate) show_ink_annotation: Option<bool>,
    pub(crate) backup_file: bool,
    pub(crate) save_external_link_values: Option<bool>,
    pub(crate) refresh_all_connections: Option<bool>,
    pub(crate) update_links: String,
    pub(crate) hide_pivot_field_list: bool,
    pub(crate) default_theme_version: Option<u32>,
    pub(crate) auto_compress_pictures: Option<bool>,
    pub(crate) view: WorkbookView,
    pub(crate) calculation: CalculationProperties,
}

impl WorkbookProperties {
    /// Gets the code name.
    pub fn code_name(&self) -> &str {
        self.get_code_name()
    }

    /// Gets the code name.
    pub fn get_code_name(&self) -> &str {
        &self.code_name
    }

    /// Sets the code name.
    pub fn set_code_name(&mut self, value: impl Into<String>) {
        self.code_name = value.into();
    }

    /// Gets the show objects.
    pub fn show_objects(&self) -> &str {
        self.get_show_objects()
    }

    /// Gets the show objects.
    pub fn get_show_objects(&self) -> &str {
        if self.show_objects.is_empty() {
            "all"
        } else {
            &self.show_objects
        }
    }

    /// Sets the show objects.
    pub fn set_show_objects(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        self.show_objects = normalize_show_objects(value)?;
        Ok(())
    }

    /// Gets a value indicating whether filter privacy.
    pub fn filter_privacy(&self) -> bool {
        self.get_filter_privacy()
    }

    /// Gets a value indicating whether filter privacy.
    pub fn get_filter_privacy(&self) -> bool {
        self.filter_privacy
    }

    /// Sets a value indicating whether filter privacy.
    pub fn set_filter_privacy(&mut self, value: bool) {
        self.filter_privacy = value;
    }

    /// Gets a value indicating whether show border unselected tables.
    pub fn show_border_unselected_tables(&self) -> bool {
        self.get_show_border_unselected_tables()
    }

    /// Gets a value indicating whether show border unselected tables.
    pub fn get_show_border_unselected_tables(&self) -> bool {
        self.show_border_unselected_tables
    }

    /// Sets a value indicating whether show border unselected tables.
    pub fn set_show_border_unselected_tables(&mut self, value: bool) {
        self.show_border_unselected_tables = value;
    }

    /// Gets a value indicating whether show ink annotation.
    pub fn show_ink_annotation(&self) -> bool {
        self.get_show_ink_annotation()
    }

    /// Gets a value indicating whether show ink annotation.
    pub fn get_show_ink_annotation(&self) -> bool {
        self.show_ink_annotation.unwrap_or(true)
    }

    /// Sets a value indicating whether show ink annotation.
    pub fn set_show_ink_annotation(&mut self, value: bool) {
        self.show_ink_annotation = Some(value);
    }

    /// Gets a value indicating whether backup file.
    pub fn backup_file(&self) -> bool {
        self.get_backup_file()
    }

    /// Gets a value indicating whether backup file.
    pub fn get_backup_file(&self) -> bool {
        self.backup_file
    }

    /// Sets a value indicating whether backup file.
    pub fn set_backup_file(&mut self, value: bool) {
        self.backup_file = value;
    }

    /// Saves the workbook.
    pub fn save_external_link_values(&self) -> bool {
        self.get_save_external_link_values()
    }

    /// Gets a value indicating whether save external link values.
    pub fn get_save_external_link_values(&self) -> bool {
        self.save_external_link_values.unwrap_or(true)
    }

    /// Sets a value indicating whether save external link values.
    pub fn set_save_external_link_values(&mut self, value: bool) {
        self.save_external_link_values = Some(value);
    }

    /// Gets the update links.
    pub fn update_links(&self) -> &str {
        self.get_update_links()
    }

    /// Gets the update links.
    pub fn get_update_links(&self) -> &str {
        if self.update_links.is_empty() {
            "userSet"
        } else {
            &self.update_links
        }
    }

    /// Sets the update links.
    pub fn set_update_links(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        self.update_links = normalize_update_links(value)?;
        Ok(())
    }

    /// Gets a value indicating whether hide pivot field list.
    pub fn hide_pivot_field_list(&self) -> bool {
        self.get_hide_pivot_field_list()
    }

    /// Gets a value indicating whether hide pivot field list.
    pub fn get_hide_pivot_field_list(&self) -> bool {
        self.hide_pivot_field_list
    }

    /// Sets a value indicating whether hide pivot field list.
    pub fn set_hide_pivot_field_list(&mut self, value: bool) {
        self.hide_pivot_field_list = value;
    }

    /// Gets the default theme version.
    pub fn default_theme_version(&self) -> Option<u32> {
        self.get_default_theme_version()
    }

    /// Gets the default theme version.
    pub fn get_default_theme_version(&self) -> Option<u32> {
        self.default_theme_version
    }

    /// Sets the default theme version.
    pub fn set_default_theme_version(&mut self, value: Option<u32>) {
        self.default_theme_version = value;
    }

    /// Gets the view.
    pub fn view(&self) -> &WorkbookView {
        self.get_view()
    }

    /// Gets the view.
    pub fn get_view(&self) -> &WorkbookView {
        &self.view
    }

    /// Gets the associated value.
    pub fn view_mut(&mut self) -> &mut WorkbookView {
        self.get_view_mut()
    }

    /// Gets the associated value.
    pub fn get_view_mut(&mut self) -> &mut WorkbookView {
        &mut self.view
    }

    /// Gets the calculation.
    pub fn calculation(&self) -> &CalculationProperties {
        self.get_calculation()
    }

    /// Gets the calculation.
    pub fn get_calculation(&self) -> &CalculationProperties {
        &self.calculation
    }

    /// Gets the associated value.
    pub fn calculation_mut(&mut self) -> &mut CalculationProperties {
        self.get_calculation_mut()
    }

    /// Gets the associated value.
    pub fn get_calculation_mut(&mut self) -> &mut CalculationProperties {
        &mut self.calculation
    }
}
