#[derive(Default, Clone, PartialEq)]
pub enum DiagnosticSeverity {
    #[default]
    Warning,
    Recoverable,
    LossyRecoverable,
    Fatal,
}

