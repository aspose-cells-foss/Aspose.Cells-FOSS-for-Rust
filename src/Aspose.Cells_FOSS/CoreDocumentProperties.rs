use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Default)]
/// Represents core document properties.
pub struct CoreDocumentProperties {
    pub(crate) title: String,
    pub(crate) subject: String,
    pub(crate) creator: String,
    pub(crate) keywords: String,
    pub(crate) description: String,
    pub(crate) last_modified_by: String,
    pub(crate) revision: String,
    pub(crate) category: String,
    pub(crate) content_status: String,
    pub(crate) created: Option<DateTime<Utc>>,
    pub(crate) modified: Option<DateTime<Utc>>,
}

impl CoreDocumentProperties {
    /// Gets the title.
    pub fn get_title(&self) -> &str {
        &self.title
    }
    /// Sets the title.
    pub fn set_title(&mut self, value: impl Into<String>) {
        self.title = value.into();
    }
    /// Gets the subject.
    pub fn get_subject(&self) -> &str {
        &self.subject
    }
    /// Sets the subject.
    pub fn set_subject(&mut self, value: impl Into<String>) {
        self.subject = value.into();
    }
    /// Gets the creator.
    pub fn get_creator(&self) -> &str {
        &self.creator
    }
    /// Sets the creator.
    pub fn set_creator(&mut self, value: impl Into<String>) {
        self.creator = value.into();
    }
    /// Gets the keywords.
    pub fn get_keywords(&self) -> &str {
        &self.keywords
    }
    /// Sets the keywords.
    pub fn set_keywords(&mut self, value: impl Into<String>) {
        self.keywords = value.into();
    }
    /// Gets the description.
    pub fn get_description(&self) -> &str {
        &self.description
    }
    /// Sets the description.
    pub fn set_description(&mut self, value: impl Into<String>) {
        self.description = value.into();
    }
    /// Gets the last modified by.
    pub fn get_last_modified_by(&self) -> &str {
        &self.last_modified_by
    }
    /// Sets the last modified by.
    pub fn set_last_modified_by(&mut self, value: impl Into<String>) {
        self.last_modified_by = value.into();
    }
    /// Gets the revision.
    pub fn get_revision(&self) -> &str {
        &self.revision
    }
    /// Sets the revision.
    pub fn set_revision(&mut self, value: impl Into<String>) {
        self.revision = value.into();
    }
    /// Gets the category.
    pub fn get_category(&self) -> &str {
        &self.category
    }
    /// Sets the category.
    pub fn set_category(&mut self, value: impl Into<String>) {
        self.category = value.into();
    }
    /// Gets the content status.
    pub fn get_content_status(&self) -> &str {
        &self.content_status
    }
    /// Sets the content status.
    pub fn set_content_status(&mut self, value: impl Into<String>) {
        self.content_status = value.into();
    }
    /// Gets the created.
    pub fn get_created(&self) -> Option<DateTime<Utc>> {
        self.created
    }
    /// Sets the created.
    pub fn set_created(&mut self, value: Option<DateTime<Utc>>) {
        self.created = value;
    }
    /// Gets the modified.
    pub fn get_modified(&self) -> Option<DateTime<Utc>> {
        self.modified
    }
    /// Sets the modified.
    pub fn set_modified(&mut self, value: Option<DateTime<Utc>>) {
        self.modified = value;
    }

    pub(crate) fn is_default(&self) -> bool {
        self == &Self::default()
    }
}
