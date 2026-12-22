use super::*;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CommentData {
    pub row: u32,
    pub column: u32,
    pub note: String,
    pub author: String,
    pub visible: bool,
    pub width: f64,
    pub height: f64,
    pub left_to_corner: f64,
    pub top_to_corner: f64,
}

impl Default for CommentData {
    fn default() -> Self {
        Self {
            row: 0,
            column: 0,
            note: String::new(),
            author: String::new(),
            visible: false,
            width: 129.0,
            height: 75.0,
            left_to_corner: 79.0,
            top_to_corner: 2.0,
        }
    }
}

pub(crate) fn comment_cell_name(comment: &CommentData) -> String {
    to_a1_address(comment.row, comment.column)
}
