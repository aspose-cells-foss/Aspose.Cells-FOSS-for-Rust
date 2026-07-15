/// Represents the sparkline types.
#[derive(Debug, Clone, PartialEq, Eq)]
/// Represents SparklineType.
pub enum SparklineType {
    /// Line sparkline.
    Line,
    /// Column sparkline.
    Column,
    /// Win/loss sparkline.
    WinLoss,
}
