#[derive(Debug, Clone, PartialEq, Eq, Default)]
/// Represents workbook protection.
pub struct WorkbookProtection {
    pub structure: bool,
    pub windows: bool,
    pub revision: bool,
    pub workbook_password: String,
    pub revisions_password: String,
    pub workbook_algorithm_name: String,
    pub workbook_hash_value: String,
    pub workbook_salt_value: String,
    pub workbook_spin_count: Option<u32>,
    pub revisions_algorithm_name: String,
    pub revisions_hash_value: String,
    pub revisions_salt_value: String,
    pub revisions_spin_count: Option<u32>,
    pub(crate) workbook_password_is_legacy_hash: bool,
    pub(crate) revisions_password_is_legacy_hash: bool,
}

impl WorkbookProtection {
    /// Gets a value indicating whether lock structure.
    pub fn lock_structure(&self) -> bool {
        self.structure
    }

    /// Gets a value indicating whether lock structure.
    pub fn get_lock_structure(&self) -> bool {
        self.lock_structure()
    }

    /// Sets a value indicating whether lock structure.
    pub fn set_lock_structure(&mut self, value: bool) {
        self.structure = value;
    }

    /// Gets a value indicating whether lock windows.
    pub fn lock_windows(&self) -> bool {
        self.windows
    }

    /// Gets a value indicating whether lock windows.
    pub fn get_lock_windows(&self) -> bool {
        self.lock_windows()
    }

    /// Sets a value indicating whether lock windows.
    pub fn set_lock_windows(&mut self, value: bool) {
        self.windows = value;
    }

    /// Gets a value indicating whether lock revision.
    pub fn lock_revision(&self) -> bool {
        self.revision
    }

    /// Gets a value indicating whether lock revision.
    pub fn get_lock_revision(&self) -> bool {
        self.lock_revision()
    }

    /// Sets a value indicating whether lock revision.
    pub fn set_lock_revision(&mut self, value: bool) {
        self.revision = value;
    }

    /// Gets the workbook password.
    pub fn workbook_password(&self) -> &str {
        &self.workbook_password
    }

    /// Gets the workbook password.
    pub fn get_workbook_password(&self) -> &str {
        self.workbook_password()
    }

    /// Sets the workbook password.
    pub fn set_workbook_password(&mut self, value: impl Into<String>) {
        self.workbook_password = value.into();
        self.workbook_password_is_legacy_hash = false;
        if !self.workbook_password.is_empty() {
            self.workbook_algorithm_name.clear();
            self.workbook_hash_value.clear();
            self.workbook_salt_value.clear();
            self.workbook_spin_count = None;
        }
    }

    /// Gets the revisions password.
    pub fn revisions_password(&self) -> &str {
        &self.revisions_password
    }

    /// Gets the revisions password.
    pub fn get_revisions_password(&self) -> &str {
        self.revisions_password()
    }

    /// Sets the revisions password.
    pub fn set_revisions_password(&mut self, value: impl Into<String>) {
        self.revisions_password = value.into();
        self.revisions_password_is_legacy_hash = false;
        if !self.revisions_password.is_empty() {
            self.revisions_algorithm_name.clear();
            self.revisions_hash_value.clear();
            self.revisions_salt_value.clear();
            self.revisions_spin_count = None;
        }
    }

    pub(crate) fn set_workbook_password_legacy_hash(&mut self, value: impl Into<String>) {
        self.workbook_password = value.into();
        self.workbook_password_is_legacy_hash = !self.workbook_password.is_empty();
    }

    pub(crate) fn set_revisions_password_legacy_hash(&mut self, value: impl Into<String>) {
        self.revisions_password = value.into();
        self.revisions_password_is_legacy_hash = !self.revisions_password.is_empty();
    }

    /// Gets the workbook algorithm name.
    pub fn workbook_algorithm_name(&self) -> &str {
        &self.workbook_algorithm_name
    }

    /// Gets the workbook algorithm name.
    pub fn get_workbook_algorithm_name(&self) -> &str {
        self.workbook_algorithm_name()
    }

    /// Sets the workbook algorithm name.
    pub fn set_workbook_algorithm_name(&mut self, value: impl Into<String>) {
        self.workbook_algorithm_name = value.into();
        if !self.workbook_algorithm_name.is_empty() {
            self.workbook_password.clear();
        }
    }

    /// Gets the workbook hash value.
    pub fn workbook_hash_value(&self) -> &str {
        &self.workbook_hash_value
    }

    /// Gets the workbook hash value.
    pub fn get_workbook_hash_value(&self) -> &str {
        self.workbook_hash_value()
    }

    /// Sets the workbook hash value.
    pub fn set_workbook_hash_value(&mut self, value: impl Into<String>) {
        self.workbook_hash_value = value.into();
        if !self.workbook_hash_value.is_empty() {
            self.workbook_password.clear();
        }
    }

    /// Gets the workbook salt value.
    pub fn workbook_salt_value(&self) -> &str {
        &self.workbook_salt_value
    }

    /// Gets the workbook salt value.
    pub fn get_workbook_salt_value(&self) -> &str {
        self.workbook_salt_value()
    }

    /// Sets the workbook salt value.
    pub fn set_workbook_salt_value(&mut self, value: impl Into<String>) {
        self.workbook_salt_value = value.into();
        if !self.workbook_salt_value.is_empty() {
            self.workbook_password.clear();
        }
    }

    /// Gets the workbook spin count.
    pub fn workbook_spin_count(&self) -> Option<u32> {
        self.workbook_spin_count
    }

    /// Gets the workbook spin count.
    pub fn get_workbook_spin_count(&self) -> Option<u32> {
        self.workbook_spin_count()
    }

    /// Sets the workbook spin count.
    pub fn set_workbook_spin_count(&mut self, value: Option<u32>) {
        self.workbook_spin_count = value;
        if self.workbook_spin_count.is_some() {
            self.workbook_password.clear();
        }
    }

    /// Gets the revisions algorithm name.
    pub fn revisions_algorithm_name(&self) -> &str {
        &self.revisions_algorithm_name
    }

    /// Gets the revisions algorithm name.
    pub fn get_revisions_algorithm_name(&self) -> &str {
        self.revisions_algorithm_name()
    }

    /// Sets the revisions algorithm name.
    pub fn set_revisions_algorithm_name(&mut self, value: impl Into<String>) {
        self.revisions_algorithm_name = value.into();
        if !self.revisions_algorithm_name.is_empty() {
            self.revisions_password.clear();
        }
    }

    /// Gets the revisions hash value.
    pub fn revisions_hash_value(&self) -> &str {
        &self.revisions_hash_value
    }

    /// Gets the revisions hash value.
    pub fn get_revisions_hash_value(&self) -> &str {
        self.revisions_hash_value()
    }

    /// Sets the revisions hash value.
    pub fn set_revisions_hash_value(&mut self, value: impl Into<String>) {
        self.revisions_hash_value = value.into();
        if !self.revisions_hash_value.is_empty() {
            self.revisions_password.clear();
        }
    }

    /// Gets the revisions salt value.
    pub fn revisions_salt_value(&self) -> &str {
        &self.revisions_salt_value
    }

    /// Gets the revisions salt value.
    pub fn get_revisions_salt_value(&self) -> &str {
        self.revisions_salt_value()
    }

    /// Sets the revisions salt value.
    pub fn set_revisions_salt_value(&mut self, value: impl Into<String>) {
        self.revisions_salt_value = value.into();
        if !self.revisions_salt_value.is_empty() {
            self.revisions_password.clear();
        }
    }

    /// Gets the revisions spin count.
    pub fn revisions_spin_count(&self) -> Option<u32> {
        self.revisions_spin_count
    }

    /// Gets the revisions spin count.
    pub fn get_revisions_spin_count(&self) -> Option<u32> {
        self.revisions_spin_count()
    }

    /// Sets the revisions spin count.
    pub fn set_revisions_spin_count(&mut self, value: Option<u32>) {
        self.revisions_spin_count = value;
        if self.revisions_spin_count.is_some() {
            self.revisions_password.clear();
        }
    }

    /// Gets a value indicating whether protected.
    pub fn is_protected(&self) -> bool {
        self.structure
            || self.windows
            || self.revision
            || !self.workbook_password.is_empty()
            || !self.revisions_password.is_empty()
            || !self.workbook_algorithm_name.is_empty()
            || !self.workbook_hash_value.is_empty()
            || !self.workbook_salt_value.is_empty()
            || self.workbook_spin_count.is_some()
            || !self.revisions_algorithm_name.is_empty()
            || !self.revisions_hash_value.is_empty()
            || !self.revisions_salt_value.is_empty()
            || self.revisions_spin_count.is_some()
    }

    /// Gets a value indicating whether protected.
    pub fn get_is_protected(&self) -> bool {
        self.is_protected()
    }

    /// Resets the current object to its default state.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}
