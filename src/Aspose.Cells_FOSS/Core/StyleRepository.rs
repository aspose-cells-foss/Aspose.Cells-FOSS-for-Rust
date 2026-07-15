#[derive(Default, Clone, PartialEq)]
pub struct StyleRepository {
}

impl StyleRepository {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn normalize(&self, style: StyleValue) -> StyleValue {
        return style.clone();
    }

}

