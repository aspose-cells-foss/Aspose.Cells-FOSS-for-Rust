#[derive(Default, Clone, PartialEq)]
pub struct StylesheetSaveContext {
    pub _style_indices: IReadOnlyDictionary<String, i32>,
    pub _differential_style_indices: IReadOnlyDictionary<String, i32>,
}

impl StylesheetSaveContext {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_style_index(&self, record: CellRecord) -> i32 {
        let mut style: StyleValue = XlsxWorkbookStyles::get_style_for_serialization((record).clone());
        let mut index: Ref<i32> = Ref::<i32>::default();
        return if (self._style_indices).get(&XlsxWorkbookStyles::get_style_key((style).clone())).cloned().is_some() { index.value } else { 0 };
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_differential_style_index(&self, condition: FormatConditionModel) -> Option<i32> {
        if XlsxWorkbookStyles::styles_equal(Default::default(), StyleValue::default()) {
            return Some(Default::default());
        }
        let mut differential_index: Ref<i32> = Ref::<i32>::default();
        if (self._differential_style_indices).get(&XlsxWorkbookStyles::get_style_key(Default::default())).cloned().is_some() {
            return Some(differential_index.value);
        }
        return Some(Default::default());
    }

}

