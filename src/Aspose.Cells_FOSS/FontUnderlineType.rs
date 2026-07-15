#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
/// Enumerates font underline types.
pub enum FontUnderlineType {
    #[default]
    None,
    Single,
    Double,
    Accounting,
    DoubleAccounting,
    Dash,
    DashDotDotHeavy,
    DashDotHeavy,
    DashedHeavy,
    DashLong,
    DashLongHeavy,
    DotDash,
    DotDotDash,
    Dotted,
    DottedHeavy,
    Heavy,
    Wave,
    WavyDouble,
    WavyHeavy,
    Words,
}
