#[derive(Debug, Default, Clone, PartialEq)]
/// Represents the aggregation function shown in a table totals row cell.
pub enum TotalsCalculation {
    #[default]
    None,
    Sum,
    Count,
    Average,
    Max,
    Min,
    StdDev,
    Var,
    CountNums,
    Custom,
}
