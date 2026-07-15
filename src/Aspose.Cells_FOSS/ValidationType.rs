#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Specifies validation type.
pub enum ValidationType {
    #[default]
    AnyValue,
    WholeNumber,
    Decimal,
    List,
    Date,
    Time,
    TextLength,
    Custom,
}
