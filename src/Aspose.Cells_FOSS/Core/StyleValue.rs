#[derive(Default, Clone, PartialEq)]
pub struct StyleValue {
}

impl StyleValue {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn clone(&self) -> StyleValue {
        return StyleValue::default();
    }

}

