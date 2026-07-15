#[derive(Debug, Clone, PartialEq, Default)]
/// Represents extended document properties.
pub struct ExtendedDocumentProperties {
    pub(crate) application: String,
    pub(crate) app_version: String,
    pub(crate) company: String,
    pub(crate) manager: String,
    pub(crate) doc_security: Option<u32>,
    pub(crate) hyperlink_base: String,
    pub(crate) scale_crop: Option<bool>,
    pub(crate) links_up_to_date: Option<bool>,
    pub(crate) shared_doc: Option<bool>,
}

impl ExtendedDocumentProperties {
    /// Gets the application.
    pub fn get_application(&self) -> &str {
        &self.application
    }
    /// Sets the application.
    pub fn set_application(&mut self, value: impl Into<String>) {
        self.application = value.into();
    }
    /// Gets the app version.
    pub fn get_app_version(&self) -> &str {
        &self.app_version
    }
    /// Sets the app version.
    pub fn set_app_version(&mut self, value: impl Into<String>) {
        self.app_version = value.into();
    }
    /// Gets the company.
    pub fn get_company(&self) -> &str {
        &self.company
    }
    /// Sets the company.
    pub fn set_company(&mut self, value: impl Into<String>) {
        self.company = value.into();
    }
    /// Gets the manager.
    pub fn get_manager(&self) -> &str {
        &self.manager
    }
    /// Sets the manager.
    pub fn set_manager(&mut self, value: impl Into<String>) {
        self.manager = value.into();
    }
    /// Gets the doc security.
    pub fn get_doc_security(&self) -> Option<u32> {
        self.doc_security
    }
    /// Sets the doc security.
    pub fn set_doc_security(&mut self, value: Option<u32>) {
        self.doc_security = value;
    }
    /// Gets the hyperlink base.
    pub fn get_hyperlink_base(&self) -> &str {
        &self.hyperlink_base
    }
    /// Sets the hyperlink base.
    pub fn set_hyperlink_base(&mut self, value: impl Into<String>) {
        self.hyperlink_base = value.into();
    }
    /// Gets a value indicating whether scale crop.
    pub fn get_scale_crop(&self) -> Option<bool> {
        self.scale_crop
    }
    /// Sets a value indicating whether scale crop.
    pub fn set_scale_crop(&mut self, value: Option<bool>) {
        self.scale_crop = value;
    }
    /// Gets a value indicating whether links up to date.
    pub fn get_links_up_to_date(&self) -> Option<bool> {
        self.links_up_to_date
    }
    /// Sets a value indicating whether links up to date.
    pub fn set_links_up_to_date(&mut self, value: Option<bool>) {
        self.links_up_to_date = value;
    }
    /// Gets a value indicating whether shared doc.
    pub fn get_shared_doc(&self) -> Option<bool> {
        self.shared_doc
    }
    /// Sets a value indicating whether shared doc.
    pub fn set_shared_doc(&mut self, value: Option<bool>) {
        self.shared_doc = value;
    }

    pub(crate) fn is_default(&self) -> bool {
        self == &Self::default()
    }
}
