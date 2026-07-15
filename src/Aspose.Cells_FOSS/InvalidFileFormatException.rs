use std::fmt::{Display, Formatter};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Represents an error that occurs during invalid file format.
pub struct InvalidFileFormatException {
    pub message: String,
    pub inner_message: Option<String>,
}

impl InvalidFileFormatException {
    /// Initializes a new instance.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            inner_message: None,
        }
    }

    /// Initializes a new instance with a primary and inner message.
    pub fn with_inner(message: impl Into<String>, inner_message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            inner_message: Some(inner_message.into()),
        }
    }
}

impl Display for InvalidFileFormatException {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for InvalidFileFormatException {}
