use chrono::DateTime;
use chrono::Utc;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::fs::File;
use std::io::Read;
use std::io::Seek;
use std::io::Write;
use std::path::Path;
use std::rc::Rc;
use zip::ZipWriter;
use zip::read::ZipArchive;
use zip::write::FileOptions;

#[path = "WorkbookSettings.rs"]
mod workbook_settings;
pub use workbook_settings::{DateSystem, WorkbookSettings};

#[path = "WorkbookProtection.rs"]
mod workbook_protection;
pub use workbook_protection::WorkbookProtection;

#[path = "LoadFormat.rs"]
mod load_format;
pub use load_format::LoadFormat;

#[path = "LoadOptions.rs"]
mod load_options;
pub use load_options::LoadOptions;

#[path = "SaveFormat.rs"]
mod save_format;
pub use save_format::SaveFormat;

#[path = "SaveOptions.rs"]
mod save_options;
pub use save_options::SaveOptions;

#[path = "NumberFormat.rs"]
mod number_format;
pub use number_format::NumberFormat;

#[path = "StyleFlag.rs"]
mod style_flag;
pub use style_flag::StyleFlag;

#[path = "DisplayTextFormatter.rs"]
mod display_text_formatter;
pub(crate) use display_text_formatter::DisplayTextFormatter;

#[path = "CellValueType.rs"]
mod cell_value_type;
pub use cell_value_type::CellValueType;

#[path = "FillPattern.rs"]
mod fill_pattern;
pub use fill_pattern::FillPattern;

#[path = "FontUnderlineType.rs"]
mod font_underline_type;
pub use font_underline_type::FontUnderlineType;

#[path = "WorkbookPropertySupport.rs"]
mod workbook_property_support;
pub(crate) use workbook_property_support::{
    normalize_calculation_mode, normalize_reference_mode, normalize_show_objects,
    normalize_update_links, normalize_visibility,
};

#[path = "Core/PageOrientation.rs"]
mod core_page_orientation;
pub(crate) use core_page_orientation::PageOrientation;

#[path = "Core/SheetVisibility.rs"]
mod core_sheet_visibility;
pub(crate) use core_sheet_visibility::SheetVisibility;

#[path = "Core/ColorValue.rs"]
mod core_color_value;
pub(crate) use core_color_value::ColorValue;

#[path = "WorksheetProtection.rs"]
mod worksheet_protection;
pub use worksheet_protection::WorksheetProtection;

#[path = "Color.rs"]
mod color;
pub use color::Color;

#[path = "ImageType.rs"]
mod image_type;
pub use image_type::ImageType;

#[path = "VisibilityType.rs"]
mod visibility_type;
pub use visibility_type::VisibilityType;

#[path = "TargetModeType.rs"]
mod target_mode_type;
pub use target_mode_type::TargetModeType;

#[path = "PageOrientationType.rs"]
mod page_orientation_type;
pub use page_orientation_type::PageOrientationType;

#[path = "PaperSizeType.rs"]
mod paper_size_type;
pub use paper_size_type::PaperSizeType;

#[path = "DefinedNameUtility.rs"]
mod defined_name_utility;
pub(crate) use defined_name_utility::DefinedNameUtility;

#[path = "AutoFilterSupport.rs"]
mod auto_filter_support;
pub(crate) use auto_filter_support::{
    normalize_optional_range, normalize_optional_text, normalize_required_range, normalize_text,
    parse_operator_or_default, to_operator_name,
};

#[path = "AutoFilterLive.rs"]
mod auto_filter_live;
pub(crate) use auto_filter_live::{
    AutoFilterColorFilterData, AutoFilterCustomFilterData, AutoFilterData,
    AutoFilterDynamicFilterData, AutoFilterSortConditionData, AutoFilterSortStateData,
    AutoFilterTop10Data, FilterColumnData,
};

#[path = "HyperlinkLive.rs"]
mod hyperlink_live;
pub(crate) use hyperlink_live::{
    HyperlinkData, assign_hyperlink_address, hyperlink_address, hyperlink_area, hyperlinks_overlap,
    normalize_hyperlink_text,
};

#[path = "CommentLive.rs"]
mod comment_live;
pub(crate) use comment_live::{CommentData, comment_cell_name};

#[path = "PictureLive.rs"]
mod picture_live;
pub(crate) use picture_live::{PictureData, detect_picture_extension, picture_content_type};

#[path = "ShapeLive.rs"]
mod shape_live;
pub(crate) use shape_live::{ShapeData, auto_shape_type_to_geometry, geometry_to_auto_shape_type};

#[path = "ChartLive.rs"]
mod chart_live;
pub(crate) use chart_live::{
    ChartData, ChartRelatedPart, build_chart_package, detect_chart_type, extract_chart_data_range,
    update_chart_title_xml,
};

#[path = "ListObjectLive.rs"]
mod list_object_live;
pub(crate) use list_object_live::{
    ListColumnData, ListObjectData, default_list_columns, list_object_ref,
    table_style_type_from_name, table_style_type_to_name, totals_calculation_from_string,
    totals_calculation_to_string,
};

#[path = "SparklineLive.rs"]
mod sparkline_live;
pub(crate) use sparkline_live::{
    SparklineGroupData, normalize_sparkline_data_range, normalize_sparkline_location_range,
    sparkline_type_from_xml, sparkline_type_to_xml,
};

#[path = "FilterOperatorType.rs"]
mod filter_operator_type;
pub use filter_operator_type::FilterOperatorType;

#[path = "AutoFilter.rs"]
mod auto_filter;
pub use auto_filter::AutoFilter;

#[path = "FilterValueCollection.rs"]
mod filter_value_collection;
pub use filter_value_collection::FilterValueCollection;

#[path = "AutoFilterCustomFilter.rs"]
mod auto_filter_custom_filter;
pub use auto_filter_custom_filter::AutoFilterCustomFilter;

#[path = "AutoFilterCustomFilterCollection.rs"]
mod auto_filter_custom_filter_collection;
pub use auto_filter_custom_filter_collection::AutoFilterCustomFilterCollection;

#[path = "AutoFilterColorFilter.rs"]
mod auto_filter_color_filter;
pub use auto_filter_color_filter::AutoFilterColorFilter;

#[path = "AutoFilterDynamicFilter.rs"]
mod auto_filter_dynamic_filter;
pub use auto_filter_dynamic_filter::AutoFilterDynamicFilter;

#[path = "AutoFilterTop10.rs"]
mod auto_filter_top10;
pub use auto_filter_top10::AutoFilterTop10;

#[path = "FilterColumn.rs"]
mod filter_column;
pub use filter_column::FilterColumn;

#[path = "FilterColumnCollection.rs"]
mod filter_column_collection;
pub use filter_column_collection::FilterColumnCollection;

#[path = "AutoFilterSortCondition.rs"]
mod auto_filter_sort_condition;
pub use auto_filter_sort_condition::AutoFilterSortCondition;

#[path = "AutoFilterSortConditionCollection.rs"]
mod auto_filter_sort_condition_collection;
pub use auto_filter_sort_condition_collection::AutoFilterSortConditionCollection;

#[path = "AutoFilterSortState.rs"]
mod auto_filter_sort_state;
pub use auto_filter_sort_state::AutoFilterSortState;

#[path = "Hyperlink.rs"]
mod hyperlink;
pub use hyperlink::Hyperlink;

#[path = "HyperlinkCollection.rs"]
mod hyperlink_collection;
pub use hyperlink_collection::HyperlinkCollection;

#[path = "Comment.rs"]
mod comment;
pub use comment::Comment;

#[path = "CommentShape.rs"]
mod comment_shape;
pub use comment_shape::CommentShape;

#[path = "CommentCollection.rs"]
mod comment_collection;
pub use comment_collection::CommentCollection;

#[path = "Picture.rs"]
mod picture;
pub use picture::Picture;

#[path = "PictureCollection.rs"]
mod picture_collection;
pub use picture_collection::PictureCollection;

#[path = "AutoShapeType.rs"]
mod auto_shape_type;
pub use auto_shape_type::AutoShapeType;

#[path = "Shape.rs"]
mod shape;
pub use shape::Shape;

#[path = "ShapeCollection.rs"]
mod shape_collection;
pub use shape_collection::ShapeCollection;

#[path = "ChartType.rs"]
mod chart_type;
pub use chart_type::ChartType;

#[path = "Chart.rs"]
mod chart;
pub use chart::Chart;

#[path = "ChartCollection.rs"]
mod chart_collection;
pub use chart_collection::ChartCollection;

#[path = "TableStyleType.rs"]
mod table_style_type;
pub use table_style_type::TableStyleType;

#[path = "ListObject.rs"]
mod list_object;
pub use list_object::ListObject;

#[path = "TotalsCalculation.rs"]
mod totals_calculation;
pub use totals_calculation::TotalsCalculation;

#[path = "ListColumn.rs"]
mod list_column;
pub use list_column::ListColumn;

#[path = "ListColumnCollection.rs"]
mod list_column_collection;
pub use list_column_collection::ListColumnCollection;

#[path = "ListObjectCollection.rs"]
mod list_object_collection;
pub use list_object_collection::ListObjectCollection;

#[path = "SparklineType.rs"]
mod sparkline_type;
pub use sparkline_type::SparklineType;

#[path = "SparklineGroup.rs"]
mod sparkline_group;
pub use sparkline_group::SparklineGroup;

#[path = "SparklineGroupCollection.rs"]
mod sparkline_group_collection;
pub use sparkline_group_collection::SparklineGroupCollection;

#[path = "CalculationProperties.rs"]
mod calculation_properties;
pub use calculation_properties::CalculationProperties;

#[path = "WorkbookView.rs"]
mod workbook_view;
pub use workbook_view::WorkbookView;

#[path = "WorkbookProperties.rs"]
mod workbook_properties;
pub use workbook_properties::WorkbookProperties;

#[path = "CoreDocumentProperties.rs"]
mod core_document_properties;
pub use core_document_properties::CoreDocumentProperties;

#[path = "ExtendedDocumentProperties.rs"]
mod extended_document_properties;
pub use extended_document_properties::ExtendedDocumentProperties;

#[path = "DocumentProperties.rs"]
mod document_properties;
pub use document_properties::DocumentProperties;

#[path = "DefinedName.rs"]
mod defined_name;
pub use defined_name::DefinedName;
pub(crate) use defined_name::DefinedNameData;

#[path = "DefinedNameCollection.rs"]
mod defined_name_collection;
pub use defined_name_collection::DefinedNameCollection;

#[path = "DiagnosticSeverity.rs"]
mod diagnostic_severity;
pub use diagnostic_severity::DiagnosticSeverity;

#[path = "CellsException.rs"]
mod cells_exception;
pub use cells_exception::CellsException;

#[path = "FormulaException.rs"]
mod formula_exception;
pub use formula_exception::FormulaException;

#[path = "InvalidFileFormatException.rs"]
mod invalid_file_format_exception;
pub use invalid_file_format_exception::InvalidFileFormatException;

#[path = "LoadDiagnostics.rs"]
mod load_diagnostics;
pub use load_diagnostics::LoadDiagnostics;

#[path = "LoadIssue.rs"]
mod load_issue;
pub use load_issue::LoadIssue;

#[path = "IWarningCallback.rs"]
mod iwarning_callback;
pub use iwarning_callback::IWarningCallback;

#[path = "WarningInfo.rs"]
mod warning_info;
pub use warning_info::WarningInfo;

#[path = "StyleException.rs"]
mod style_exception;
pub use style_exception::StyleException;

#[path = "UnsupportedFeatureException.rs"]
mod unsupported_feature_exception;
pub use unsupported_feature_exception::UnsupportedFeatureException;

#[path = "WorkbookLoadException.rs"]
mod workbook_load_exception;
pub use workbook_load_exception::WorkbookLoadException;

#[path = "WorkbookSaveException.rs"]
mod workbook_save_exception;
pub use workbook_save_exception::WorkbookSaveException;

#[path = "OperatorType.rs"]
mod operator_type;
pub use operator_type::OperatorType;

#[path = "ValidationType.rs"]
mod validation_type;
pub use validation_type::ValidationType;

#[path = "ValidationAlertType.rs"]
mod validation_alert_type;
pub use validation_alert_type::ValidationAlertType;

#[path = "FormatConditionType.rs"]
mod format_condition_type;
pub use format_condition_type::FormatConditionType;

#[path = "HorizontalAlignmentType.rs"]
mod horizontal_alignment_type;
pub use horizontal_alignment_type::HorizontalAlignment;

#[path = "VerticalAlignmentType.rs"]
mod vertical_alignment_type;
pub use vertical_alignment_type::VerticalAlignment;

#[path = "Font.rs"]
mod font;
pub use font::Font;
pub(crate) use font::FontSize;

#[path = "Border.rs"]
mod border;
pub use border::{Border, BorderLineStyle};

#[path = "BorderStyleType.rs"]
mod border_style_type;
pub use border_style_type::BorderStyleType;

#[path = "Borders.rs"]
mod borders;
pub use borders::Borders;

#[path = "Style.rs"]
mod style;
pub use style::{CellStyle, Fill, Style};

#[path = "CellArea.rs"]
mod cell_area;
pub(crate) use cell_area::ranges_overlap;
pub use cell_area::{CellArea, parse_a1_range};

#[path = "Core/PageMarginsModel.rs"]
mod core_page_margins_model;
pub(crate) use core_page_margins_model::PageMarginsModel;

#[path = "Core/HeaderFooterModel.rs"]
mod core_header_footer_model;
pub(crate) use core_header_footer_model::HeaderFooterModel;

#[path = "Core/PrintOptionsModel.rs"]
mod core_print_options_model;
pub(crate) use core_print_options_model::PrintOptionsModel;

#[path = "Core/PageSetupModel.rs"]
mod core_page_setup_model;
pub(crate) use core_page_setup_model::{PageBreakModel, PageSetupModel};

#[path = "Core/ValidationModel.rs"]
mod core_validation_model;
pub(crate) use core_validation_model::ValidationModel;

#[path = "Core/ConditionalFormattingModel.rs"]
mod core_conditional_formatting_model;
pub(crate) use core_conditional_formatting_model::ConditionalFormattingModel;

#[path = "Core/FormatConditionModel.rs"]
mod core_format_condition_model;
pub(crate) use core_format_condition_model::FormatConditionModel;

#[path = "Core/CellAddress.rs"]
mod core_cell_address;
pub use core_cell_address::parse_cell_ref_a1;
pub(crate) use core_cell_address::{parse_a1_address, to_a1_address};

#[path = "Core/DateSerialConverter.rs"]
mod core_date_serial_converter;
pub(crate) use core_date_serial_converter::{
    datetime_from_excel_serial, excel_serial_from_datetime,
};

#[path = "Worksheet.rs"]
mod worksheet;
pub(crate) use worksheet::ChartsheetData;
pub use worksheet::{ColumnProperties, FreezePane, RowProperties, Worksheet};

#[path = "Workbook.rs"]
mod workbook;
pub use workbook::Workbook;

#[path = "PageSetup.rs"]
mod page_setup;
pub use page_setup::PageSetup;

#[path = "Validation.rs"]
mod validation;
pub use validation::Validation;

#[path = "ValidationCollection.rs"]
mod validation_collection;
pub use validation_collection::ValidationCollection;

#[path = "ConditionalFormattingCollection.rs"]
mod conditional_formatting_collection;
pub use conditional_formatting_collection::ConditionalFormattingCollection;

#[path = "FormatConditionCollection.rs"]
mod format_condition_collection;
pub use format_condition_collection::FormatConditionCollection;

#[path = "FormatCondition.rs"]
mod format_condition;
pub use format_condition::FormatCondition;

#[path = "Cell.rs"]
mod cell;
pub use cell::{Cell, CellMut};

#[path = "Cells.rs"]
mod cells;
pub use cells::{Cells, CellsMut};

#[path = "WorksheetCollection.rs"]
mod worksheet_collection;
pub use worksheet_collection::{
    WorksheetCollection, WorksheetCollectionMut, Worksheets, WorksheetsMut,
};

#[path = "Row.rs"]
mod row;
pub use row::{Row, RowMut};

#[path = "RowCollection.rs"]
mod row_collection;
pub use row_collection::{RowCollection, RowCollectionMut, Rows, RowsMut};

#[path = "Column.rs"]
mod column;
pub use column::{Column, ColumnMut};

#[path = "ColumnCollection.rs"]
mod column_collection;
pub use column_collection::{ColumnCollection, ColumnCollectionMut, Columns, ColumnsMut};

#[path = "XlsxWorkbookSerializerCommon.rs"]
mod xlsx_workbook_serializer_common;
pub(crate) use xlsx_workbook_serializer_common::{
    RelationshipRecord, apply_workbook_metadata_from_workbook_xml, collect_shared_strings,
    content_types_xml, extract_inline_string, parse_content_type_overrides,
    parse_relationship_records, parse_shared_strings, parse_workbook_date_system,
    parse_workbook_protection, parse_workbook_relationships, parse_workbook_sheets,
    read_zip_entry_to_bytes, read_zip_entry_to_string, renumber_chart_companion_target,
    resolve_chart_companion_path, resolved_chart_related_part_path, rich_inline_string_xml,
    root_rels_xml, shared_string_index_map, shared_strings_xml, workbook_rels_xml, workbook_xml,
    worksheet_part_paths, write_zip_entry,
};

#[path = "XlsxWorkbookStyles.rs"]
mod xlsx_workbook_styles;
pub(crate) use xlsx_workbook_styles::{
    ParsedStyleInfo, collect_custom_styles, collect_differential_styles, custom_style_index_map,
    differential_style_index_map, parse_differential_style_infos, parse_style_infos,
    required_differential_style_count_for_auto_filters, style_from_parsed_info, styles_xml,
    workbook_default_style,
};

#[path = "XlsxWorkbookWorksheetWriter.rs"]
mod xlsx_workbook_worksheet_writer;
pub(crate) use xlsx_workbook_worksheet_writer::{
    column_properties_xml, formula_cached_value_xml, freeze_pane_xml, normalize_formula,
    style_attribute_for_cell, worksheet_protection_xml,
};

#[path = "XlsxWorkbookPageSetup.rs"]
mod xlsx_workbook_page_setup;
pub(crate) use xlsx_workbook_page_setup::{
    apply_defined_names_from_workbook_xml, apply_page_setup_defined_names_from_workbook_xml,
    apply_page_setup_from_xml, column_breaks_xml, header_footer_xml, page_margins_xml,
    page_setup_xml, print_options_xml, row_breaks_xml, sheet_properties_xml,
    workbook_defined_names_xml,
};

#[path = "XlsxWorkbookValidations.rs"]
mod xlsx_workbook_validations;
pub(crate) use xlsx_workbook_validations::{apply_validations_from_xml, data_validations_xml};

#[path = "XlsxWorkbookConditionalFormatting.rs"]
mod xlsx_workbook_conditional_formatting;
pub(crate) use xlsx_workbook_conditional_formatting::{
    apply_conditional_formattings_from_xml, conditional_formatting_xml,
};

#[path = "XlsxWorkbookAutoFilter.rs"]
mod xlsx_workbook_auto_filter;
pub(crate) use xlsx_workbook_auto_filter::{apply_auto_filter_from_xml, auto_filter_xml};

#[path = "XlsxWorkbookHyperlinks.rs"]
mod xlsx_workbook_hyperlinks;
pub(crate) use xlsx_workbook_hyperlinks::{
    hyperlink_relationship_entries, load_hyperlinks_for_worksheet, worksheet_hyperlinks_xml,
    worksheet_uses_relationship_namespace,
};

#[path = "XlsxWorkbookComments.rs"]
mod xlsx_workbook_comments;
pub(crate) use xlsx_workbook_comments::{
    CommentPartPaths, comment_content_type, comment_part_paths, comment_relationship_entries,
    comments_relationship_type, load_comments_for_worksheet, relationship_target_by_type,
    vml_drawing_relationship_type, worksheet_comments_xml, worksheet_legacy_drawing_xml,
    worksheet_uses_comments, worksheet_vml_drawing_xml,
};

#[path = "XlsxWorkbookPictures.rs"]
mod xlsx_workbook_pictures;
pub(crate) use xlsx_workbook_pictures::{
    LoadedChartPackage, chart_content_type, chart_ex_content_type, chart_ex_part_path,
    chart_part_path, chart_part_paths, chart_relationships_path, drawing_content_type,
    load_pictures_for_worksheet, media_part_path, picture_relationship_entries,
    relationship_target_from, worksheet_drawing_part_path, worksheet_drawing_part_xml,
    worksheet_drawing_relationships_xml, worksheet_drawing_xml, worksheet_uses_pictures,
};

#[path = "XlsxWorkbookTables.rs"]
mod xlsx_workbook_tables;
pub(crate) use xlsx_workbook_tables::{
    load_tables_for_worksheet, table_content_type, table_part_path, table_relationship_entries,
    worksheet_table_parts_xml, worksheet_table_xml, worksheet_uses_tables,
};

#[path = "XlsxWorkbookSparklines.rs"]
mod xlsx_workbook_sparklines;
pub(crate) use xlsx_workbook_sparklines::{apply_sparklines_from_xml, worksheet_sparklines_xml};

#[path = "XlsxWorkbookArchiveHelpers.rs"]
mod xlsx_workbook_archive_helpers;
pub(crate) use xlsx_workbook_archive_helpers::xml_escape;

#[path = "DisplayValueFormatter.rs"]
mod display_value_formatter;
pub(crate) use display_value_formatter::display_string_for_cell;

#[path = "XlsxDocumentProperties.rs"]
mod xlsx_document_properties;
pub(crate) use xlsx_document_properties::{
    build_core_properties_xml, build_extended_properties_xml, core_properties_content_type,
    extended_properties_content_type, load_document_properties, root_rels_document_properties,
};

#[path = "XlsxWorkbookSerializer.rs"]
mod xlsx_workbook_serializer;
pub(crate) use xlsx_workbook_serializer::{load_workbook, save_workbook};
pub(crate) use xlsx_workbook_serializer::{load_workbook_from_reader, save_workbook_to_writer};

#[path = "XlsxWorkbookWorksheetLoader.rs"]
mod xlsx_workbook_worksheet_loader;
pub(crate) use xlsx_workbook_worksheet_loader::load_worksheet_xml;

#[derive(Debug, Clone, PartialEq)]
pub enum CellsError {
    SheetNotFound(String),
    WorksheetIndexOutOfRange(usize),
    InvalidSheetName,
    InvalidZoom(i32),
    InvalidCellReference(String),
    InvalidInput(String),
    IndexOutOfRange(String),
    Io(String),
    OverlappingMergedRange,
    Unsupported(&'static str),
}

impl Display for CellsError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            CellsError::SheetNotFound(name) => write!(f, "worksheet not found: {name}"),
            CellsError::WorksheetIndexOutOfRange(index) => {
                write!(f, "worksheet index out of range: {index}")
            }
            CellsError::InvalidSheetName => write!(f, "worksheet name cannot be empty"),
            CellsError::InvalidZoom(value) => write!(f, "zoom must be between 10 and 400: {value}"),
            CellsError::InvalidCellReference(value) => write!(f, "invalid cell reference: {value}"),
            CellsError::InvalidInput(message) => write!(f, "{message}"),
            CellsError::IndexOutOfRange(message) => write!(f, "{message}"),
            CellsError::Io(message) => write!(f, "{message}"),
            CellsError::OverlappingMergedRange => {
                write!(f, "merged range overlaps an existing merged range")
            }
            CellsError::Unsupported(feature) => write!(f, "feature not implemented yet: {feature}"),
        }
    }
}

impl std::error::Error for CellsError {}

impl CellsError {
    pub fn csharp_exception_type_name(&self) -> &'static str {
        match self {
            CellsError::Unsupported("xlsx load") => "WorkbookLoadException",
            CellsError::Unsupported("xlsx save") => "WorkbookSaveException",
            CellsError::Unsupported(_) => "UnsupportedFeatureException",
            _ => "CellsException",
        }
    }

    pub fn to_cells_exception(&self) -> CellsException {
        CellsException::new(self.to_string())
    }

    pub fn to_workbook_load_exception(&self) -> WorkbookLoadException {
        WorkbookLoadException::new(self.to_string())
    }

    pub fn to_workbook_save_exception(&self) -> WorkbookSaveException {
        WorkbookSaveException::new(self.to_string())
    }

    pub fn to_invalid_file_format_exception(&self) -> InvalidFileFormatException {
        InvalidFileFormatException::new(self.to_string())
    }

    pub fn to_formula_exception(&self) -> FormulaException {
        FormulaException::new(self.to_string())
    }

    pub fn to_style_exception(&self) -> StyleException {
        StyleException::new(self.to_string())
    }

    pub fn to_unsupported_feature_exception(&self) -> UnsupportedFeatureException {
        UnsupportedFeatureException::new(self.to_string())
    }
}

impl From<CellsError> for CellsException {
    fn from(value: CellsError) -> Self {
        value.to_cells_exception()
    }
}

impl From<CellsError> for WorkbookLoadException {
    fn from(value: CellsError) -> Self {
        value.to_workbook_load_exception()
    }
}

impl From<CellsError> for WorkbookSaveException {
    fn from(value: CellsError) -> Self {
        value.to_workbook_save_exception()
    }
}

impl From<CellsError> for InvalidFileFormatException {
    fn from(value: CellsError) -> Self {
        value.to_invalid_file_format_exception()
    }
}

impl From<CellsError> for FormulaException {
    fn from(value: CellsError) -> Self {
        value.to_formula_exception()
    }
}

impl From<CellsError> for StyleException {
    fn from(value: CellsError) -> Self {
        value.to_style_exception()
    }
}

impl From<CellsError> for UnsupportedFeatureException {
    fn from(value: CellsError) -> Self {
        value.to_unsupported_feature_exception()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CellValue {
    String(String),
    Number(f64),
    Bool(bool),
    DateTime(DateTime<Utc>),
    /// A cached error result such as `#DIV/0!` or `#N/A`, stored verbatim so it
    /// round-trips as an Excel error (`t="e"`) rather than a literal string.
    Error(String),
    Formula(String),
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PreservedPartData {
    Bytes(Vec<u8>),
    // A standalone ZIP entry, independent of the input file's lifetime.
    Archived(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PreservedPackagePart {
    pub path: String,
    pub content_type: String,
    pub data: PreservedPartData,
}

impl CellValue {
    pub fn get_type(&self) -> CellValueType {
        match self {
            CellValue::String(_) => CellValueType::IsString,
            CellValue::Number(_) => CellValueType::IsNumeric,
            CellValue::Bool(_) => CellValueType::IsBool,
            CellValue::DateTime(_) => CellValueType::IsDateTime,
            CellValue::Error(_) => CellValueType::IsError,
            CellValue::Formula(_) => CellValueType::IsUnknown,
            CellValue::Empty => CellValueType::IsNull,
        }
    }

    pub fn as_i32(&self) -> Option<i32> {
        match self {
            CellValue::Number(value)
                if value.is_finite()
                    && value.fract() == 0.0
                    && *value >= i32::MIN as f64
                    && *value <= i32::MAX as f64 =>
            {
                Some(*value as i32)
            }
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            CellValue::Number(value)
                if value.is_finite()
                    && value.fract() == 0.0
                    && *value >= i64::MIN as f64
                    && *value <= i64::MAX as f64 =>
            {
                Some(*value as i64)
            }
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            CellValue::Number(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            CellValue::Bool(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_datetime(&self) -> Option<DateTime<Utc>> {
        match self {
            CellValue::DateTime(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            CellValue::String(value) | CellValue::Formula(value) => Some(value.as_str()),
            _ => None,
        }
    }

    pub fn as_string(&self) -> Option<String> {
        self.as_str().map(str::to_string)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CellObjectValue {
    String(String),
    Number(f64),
    Bool(bool),
    DateTime(DateTime<Utc>),
    Empty,
}

impl From<String> for CellObjectValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for CellObjectValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_string())
    }
}

impl From<bool> for CellObjectValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<DateTime<Utc>> for CellObjectValue {
    fn from(value: DateTime<Utc>) -> Self {
        Self::DateTime(value)
    }
}

impl From<u8> for CellObjectValue {
    fn from(value: u8) -> Self {
        Self::Number(value as f64)
    }
}

impl From<i16> for CellObjectValue {
    fn from(value: i16) -> Self {
        Self::Number(value as f64)
    }
}

impl From<i32> for CellObjectValue {
    fn from(value: i32) -> Self {
        Self::Number(value as f64)
    }
}

impl From<i64> for CellObjectValue {
    fn from(value: i64) -> Self {
        Self::Number(value as f64)
    }
}

impl From<f32> for CellObjectValue {
    fn from(value: f32) -> Self {
        Self::Number(value as f64)
    }
}

impl From<f64> for CellObjectValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<char> for CellObjectValue {
    fn from(value: char) -> Self {
        Self::String(value.to_string())
    }
}

impl From<CellValue> for CellObjectValue {
    fn from(value: CellValue) -> Self {
        match value {
            CellValue::String(value) | CellValue::Formula(value) | CellValue::Error(value) => {
                Self::String(value)
            }
            CellValue::Number(value) => Self::Number(value),
            CellValue::Bool(value) => Self::Bool(value),
            CellValue::DateTime(value) => Self::DateTime(value),
            CellValue::Empty => Self::Empty,
        }
    }
}

impl<T> From<Option<T>> for CellObjectValue
where
    T: Into<CellObjectValue>,
{
    fn from(value: Option<T>) -> Self {
        match value {
            Some(value) => value.into(),
            None => Self::Empty,
        }
    }
}

impl From<()> for CellObjectValue {
    fn from(_: ()) -> Self {
        Self::Empty
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRef {
    pub row: u32,
    pub column: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRange {
    pub start: CellRef,
    pub end: CellRef,
}

#[derive(Clone, Copy)]
pub(crate) struct WorksheetPtr {
    ptr: *mut Worksheet,
}

#[allow(unsafe_code)]
impl WorksheetPtr {
    pub(crate) fn from_mut(worksheet: &mut Worksheet) -> Self {
        Self {
            ptr: worksheet as *mut Worksheet,
        }
    }

    pub(crate) fn as_ref(&self) -> &Worksheet {
        // SAFETY: Callers construct WorksheetPtr only from live worksheet-owned facades.
        unsafe { &*self.ptr }
    }

    pub(crate) fn as_mut(&mut self) -> &mut Worksheet {
        // SAFETY: Mutable access is only used through facade types that scope mutation to the
        // current handle and enforce worksheet-level borrow guards where needed.
        unsafe { &mut *self.ptr }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct VecOwnerPtr<T> {
    ptr: *mut Vec<T>,
}

#[allow(unsafe_code)]
impl<T> VecOwnerPtr<T> {
    pub(crate) fn from_mut(owner: &mut Vec<T>) -> Self {
        Self {
            ptr: owner as *mut Vec<T>,
        }
    }

    pub(crate) fn as_ref(&self) -> &Vec<T> {
        // SAFETY: Callers construct VecOwnerPtr only from live collection-backed facades.
        unsafe { &*self.ptr }
    }

    pub(crate) fn as_mut(&mut self) -> &mut Vec<T> {
        // SAFETY: Mutable access is scoped to the owning facade value that created this pointer.
        unsafe { &mut *self.ptr }
    }
}

fn add_group_separators(raw: &str) -> String {
    let (sign, unsigned) = if let Some(rest) = raw.strip_prefix('-') {
        ("-", rest)
    } else {
        ("", raw)
    };

    let mut split = unsigned.splitn(2, '.');
    let int_part = split.next().unwrap_or("");
    let frac_part = split.next();

    let mut grouped_rev = String::new();
    for (i, ch) in int_part.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            grouped_rev.push(',');
        }
        grouped_rev.push(ch);
    }

    let grouped_int: String = grouped_rev.chars().rev().collect();
    match frac_part {
        Some(frac) => format!("{sign}{grouped_int}.{frac}"),
        None => format!("{sign}{grouped_int}"),
    }
}
