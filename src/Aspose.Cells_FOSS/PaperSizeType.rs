#[repr(i32)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
/// Specifies paper size type.
pub enum PaperSizeType {
    #[default]
    Default = 0,
    PaperLetter = 1,
    PaperTabloid = 3,
    PaperLegal = 5,
    PaperStatement = 6,
    PaperExecutive = 7,
    PaperA3 = 8,
    PaperA4 = 9,
    PaperA5 = 11,
    PaperB4 = 12,
    PaperB5 = 13,
}

impl PaperSizeType {
    pub(crate) fn from_raw(value: i32) -> Self {
        match value {
            1 => Self::PaperLetter,
            3 => Self::PaperTabloid,
            5 => Self::PaperLegal,
            6 => Self::PaperStatement,
            7 => Self::PaperExecutive,
            8 => Self::PaperA3,
            9 => Self::PaperA4,
            11 => Self::PaperA5,
            12 => Self::PaperB4,
            13 => Self::PaperB5,
            _ => Self::Default,
        }
    }

    pub(crate) fn to_raw(self) -> i32 {
        self as i32
    }
}
