#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct HeaderFooterModel {
    pub(crate) attributes_xml: String,
    pub(crate) other_pages_xml: String,
    pub(crate) left_header: Option<String>,
    pub(crate) center_header: Option<String>,
    pub(crate) right_header: Option<String>,
    pub(crate) left_footer: Option<String>,
    pub(crate) center_footer: Option<String>,
    pub(crate) right_footer: Option<String>,
}
