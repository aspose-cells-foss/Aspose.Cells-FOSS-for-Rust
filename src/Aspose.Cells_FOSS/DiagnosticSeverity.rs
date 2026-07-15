#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Specifies diagnostic severity.
pub enum DiagnosticSeverity {
    #[default]
    Warning,
    Recoverable,
    LossyRecoverable,
    Fatal,
}
