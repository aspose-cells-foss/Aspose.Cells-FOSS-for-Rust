#[derive(Debug, Default, Clone, PartialEq)]
/// Represents FilterOperatorType.
pub enum FilterOperatorType {
    #[default]
    Equal,
    LessThan,
    LessOrEqual,
    NotEqual,
    GreaterOrEqual,
    GreaterThan,
}
