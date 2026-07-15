#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PageMarginsModel {
    pub(crate) left: f64,
    pub(crate) right: f64,
    pub(crate) top: f64,
    pub(crate) bottom: f64,
    pub(crate) header: f64,
    pub(crate) footer: f64,
}

impl Default for PageMarginsModel {
    fn default() -> Self {
        Self {
            left: 0.7,
            right: 0.7,
            top: 0.75,
            bottom: 0.75,
            header: 0.3,
            footer: 0.3,
        }
    }
}
