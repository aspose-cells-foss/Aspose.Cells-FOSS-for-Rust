#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
/// Represents worksheet protection.
pub struct WorksheetProtection {
    pub sheet: bool,
    pub objects: bool,
    pub scenarios: bool,
    pub format_cells: bool,
    pub format_columns: bool,
    pub format_rows: bool,
    pub insert_columns: bool,
    pub insert_rows: bool,
    pub insert_hyperlinks: bool,
    pub delete_columns: bool,
    pub delete_rows: bool,
    pub select_locked_cells: bool,
    pub sort: bool,
    pub auto_filter: bool,
    pub pivot_tables: bool,
    pub select_unlocked_cells: bool,
}

impl WorksheetProtection {
    /// Resets the current object to its default state.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Gets a value indicating whether protected.
    pub fn is_protected(&self) -> bool {
        self.sheet
    }

    /// Gets a value indicating whether protected.
    pub fn get_is_protected(&self) -> bool {
        self.is_protected()
    }

    /// Sets a value indicating whether protected.
    pub fn set_is_protected(&mut self, value: bool) {
        self.sheet = value;
    }

    /// Gets a value indicating whether scenarios.
    pub fn scenarios(&self) -> bool {
        self.scenarios
    }

    /// Gets a value indicating whether scenarios.
    pub fn get_scenarios(&self) -> bool {
        self.scenarios()
    }

    /// Sets a value indicating whether scenarios.
    pub fn set_scenarios(&mut self, value: bool) {
        self.scenarios = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether objects.
    pub fn objects(&self) -> bool {
        self.objects
    }

    /// Gets a value indicating whether objects.
    pub fn get_objects(&self) -> bool {
        self.objects()
    }

    /// Sets a value indicating whether objects.
    pub fn set_objects(&mut self, value: bool) {
        self.objects = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether format cells.
    pub fn format_cells(&self) -> bool {
        self.format_cells
    }

    /// Gets a value indicating whether format cells.
    pub fn get_format_cells(&self) -> bool {
        self.format_cells()
    }

    /// Sets a value indicating whether format cells.
    pub fn set_format_cells(&mut self, value: bool) {
        self.format_cells = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether format columns.
    pub fn format_columns(&self) -> bool {
        self.format_columns
    }

    /// Gets a value indicating whether format columns.
    pub fn get_format_columns(&self) -> bool {
        self.format_columns()
    }

    /// Sets a value indicating whether format columns.
    pub fn set_format_columns(&mut self, value: bool) {
        self.format_columns = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether format rows.
    pub fn format_rows(&self) -> bool {
        self.format_rows
    }

    /// Gets a value indicating whether format rows.
    pub fn get_format_rows(&self) -> bool {
        self.format_rows()
    }

    /// Sets a value indicating whether format rows.
    pub fn set_format_rows(&mut self, value: bool) {
        self.format_rows = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether insert columns.
    pub fn insert_columns(&self) -> bool {
        self.insert_columns
    }

    /// Gets a value indicating whether insert columns.
    pub fn get_insert_columns(&self) -> bool {
        self.insert_columns()
    }

    /// Sets a value indicating whether insert columns.
    pub fn set_insert_columns(&mut self, value: bool) {
        self.insert_columns = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether insert rows.
    pub fn insert_rows(&self) -> bool {
        self.insert_rows
    }

    /// Gets a value indicating whether insert rows.
    pub fn get_insert_rows(&self) -> bool {
        self.insert_rows()
    }

    /// Sets a value indicating whether insert rows.
    pub fn set_insert_rows(&mut self, value: bool) {
        self.insert_rows = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether insert hyperlinks.
    pub fn insert_hyperlinks(&self) -> bool {
        self.insert_hyperlinks
    }

    /// Gets a value indicating whether insert hyperlinks.
    pub fn get_insert_hyperlinks(&self) -> bool {
        self.insert_hyperlinks()
    }

    /// Sets a value indicating whether insert hyperlinks.
    pub fn set_insert_hyperlinks(&mut self, value: bool) {
        self.insert_hyperlinks = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether delete columns.
    pub fn delete_columns(&self) -> bool {
        self.delete_columns
    }

    /// Gets a value indicating whether delete columns.
    pub fn get_delete_columns(&self) -> bool {
        self.delete_columns()
    }

    /// Sets a value indicating whether delete columns.
    pub fn set_delete_columns(&mut self, value: bool) {
        self.delete_columns = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether delete rows.
    pub fn delete_rows(&self) -> bool {
        self.delete_rows
    }

    /// Gets a value indicating whether delete rows.
    pub fn get_delete_rows(&self) -> bool {
        self.delete_rows()
    }

    /// Sets a value indicating whether delete rows.
    pub fn set_delete_rows(&mut self, value: bool) {
        self.delete_rows = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether select locked cells.
    pub fn select_locked_cells(&self) -> bool {
        self.select_locked_cells
    }

    /// Gets a value indicating whether select locked cells.
    pub fn get_select_locked_cells(&self) -> bool {
        self.select_locked_cells()
    }

    /// Sets a value indicating whether select locked cells.
    pub fn set_select_locked_cells(&mut self, value: bool) {
        self.select_locked_cells = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether sort.
    pub fn sort(&self) -> bool {
        self.sort
    }

    /// Gets a value indicating whether sort.
    pub fn get_sort(&self) -> bool {
        self.sort()
    }

    /// Sets a value indicating whether sort.
    pub fn set_sort(&mut self, value: bool) {
        self.sort = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether auto filter.
    pub fn auto_filter(&self) -> bool {
        self.auto_filter
    }

    /// Gets a value indicating whether auto filter.
    pub fn get_auto_filter(&self) -> bool {
        self.auto_filter()
    }

    /// Sets a value indicating whether auto filter.
    pub fn set_auto_filter(&mut self, value: bool) {
        self.auto_filter = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether pivot tables.
    pub fn pivot_tables(&self) -> bool {
        self.pivot_tables
    }

    /// Gets a value indicating whether pivot tables.
    pub fn get_pivot_tables(&self) -> bool {
        self.pivot_tables()
    }

    /// Sets a value indicating whether pivot tables.
    pub fn set_pivot_tables(&mut self, value: bool) {
        self.pivot_tables = value;
        if value {
            self.sheet = true;
        }
    }

    /// Gets a value indicating whether select unlocked cells.
    pub fn select_unlocked_cells(&self) -> bool {
        self.select_unlocked_cells
    }

    /// Gets a value indicating whether select unlocked cells.
    pub fn get_select_unlocked_cells(&self) -> bool {
        self.select_unlocked_cells()
    }

    /// Sets a value indicating whether select unlocked cells.
    pub fn set_select_unlocked_cells(&mut self, value: bool) {
        self.select_unlocked_cells = value;
        if value {
            self.sheet = true;
        }
    }

    /// Returns whether stored state.
    pub fn has_stored_state(&self) -> bool {
        self.sheet
            || self.objects
            || self.scenarios
            || self.format_cells
            || self.format_columns
            || self.format_rows
            || self.insert_columns
            || self.insert_rows
            || self.insert_hyperlinks
            || self.delete_columns
            || self.delete_rows
            || self.select_locked_cells
            || self.sort
            || self.auto_filter
            || self.pivot_tables
            || self.select_unlocked_cells
    }
}
