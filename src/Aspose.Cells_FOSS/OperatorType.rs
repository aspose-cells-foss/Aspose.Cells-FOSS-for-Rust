#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Specifies operator type.
pub enum OperatorType {
    #[default]
    Between,
    Equal,
    GreaterThan,
    GreaterOrEqual,
    LessThan,
    LessOrEqual,
    None,
    NotBetween,
    NotEqual,
}
