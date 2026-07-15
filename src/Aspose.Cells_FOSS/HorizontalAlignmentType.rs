#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// Specifies horizontal alignment type.
pub enum HorizontalAlignment {
    General,
    Left,
    Center,
    Right,
    Fill,
    Justify,
    CenterContinuous,
    Distributed,
}
