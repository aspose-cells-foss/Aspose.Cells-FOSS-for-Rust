#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Specifies validation alert type.
pub enum ValidationAlertType {
    #[default]
    Stop,
    Warning,
    Information,
}
