use super::*;

#[derive(Debug, Clone, PartialEq, Default)]
/// Represents document properties.
pub struct DocumentProperties {
    pub(crate) core: CoreDocumentProperties,
    pub(crate) extended: ExtendedDocumentProperties,
}

impl DocumentProperties {
    /// Gets the title.
    pub fn get_title(&self) -> &str {
        self.core.get_title()
    }
    /// Sets the title.
    pub fn set_title(&mut self, value: impl Into<String>) {
        self.core.set_title(value);
    }
    /// Gets the subject.
    pub fn get_subject(&self) -> &str {
        self.core.get_subject()
    }
    /// Sets the subject.
    pub fn set_subject(&mut self, value: impl Into<String>) {
        self.core.set_subject(value);
    }
    /// Gets the author.
    pub fn get_author(&self) -> &str {
        self.core.get_creator()
    }
    /// Sets the author.
    pub fn set_author(&mut self, value: impl Into<String>) {
        self.core.set_creator(value);
    }
    /// Gets the keywords.
    pub fn get_keywords(&self) -> &str {
        self.core.get_keywords()
    }
    /// Sets the keywords.
    pub fn set_keywords(&mut self, value: impl Into<String>) {
        self.core.set_keywords(value);
    }
    /// Gets the comments.
    pub fn get_comments(&self) -> &str {
        self.core.get_description()
    }
    /// Sets the comments.
    pub fn set_comments(&mut self, value: impl Into<String>) {
        self.core.set_description(value);
    }
    /// Gets the category.
    pub fn get_category(&self) -> &str {
        self.core.get_category()
    }
    /// Sets the category.
    pub fn set_category(&mut self, value: impl Into<String>) {
        self.core.set_category(value);
    }
    /// Gets the company.
    pub fn get_company(&self) -> &str {
        self.extended.get_company()
    }
    /// Sets the company.
    pub fn set_company(&mut self, value: impl Into<String>) {
        self.extended.set_company(value);
    }
    /// Gets the manager.
    pub fn get_manager(&self) -> &str {
        self.extended.get_manager()
    }
    /// Sets the manager.
    pub fn set_manager(&mut self, value: impl Into<String>) {
        self.extended.set_manager(value);
    }
    /// Gets the core.
    pub fn get_core(&self) -> &CoreDocumentProperties {
        &self.core
    }
    /// Gets the associated value.
    pub fn get_core_mut(&mut self) -> &mut CoreDocumentProperties {
        &mut self.core
    }
    /// Gets the extended.
    pub fn get_extended(&self) -> &ExtendedDocumentProperties {
        &self.extended
    }
    /// Gets the associated value.
    pub fn get_extended_mut(&mut self) -> &mut ExtendedDocumentProperties {
        &mut self.extended
    }

    pub(crate) fn has_core_properties(&self) -> bool {
        !self.core.is_default()
    }
    pub(crate) fn has_extended_properties(&self) -> bool {
        !self.extended.is_default()
    }
}
