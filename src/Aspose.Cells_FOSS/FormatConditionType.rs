#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Specifies format condition type.
pub enum FormatConditionType {
    #[default]
    CellValue,
    Expression,
    ContainsText,
    NotContainsText,
    BeginsWith,
    EndsWith,
    TimePeriod,
    DuplicateValues,
    UniqueValues,
    Top10,
    Bottom10,
    AboveAverage,
    BelowAverage,
    ColorScale,
    DataBar,
    IconSet,
}
