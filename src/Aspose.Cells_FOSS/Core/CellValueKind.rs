#[derive(Default, Clone, PartialEq)]
pub enum CellValueKind {
    #[default]
    Blank,
    String,
    Number,
    Boolean,
    DateTime,
    Error,
    Formula,
}

