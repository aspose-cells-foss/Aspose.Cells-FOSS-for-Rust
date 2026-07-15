use std::fmt::{Display, Formatter};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Represents an error that occurs during cells.
pub struct CellsException {
    pub message: String,
    pub inner_message: Option<String>,
}

impl CellsException {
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

impl Display for CellsException {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CellsException {}
