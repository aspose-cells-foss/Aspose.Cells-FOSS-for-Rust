#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
/// Specifies visibility type.
pub enum VisibilityType {
    #[default]
    Visible,
    Hidden,
    VeryHidden,
}
