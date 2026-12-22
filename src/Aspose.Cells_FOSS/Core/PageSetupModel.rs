use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PageBreakModel {
    pub(crate) id: i32,
    pub(crate) min: Option<u32>,
    pub(crate) max: Option<u32>,
    pub(crate) manual: bool,
    pub(crate) pivot: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PageSetupModel {
    pub(crate) margins: PageMarginsModel,
    pub(crate) print_options: PrintOptionsModel,
    pub(crate) header_footer: HeaderFooterModel,
    pub(crate) paper_size: i32,
    pub(crate) orientation: PageOrientation,
    pub(crate) first_page_number: Option<i32>,
    pub(crate) use_first_page_number: Option<bool>,
    pub(crate) scale: Option<i32>,
    pub(crate) fit_to_page: Option<bool>,
    pub(crate) auto_page_breaks: Option<bool>,
    pub(crate) extra_setup_attributes: String,
    pub(crate) fit_to_width: Option<i32>,
    pub(crate) fit_to_height: Option<i32>,
    pub(crate) print_area: Option<String>,
    pub(crate) print_title_rows: Option<String>,
    pub(crate) print_title_columns: Option<String>,
    pub(crate) horizontal_page_breaks: Vec<PageBreakModel>,
    pub(crate) vertical_page_breaks: Vec<PageBreakModel>,
    pub(crate) printer_settings_relationship_id: Option<String>,
    pub(crate) printer_settings_part: Option<PreservedPackagePart>,
}

impl Default for PageSetupModel {
    fn default() -> Self {
        Self {
            margins: PageMarginsModel::default(),
            print_options: PrintOptionsModel::default(),
            header_footer: HeaderFooterModel::default(),
            paper_size: 0,
            orientation: PageOrientation::Default,
            first_page_number: None,
            use_first_page_number: None,
            scale: None,
            fit_to_page: None,
            auto_page_breaks: None,
            extra_setup_attributes: String::new(),
            fit_to_width: None,
            fit_to_height: None,
            print_area: None,
            print_title_rows: None,
            print_title_columns: None,
            horizontal_page_breaks: Vec::new(),
            vertical_page_breaks: Vec::new(),
            printer_settings_relationship_id: None,
            printer_settings_part: None,
        }
    }
}
