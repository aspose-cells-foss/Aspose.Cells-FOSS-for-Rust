#[derive(Default, Clone, PartialEq)]
pub struct SharedStringRepository {
    pub _indices: std::collections::HashMap<String, i32>,
    pub _values: Vec<String>,
}

impl SharedStringRepository {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn clear(&mut self) {
        self._indices.clear();
        self._values.clear();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn try_get_value(&self, index: i32, mut value: Ref<String>) -> bool {
        if (index >= 0) && (index < ((self._values).len() as i32)) {
            value.value = ((self._values).get((index).clone() as usize).cloned()).unwrap_or_default();
            return true;
        }
        value.value = String::new();
        return false;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn intern(&mut self, value: String) -> i32 {
        let mut index: Ref<i32> = Ref::<i32>::default();
        if (self._indices).get(&value).clone().cloned().is_some() {
            return index.value;
        }
        index.value = (self._values).len() as i32;
        (self._values).push((value).clone());
        0;
        return index.value;
    }

}

