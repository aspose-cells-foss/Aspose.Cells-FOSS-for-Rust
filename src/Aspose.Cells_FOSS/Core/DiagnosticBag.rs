#[derive(Default, Clone, PartialEq)]
pub struct DiagnosticBag {
    pub _entries: Vec<DiagnosticEntry>,
}

impl DiagnosticBag {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn add(&mut self, entry: DiagnosticEntry) {
        (self._entries).push((entry).clone());
    }

}

