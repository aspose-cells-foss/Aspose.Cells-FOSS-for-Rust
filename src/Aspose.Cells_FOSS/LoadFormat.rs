#[derive(Debug, Default, Clone, PartialEq)]
/// Specifies load format.
pub enum LoadFormat {
    #[default]
    Auto,
    Xlsx,
}
