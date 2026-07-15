use super::Border;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
/// Represents borders.
pub struct Borders {
    pub left: Border,
    pub right: Border,
    pub top: Border,
    pub bottom: Border,
    pub diagonal: Border,
    pub diagonal_up: bool,
    pub diagonal_down: bool,
}

impl Borders {
    /// Initializes a new instance.
    pub fn new() -> Self {
        Self::default()
    }

    /// Gets the left border settings.
    pub fn left(&self) -> &Border {
        &self.left
    }

    /// Gets the left border settings.
    pub fn get_left(&self) -> &Border {
        self.left()
    }

    /// Gets the associated value.
    pub fn left_mut(&mut self) -> &mut Border {
        &mut self.left
    }

    /// Gets the associated value.
    pub fn get_left_mut(&mut self) -> &mut Border {
        self.left_mut()
    }

    /// Gets the right border settings.
    pub fn right(&self) -> &Border {
        &self.right
    }

    /// Gets the right border settings.
    pub fn get_right(&self) -> &Border {
        self.right()
    }

    /// Gets the associated value.
    pub fn right_mut(&mut self) -> &mut Border {
        &mut self.right
    }

    /// Gets the associated value.
    pub fn get_right_mut(&mut self) -> &mut Border {
        self.right_mut()
    }

    /// Gets the top border settings.
    pub fn top(&self) -> &Border {
        &self.top
    }

    /// Gets the top border settings.
    pub fn get_top(&self) -> &Border {
        self.top()
    }

    /// Gets the associated value.
    pub fn top_mut(&mut self) -> &mut Border {
        &mut self.top
    }

    /// Gets the associated value.
    pub fn get_top_mut(&mut self) -> &mut Border {
        self.top_mut()
    }

    /// Gets the bottom border settings.
    pub fn bottom(&self) -> &Border {
        &self.bottom
    }

    /// Gets the bottom border settings.
    pub fn get_bottom(&self) -> &Border {
        self.bottom()
    }

    /// Gets the associated value.
    pub fn bottom_mut(&mut self) -> &mut Border {
        &mut self.bottom
    }

    /// Gets the associated value.
    pub fn get_bottom_mut(&mut self) -> &mut Border {
        self.bottom_mut()
    }

    /// Gets the diagonal border settings.
    pub fn diagonal(&self) -> &Border {
        &self.diagonal
    }

    /// Gets the diagonal border settings.
    pub fn get_diagonal(&self) -> &Border {
        self.diagonal()
    }

    /// Gets the associated value.
    pub fn diagonal_mut(&mut self) -> &mut Border {
        &mut self.diagonal
    }

    /// Gets the associated value.
    pub fn get_diagonal_mut(&mut self) -> &mut Border {
        self.diagonal_mut()
    }

    /// Gets a value indicating whether diagonal up.
    pub fn diagonal_up(&self) -> bool {
        self.diagonal_up
    }

    /// Gets a value indicating whether diagonal up.
    pub fn get_diagonal_up(&self) -> bool {
        self.diagonal_up()
    }

    /// Sets a value indicating whether diagonal up.
    pub fn set_diagonal_up(&mut self, value: bool) {
        self.diagonal_up = value;
    }

    /// Gets a value indicating whether diagonal down.
    pub fn diagonal_down(&self) -> bool {
        self.diagonal_down
    }

    /// Gets a value indicating whether diagonal down.
    pub fn get_diagonal_down(&self) -> bool {
        self.diagonal_down()
    }

    /// Sets a value indicating whether diagonal down.
    pub fn set_diagonal_down(&mut self, value: bool) {
        self.diagonal_down = value;
    }

    /// Copies all border sides from another borders collection.
    pub fn copy_from(&mut self, source: &Borders) {
        self.left.copy_from(&source.left);
        self.right.copy_from(&source.right);
        self.top.copy_from(&source.top);
        self.bottom.copy_from(&source.bottom);
        self.diagonal.copy_from(&source.diagonal);
        self.diagonal_up = source.diagonal_up;
        self.diagonal_down = source.diagonal_down;
    }
}
