#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct PrintOptionsModel {
    pub(crate) grid_lines: bool,
    pub(crate) grid_lines_set: Option<bool>,
    pub(crate) headings: bool,
    pub(crate) horizontal_centered: bool,
    pub(crate) vertical_centered: bool,
}
