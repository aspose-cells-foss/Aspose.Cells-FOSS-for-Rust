use std::fmt::{Display, Formatter};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Represents an error that occurs during unsupported feature.
pub struct UnsupportedFeatureException {
    pub message: String,
}

impl UnsupportedFeatureException {
    /// Initializes a new instance.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for UnsupportedFeatureException {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for UnsupportedFeatureException {}
