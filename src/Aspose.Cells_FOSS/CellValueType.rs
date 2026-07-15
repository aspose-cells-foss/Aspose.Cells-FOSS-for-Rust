#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
/// Specifies cell value type.
pub enum CellValueType {
    #[default]
    IsUnknown,
    IsNull,
    IsNumeric,
    IsDateTime,
    IsString,
    IsBool,
    IsError,
}
