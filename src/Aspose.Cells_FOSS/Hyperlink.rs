use super::*;
use std::marker::PhantomData;

/// Represents hyperlink.
pub struct Hyperlink<'a> {
    pub(crate) owner: VecOwnerPtr<HyperlinkData>,
    pub(crate) index: usize,
    pub(crate) _marker: PhantomData<&'a mut Vec<HyperlinkData>>,
}

impl<'a> Hyperlink<'a> {
    fn owner(&self) -> &Vec<HyperlinkData> {
        self.owner.as_ref()
    }

    fn owner_mut(&mut self) -> &mut Vec<HyperlinkData> {
        self.owner.as_mut()
    }

    fn model(&self) -> &HyperlinkData {
        &self.owner()[self.index]
    }

    fn model_mut(&mut self) -> &mut HyperlinkData {
        let index = self.index;
        &mut self.owner_mut()[index]
    }

    /// Gets the area.
    pub fn area(&self) -> String {
        self.get_area()
    }

    /// Gets the area.
    pub fn get_area(&self) -> String {
        hyperlink_area(self.model())
    }

    /// Gets the address.
    pub fn address(&self) -> &str {
        self.get_address()
    }

    /// Gets the address.
    pub fn get_address(&self) -> &str {
        hyperlink_address(self.model())
    }

    /// Sets the address.
    pub fn set_address(&mut self, value: impl Into<String>) {
        assign_hyperlink_address(self.model_mut(), value);
    }

    /// Gets the screen tip.
    pub fn screen_tip(&self) -> &str {
        self.get_screen_tip()
    }

    /// Gets the screen tip.
    pub fn get_screen_tip(&self) -> &str {
        self.model().screen_tip.as_deref().unwrap_or("")
    }

    /// Sets the screen tip.
    pub fn set_screen_tip(&mut self, value: impl Into<String>) {
        self.model_mut().screen_tip = normalize_hyperlink_text(value);
    }

    /// Gets the text to display.
    pub fn text_to_display(&self) -> &str {
        self.get_text_to_display()
    }

    /// Gets the text to display.
    pub fn get_text_to_display(&self) -> &str {
        if let Some(value) = self.model().text_to_display.as_deref() {
            value
        } else {
            self.get_address()
        }
    }

    /// Sets the text to display.
    pub fn set_text_to_display(&mut self, value: impl Into<String>) {
        self.model_mut().text_to_display = normalize_hyperlink_text(value);
    }

    /// Performs delete.
    pub fn delete(&mut self) {
        let index = self.index;
        self.owner_mut().remove(index);
    }
}
