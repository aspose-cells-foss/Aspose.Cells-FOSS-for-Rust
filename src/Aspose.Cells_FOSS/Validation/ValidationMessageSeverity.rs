#[derive(Default, Clone, PartialEq)]
pub enum ValidationMessageSeverity {
    #[default]
    Info,
    Warning,
    Error,
}

