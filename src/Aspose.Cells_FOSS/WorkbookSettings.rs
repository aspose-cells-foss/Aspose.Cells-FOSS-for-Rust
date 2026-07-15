#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Represents workbook-level settings that affect date handling and display formatting.
pub enum DateSystem {
    Windows1900,
    Mac1904,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Represents workbook-level settings that affect date handling and display formatting.
pub struct WorkbookSettings {
    pub date_system: DateSystem,
    pub display_culture: String,
}

impl Default for WorkbookSettings {
    fn default() -> Self {
        Self {
            date_system: DateSystem::Windows1900,
            display_culture: "InvariantCulture".to_string(),
        }
    }
}

impl WorkbookSettings {
    /// Initializes a new instance.
    pub fn new() -> Self {
        Self::default()
    }

    /// Gets whether the workbook uses the 1904 date system.
    pub fn date1904(&self) -> bool {
        self.date_system == DateSystem::Mac1904
    }

    /// Gets whether the workbook uses the 1904 date system.
    pub fn get_date1904(&self) -> bool {
        self.date1904()
    }

    /// Sets whether the workbook uses the 1904 date system.
    pub fn set_date1904(&mut self, value: bool) {
        self.date_system = if value {
            DateSystem::Mac1904
        } else {
            DateSystem::Windows1900
        };
    }

    /// Gets the associated value.
    pub fn get_date_system(&self) -> DateSystem {
        self.date_system
    }

    /// Sets the associated value.
    pub fn set_date_system(&mut self, value: DateSystem) {
        self.date_system = value;
    }

    /// Gets the culture used for display-string formatting.
    pub fn get_culture(&self) -> &str {
        &self.display_culture
    }

    /// Sets the culture used for display-string formatting.
    pub fn set_culture(&mut self, value: impl Into<String>) {
        let value = value.into();
        self.display_culture = if value.trim().is_empty() {
            "InvariantCulture".to_string()
        } else {
            value
        };
    }
}
