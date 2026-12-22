use super::*;

pub(crate) fn workbook_defined_names_xml(
    workbook: &Workbook,
) -> Result<Option<String>, CellsError> {
    let mut entries = workbook.global_builtin_names_xml.clone();

    for defined_name in &workbook.defined_names {
        let mut attrs = String::new();
        if let Some(local_sheet_index) = defined_name.local_sheet_index {
            attrs.push_str(&format!(r#" localSheetId="{local_sheet_index}""#));
        }
        if defined_name.hidden {
            attrs.push_str(r#" hidden="1""#);
        }
        if !defined_name.comment.is_empty() {
            attrs.push_str(&format!(
                r#" comment="{}""#,
                xml_escape(&defined_name.comment)
            ));
        }
        let formula = if let Some(original) = &defined_name.preserved_formula {
            attrs.push_str(r#" xml:space="preserve""#);
            original
        } else {
            &defined_name.formula
        };
        entries.push_str(&format!(
            r#"<definedName name="{}"{}>{}</definedName>"#,
            xml_escape(&defined_name.name),
            attrs,
            xml_escape(formula)
        ));
    }

    for (sheet_index, worksheet) in workbook.worksheets().iter().enumerate() {
        let print_area = if let Some(formula) = &worksheet.page_setup.original_print_area_formula {
            formula.clone()
        } else {
            normalize_print_area_list(worksheet.page_setup.get_print_area(), worksheet.name())?
        };
        if !print_area.is_empty() {
            entries.push_str(&format!(
                r#"<definedName name="{}" localSheetId="{sheet_index}">{}</definedName>"#,
                DefinedNameUtility::PRINT_AREA_DEFINED_NAME,
                xml_escape(&print_area)
            ));
        }

        let print_titles =
            build_print_titles_defined_name_text(worksheet.page_setup(), worksheet.name())?;
        if !print_titles.is_empty() {
            entries.push_str(&format!(
                r#"<definedName name="{}" localSheetId="{sheet_index}">{}</definedName>"#,
                DefinedNameUtility::PRINT_TITLES_DEFINED_NAME,
                xml_escape(&print_titles)
            ));
        }

        if !worksheet.auto_filter.range.is_empty() {
            let filter_range = qualify_reference(
                worksheet.name(),
                &normalize_area_reference(&remove_worksheet_qualifier(
                    &worksheet.auto_filter.range,
                )?)?,
            );
            entries.push_str(&format!(
                r#"<definedName name="{}" localSheetId="{sheet_index}" hidden="1">{}</definedName>"#,
                DefinedNameUtility::FILTER_DATABASE_DEFINED_NAME,
                xml_escape(&filter_range)
            ));
        } else if let Some(name) = &worksheet.standalone_filter_database_xml {
            entries.push_str(name);
        }
    }

    if entries.is_empty() {
        Ok(None)
    } else {
        Ok(Some(format!("<definedNames>{entries}</definedNames>")))
    }
}

pub(crate) fn apply_page_setup_defined_names_from_workbook_xml(
    workbook: &mut Workbook,
    workbook_xml: &str,
) -> Result<(), CellsError> {
    let doc = roxmltree::Document::parse(workbook_xml)
        .map_err(|_| CellsError::Unsupported("xlsx load"))?;
    for defined_name in doc.descendants().filter(|n| n.has_tag_name("definedName")) {
        let Some(name) = defined_name.attribute("name") else {
            continue;
        };
        // Workbook-scoped print and filter names do not belong to any single
        // worksheet's page setup, even when their formulas refer to a sheet.
        if defined_name.attribute("localSheetId").is_none()
            && DefinedNameUtility::is_reserved_name(name)
        {
            let raw =
                xlsx_workbook_serializer::namespaced_xml_fragment(workbook_xml, defined_name)?;
            workbook.global_builtin_names_xml.push_str(&raw);
            continue;
        }
        // Advanced filters can define a source range without an autoFilter element.
        if name.eq_ignore_ascii_case(DefinedNameUtility::FILTER_DATABASE_DEFINED_NAME) {
            let raw =
                xlsx_workbook_serializer::namespaced_xml_fragment(workbook_xml, defined_name)?;
            if let Some(index) = defined_name.attribute("localSheetId") {
                if let Some(sheet) = index
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| workbook.worksheets.get_mut(i))
                {
                    if sheet.auto_filter.range.is_empty() {
                        sheet.standalone_filter_database_xml = Some(raw);
                    }
                }
            }
            continue;
        }
        if !name.eq_ignore_ascii_case(DefinedNameUtility::PRINT_AREA_DEFINED_NAME)
            && !name.eq_ignore_ascii_case(DefinedNameUtility::PRINT_TITLES_DEFINED_NAME)
        {
            continue;
        }

        let Some(sheet_index) = defined_name
            .attribute("localSheetId")
            .and_then(|v| v.parse::<usize>().ok())
        else {
            continue;
        };
        let Some(worksheet) = workbook.worksheets.get_mut(sheet_index) else {
            continue;
        };
        let text = defined_name.text().unwrap_or_default().trim();
        if text.is_empty() {
            continue;
        }

        if name.eq_ignore_ascii_case(DefinedNameUtility::PRINT_AREA_DEFINED_NAME) {
            // Function arguments can contain commas, sheet names and ranges.
            // Preserve the expression before splitting a list of static areas.
            if is_print_area_function(text) {
                worksheet.page_setup.original_print_area_formula = Some(text.to_string());
                continue;
            }
            match normalize_loaded_print_area(text) {
                Ok(area) => worksheet.page_setup.model.print_area = Some(area),
                // A print area can refer to a name backed by a dynamic formula.
                // Keep that reference intact, just like structured table references.
                Err(_)
                    if text.contains("#REF!")
                        || (text.contains('[') && text.ends_with(']'))
                        || is_named_print_area(
                            text,
                            worksheet.name(),
                            sheet_index,
                            &workbook.defined_names,
                        ) =>
                {
                    worksheet.page_setup.original_print_area_formula = Some(text.to_string());
                }
                Err(error) => return Err(error),
            }
        } else {
            // Excel retains broken references and rectangular legacy titles
            // without treating the rectangle as whole rows or columns.
            let mut page_setup = worksheet.page_setup.clone();
            match parse_loaded_print_titles(text, &mut page_setup) {
                Ok(()) => worksheet.page_setup = page_setup,
                Err(_) if text.contains("#REF!") || is_rectangular_print_title(text) => {
                    worksheet.page_setup.original_print_titles_formula = Some(text.to_string());
                }
                Err(error) => return Err(error),
            }
        }
    }

    Ok(())
}

pub(crate) fn apply_defined_names_from_workbook_xml(
    workbook: &mut Workbook,
    workbook_xml: &str,
) -> Result<(), CellsError> {
    let doc = roxmltree::Document::parse(workbook_xml)
        .map_err(|_| CellsError::Unsupported("xlsx load"))?;
    workbook.defined_names.clear();
    // Some exports repeat the same XML entry. Conflicting definitions still
    // go through the workbook's usual scope and uniqueness validation.
    let mut seen_entries = std::collections::HashSet::new();
    for defined_name in doc.descendants().filter(|n| n.has_tag_name("definedName")) {
        let Some(name) = defined_name.attribute("name") else {
            continue;
        };
        if DefinedNameUtility::is_reserved_name(name)
            || !seen_entries.insert(&workbook_xml[defined_name.range()])
        {
            continue;
        }

        let formula = defined_name.text().unwrap_or_default();
        if formula.trim().is_empty() {
            continue;
        }

        let local_sheet_index = defined_name
            .attribute("localSheetId")
            .and_then(|value| value.parse::<usize>().ok());
        let normalized_name = DefinedNameUtility::normalize_name(name)?;

        let space = defined_name.attribute(("http://www.w3.org/XML/1998/namespace", "space"));
        workbook.defined_names.push(DefinedNameData {
            name: normalized_name,
            formula: DefinedNameUtility::normalize_formula(formula)?,
            preserved_formula: (space == Some("preserve")).then(|| formula.to_string()),
            local_sheet_index,
            hidden: defined_name
                .attribute("hidden")
                .map(|value| matches!(value, "1" | "true" | "TRUE"))
                .unwrap_or(false),
            comment: DefinedNameUtility::normalize_comment(
                defined_name.attribute("comment").unwrap_or_default(),
            ),
        });
    }

    workbook.validate_defined_names()
}

pub(crate) fn sheet_properties_xml(
    page_setup: &PageSetup,
    tab_color: Option<ColorValue>,
    original_tab_color_xml: Option<&str>,
    original_outline_properties_xml: Option<&str>,
    sheet_property_attributes: &str,
) -> Option<String> {
    let model = &page_setup.model;
    let has_setup = model.fit_to_page.is_some() || model.auto_page_breaks.is_some();
    if !has_setup
        && sheet_property_attributes.is_empty()
        && tab_color.is_none()
        && original_tab_color_xml.is_none()
        && original_outline_properties_xml.is_none()
    {
        return None;
    }

    let mut xml = format!("<sheetPr{sheet_property_attributes}>");
    if let Some(original) = original_tab_color_xml {
        xml.push_str(original);
    } else if let Some(color) = tab_color {
        xml.push_str(&format!(
            r#"<tabColor rgb="{:02X}{:02X}{:02X}{:02X}"/>"#,
            color.a, color.r, color.g, color.b
        ));
    }
    if let Some(outline) = original_outline_properties_xml {
        xml.push_str(outline);
    }
    if has_setup {
        xml.push_str("<pageSetUpPr");
        if let Some(fit) = model.fit_to_page {
            xml.push_str(&format!(r#" fitToPage="{}""#, u8::from(fit)));
        }
        if let Some(auto) = model.auto_page_breaks {
            xml.push_str(&format!(r#" autoPageBreaks="{}""#, u8::from(auto)));
        }
        xml.push_str("/>");
    }
    xml.push_str("</sheetPr>");
    Some(xml)
}

pub(crate) fn print_options_xml(page_setup: &PageSetup) -> Option<String> {
    if !page_setup.get_print_gridlines()
        && page_setup.model.print_options.grid_lines_set.is_none()
        && !page_setup.get_print_headings()
        && !page_setup.get_center_horizontally()
        && !page_setup.get_center_vertically()
    {
        return None;
    }

    let mut xml = String::from("<printOptions");
    if page_setup.get_print_headings() {
        xml.push_str(r#" headings="1""#);
    }
    if page_setup.get_print_gridlines() {
        xml.push_str(r#" gridLines="1""#);
    }
    if let Some(set) = page_setup.model.print_options.grid_lines_set {
        xml.push_str(&format!(r#" gridLinesSet="{}""#, u8::from(set)));
    }
    if page_setup.get_center_horizontally() {
        xml.push_str(r#" horizontalCentered="1""#);
    }
    if page_setup.get_center_vertically() {
        xml.push_str(r#" verticalCentered="1""#);
    }
    xml.push_str("/>");
    Some(xml)
}

pub(crate) fn page_margins_xml(page_setup: &PageSetup) -> Option<String> {
    let margins = &page_setup.model.margins;
    if !page_setup.explicit_margins && margins == &PageMarginsModel::default() {
        return None;
    }

    Some(format!(
        "<pageMargins left=\"{}\" right=\"{}\" top=\"{}\" bottom=\"{}\" header=\"{}\" footer=\"{}\"/>",
        margins.left, margins.right, margins.top, margins.bottom, margins.header, margins.footer
    ))
}

pub(crate) fn page_setup_xml(page_setup: &PageSetup) -> Option<String> {
    if page_setup.model.paper_size == 0
        && page_setup.model.orientation == PageOrientation::Default
        && page_setup.model.first_page_number.is_none()
        && page_setup.model.use_first_page_number.is_none()
        && page_setup.model.scale.is_none()
        && page_setup.model.fit_to_width.is_none()
        && page_setup.model.fit_to_height.is_none()
        && page_setup.model.extra_setup_attributes.is_empty()
        && page_setup.model.printer_settings_relationship_id.is_none()
    {
        return None;
    }

    let mut xml = String::from("<pageSetup");
    xml.push_str(&page_setup.model.extra_setup_attributes);
    if page_setup.model.paper_size > 0 {
        xml.push_str(&format!(r#" paperSize="{}""#, page_setup.model.paper_size));
    }
    if let Some(value) = page_setup.model.scale {
        xml.push_str(&format!(r#" scale="{value}""#));
    }
    if let Some(value) = page_setup.model.fit_to_width {
        xml.push_str(&format!(r#" fitToWidth="{value}""#));
    }
    if let Some(value) = page_setup.model.fit_to_height {
        xml.push_str(&format!(r#" fitToHeight="{value}""#));
    }
    if let Some(value) = page_setup.model.first_page_number {
        xml.push_str(&format!(r#" firstPageNumber="{value}""#));
    }
    if let Some(enabled) = page_setup.model.use_first_page_number {
        xml.push_str(&format!(r#" useFirstPageNumber="{}""#, u8::from(enabled)));
    }
    match page_setup.model.orientation {
        PageOrientation::Portrait => xml.push_str(r#" orientation="portrait""#),
        PageOrientation::Landscape => xml.push_str(r#" orientation="landscape""#),
        PageOrientation::Default => {}
    }
    if let Some(relationship_id) = page_setup.model.printer_settings_relationship_id.as_deref() {
        xml.push_str(&format!(r#" r:id="{}""#, xml_escape(relationship_id)));
    }
    xml.push_str("/>");
    Some(xml)
}

pub(crate) fn header_footer_xml(page_setup: &PageSetup) -> Option<String> {
    let header_footer = &page_setup.model.header_footer;
    let has_header = header_footer.left_header.is_some()
        || header_footer.center_header.is_some()
        || header_footer.right_header.is_some();
    let has_footer = header_footer.left_footer.is_some()
        || header_footer.center_footer.is_some()
        || header_footer.right_footer.is_some();
    if !has_header
        && !has_footer
        && header_footer.attributes_xml.is_empty()
        && header_footer.other_pages_xml.is_empty()
    {
        return None;
    }

    let mut xml = format!("<headerFooter{}>", header_footer.attributes_xml);
    if has_header {
        let text = compose_header_footer_text(
            header_footer.left_header.as_deref(),
            header_footer.center_header.as_deref(),
            header_footer.right_header.as_deref(),
        );
        write_header_footer_text(&mut xml, "oddHeader", &text);
    }
    if has_footer {
        let text = compose_header_footer_text(
            header_footer.left_footer.as_deref(),
            header_footer.center_footer.as_deref(),
            header_footer.right_footer.as_deref(),
        );
        write_header_footer_text(&mut xml, "oddFooter", &text);
    }
    xml.push_str(&header_footer.other_pages_xml);
    xml.push_str("</headerFooter>");
    Some(xml)
}

fn write_header_footer_text(xml: &mut String, tag: &str, text: &str) {
    let space = if text.trim() == text {
        ""
    } else {
        r#" xml:space="preserve""#
    };
    xml.push_str(&format!("<{tag}{space}>{}</{tag}>", xml_escape(text)));
}

pub(crate) fn row_breaks_xml(page_setup: &PageSetup) -> Option<String> {
    breaks_xml("rowBreaks", &page_setup.model.horizontal_page_breaks)
}

pub(crate) fn column_breaks_xml(page_setup: &PageSetup) -> Option<String> {
    breaks_xml("colBreaks", &page_setup.model.vertical_page_breaks)
}

fn breaks_xml(element_name: &str, values: &[PageBreakModel]) -> Option<String> {
    if values.is_empty() {
        return None;
    }

    let mut ordered = values.to_vec();
    ordered.sort_by_key(|brk| brk.id);
    let manual_count = ordered.iter().filter(|brk| brk.manual).count();
    let mut xml = format!(
        r#"<{element_name} count="{}" manualBreakCount="{manual_count}">"#,
        ordered.len()
    );
    for brk in ordered {
        xml.push_str(&format!(r#"<brk id="{}""#, brk.id));
        if let Some(min) = brk.min {
            xml.push_str(&format!(r#" min="{min}""#));
        }
        if let Some(max) = brk.max {
            xml.push_str(&format!(r#" max="{max}""#));
        }
        if brk.manual {
            xml.push_str(r#" man="1""#);
        }
        if brk.pivot {
            xml.push_str(r#" pt="1""#);
        }
        xml.push_str("/>");
    }
    xml.push_str(&format!("</{element_name}>"));
    Some(xml)
}

fn compose_header_footer_text(
    left: Option<&str>,
    center: Option<&str>,
    right: Option<&str>,
) -> String {
    let mut text = String::new();
    if let Some(value) = left.filter(|value| !value.is_empty()) {
        text.push_str("&L");
        text.push_str(value);
    }
    if let Some(value) = center.filter(|value| !value.is_empty()) {
        text.push_str("&C");
        text.push_str(value);
    }
    if let Some(value) = right.filter(|value| !value.is_empty()) {
        text.push_str("&R");
        text.push_str(value);
    }
    text
}

fn build_print_titles_defined_name_text(
    page_setup: &PageSetup,
    sheet_name: &str,
) -> Result<String, CellsError> {
    if let Some(formula) = &page_setup.original_print_titles_formula {
        return Ok(formula.clone());
    }
    let mut segments = Vec::new();
    let rows = normalize_title_rows(page_setup.get_print_title_rows(), sheet_name)?;
    if !rows.is_empty() {
        segments.push(rows);
    }
    let columns = normalize_title_columns(page_setup.get_print_title_columns(), sheet_name)?;
    if !columns.is_empty() {
        segments.push(columns);
    }
    Ok(segments.join(","))
}

fn normalize_print_area_list(print_area: &str, sheet_name: &str) -> Result<String, CellsError> {
    if print_area.trim().is_empty() {
        return Ok(String::new());
    }

    let mut segments = Vec::new();
    for segment in split_reference_list(print_area) {
        segments.push(qualify_reference(
            sheet_name,
            &normalize_print_area_reference(&remove_worksheet_qualifier(&segment)?)?,
        ));
    }
    Ok(segments.join(","))
}

fn is_named_print_area(
    value: &str,
    sheet_name: &str,
    sheet_index: usize,
    names: &[DefinedNameData],
) -> bool {
    // A local name may include a quoted sheet name, itself containing '!' or apostrophes.
    let (reference, qualified) = match value.rsplit_once('!') {
        Some((sheet, name)) => {
            if !sheet.eq_ignore_ascii_case(sheet_name)
                && !sheet.eq_ignore_ascii_case(&quote_worksheet_name(sheet_name))
            {
                return false;
            }
            (name, true)
        }
        None => (value, false),
    };
    names.iter().any(|name| {
        (name.local_sheet_index == Some(sheet_index)
            || (!qualified && name.local_sheet_index.is_none()))
            && name.name.eq_ignore_ascii_case(reference)
    })
}

fn is_print_area_function(value: &str) -> bool {
    let Some((name, arguments)) = value.trim_start_matches('=').split_once('(') else {
        return false;
    };
    let name = name.trim();
    arguments.ends_with(')')
        && name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.'))
}

fn normalize_loaded_print_area(value: &str) -> Result<String, CellsError> {
    let mut segments = Vec::new();
    for segment in split_reference_list(value) {
        segments.push(normalize_print_area_reference(
            &remove_worksheet_qualifier(&segment)?,
        )?);
    }
    Ok(segments.join(","))
}

fn normalize_print_area_reference(value: &str) -> Result<String, CellsError> {
    if looks_like_column_range(value) {
        normalize_column_reference(value)
    } else if looks_like_row_range(value) {
        normalize_row_reference(value)
    } else {
        normalize_area_reference(value)
    }
}

fn is_rectangular_print_title(value: &str) -> bool {
    let segments = split_reference_list(value);
    let [segment] = segments.as_slice() else {
        return false;
    };
    remove_worksheet_qualifier(segment).is_ok_and(|reference| {
        reference.contains(':') && normalize_area_reference(&reference).is_ok()
    })
}

fn parse_loaded_print_titles(value: &str, page_setup: &mut PageSetup) -> Result<(), CellsError> {
    for segment in split_reference_list(value) {
        let unqualified = remove_worksheet_qualifier(&segment)?;
        if looks_like_row_range(&unqualified) {
            page_setup.model.print_title_rows = Some(normalize_row_reference(&unqualified)?);
        } else if looks_like_column_range(&unqualified) {
            page_setup.model.print_title_columns = Some(normalize_column_reference(&unqualified)?);
        } else {
            return Err(CellsError::InvalidCellReference(segment));
        }
    }
    Ok(())
}

fn normalize_title_rows(value: &str, sheet_name: &str) -> Result<String, CellsError> {
    if value.trim().is_empty() {
        return Ok(String::new());
    }
    Ok(qualify_reference(
        sheet_name,
        &normalize_row_reference(&remove_worksheet_qualifier(value)?)?,
    ))
}

fn normalize_title_columns(value: &str, sheet_name: &str) -> Result<String, CellsError> {
    if value.trim().is_empty() {
        return Ok(String::new());
    }
    Ok(qualify_reference(
        sheet_name,
        &normalize_column_reference(&remove_worksheet_qualifier(value)?)?,
    ))
}

fn split_reference_list(value: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut builder = String::new();
    let mut in_quotes = false;
    let chars: Vec<char> = value.chars().collect();
    let mut index = 0usize;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '\'' {
            builder.push(ch);
            if in_quotes && index + 1 < chars.len() && chars[index + 1] == '\'' {
                builder.push(chars[index + 1]);
                index += 2;
                continue;
            }
            in_quotes = !in_quotes;
            index += 1;
            continue;
        }
        if ch == ',' && !in_quotes {
            let part = builder.trim();
            if !part.is_empty() {
                parts.push(part.to_string());
            }
            builder.clear();
            index += 1;
            continue;
        }
        builder.push(ch);
        index += 1;
    }
    let last = builder.trim();
    if !last.is_empty() {
        parts.push(last.to_string());
    }
    parts
}

fn remove_worksheet_qualifier(value: &str) -> Result<String, CellsError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(CellsError::InvalidCellReference(value.to_string()));
    }
    if trimmed.starts_with("#REF!") {
        return Ok(trimmed.to_string());
    }
    if let Some(rest) = trimmed.strip_prefix('\'') {
        let mut index = 0usize;
        let chars: Vec<char> = rest.chars().collect();
        while index < chars.len() {
            if chars[index] == '\'' {
                if index + 1 < chars.len() && chars[index + 1] == '\'' {
                    index += 2;
                    continue;
                }
                break;
            }
            index += 1;
        }
        if index + 1 < chars.len() && chars[index + 1] == '!' {
            return Ok(chars[index + 2..].iter().collect());
        }
    }
    Ok(trimmed
        .split_once('!')
        .map(|(_, reference)| reference.to_string())
        .unwrap_or_else(|| trimmed.to_string()))
}

fn qualify_reference(sheet_name: &str, reference: &str) -> String {
    format!("{}!{reference}", quote_worksheet_name(sheet_name))
}

fn quote_worksheet_name(sheet_name: &str) -> String {
    format!("'{}'", sheet_name.replace('\'', "''"))
}

fn normalize_area_reference(value: &str) -> Result<String, CellsError> {
    let parts: Vec<&str> = value.split(':').collect();
    if parts.len() == 1 {
        let address = parse_absolute_cell_address(parts[0])?;
        return Ok(to_absolute_cell_reference(address));
    }
    if parts.len() != 2 {
        return Err(CellsError::InvalidCellReference(value.to_string()));
    }
    let first = parse_absolute_cell_address(parts[0])?;
    let last = parse_absolute_cell_address(parts[1])?;
    if last.row < first.row || last.column < first.column {
        return Err(CellsError::InvalidCellReference(value.to_string()));
    }
    Ok(format!(
        "{}:{}",
        to_absolute_cell_reference(first),
        to_absolute_cell_reference(last)
    ))
}

fn normalize_row_reference(value: &str) -> Result<String, CellsError> {
    let normalized = value.replace('$', "").trim().to_string();
    let parts: Vec<&str> = normalized.split(':').collect();
    if parts.len() != 2 {
        return Err(CellsError::InvalidCellReference(value.to_string()));
    }
    let first = parts[0]
        .parse::<u32>()
        .map_err(|_| CellsError::InvalidCellReference(value.to_string()))?;
    let last = parts[1]
        .parse::<u32>()
        .map_err(|_| CellsError::InvalidCellReference(value.to_string()))?;
    if first == 0 || last < first {
        return Err(CellsError::InvalidCellReference(value.to_string()));
    }
    Ok(format!("${first}:${last}"))
}

fn normalize_column_reference(value: &str) -> Result<String, CellsError> {
    let normalized = value.replace('$', "").trim().to_ascii_uppercase();
    let parts: Vec<&str> = normalized.split(':').collect();
    if parts.len() != 2 || !is_column_name(parts[0]) || !is_column_name(parts[1]) {
        return Err(CellsError::InvalidCellReference(value.to_string()));
    }
    Ok(format!("${}:${}", parts[0], parts[1]))
}

fn looks_like_row_range(value: &str) -> bool {
    value
        .replace('$', "")
        .split(':')
        .all(|part| part.parse::<u32>().is_ok())
}

fn looks_like_column_range(value: &str) -> bool {
    value.replace('$', "").split(':').all(is_column_name)
}

fn is_column_name(value: &str) -> bool {
    !value.trim().is_empty() && value.chars().all(|ch| ch.is_ascii_alphabetic())
}

fn parse_absolute_cell_address(value: &str) -> Result<CellRef, CellsError> {
    parse_cell_ref_a1(value.replace('$', "").trim())
}

fn to_absolute_cell_reference(address: CellRef) -> String {
    let reference = to_a1_address(address.row, address.column);
    let split_index = reference
        .chars()
        .position(|ch| ch.is_ascii_digit())
        .unwrap_or(reference.len());
    format!(
        "${}${}",
        &reference[..split_index],
        &reference[split_index..]
    )
}

pub(crate) fn apply_page_setup_from_xml(worksheet: &mut Worksheet, doc: &roxmltree::Document<'_>) {
    // Custom sheet views have their own page setup, breaks and headers.
    let sheet = doc.root_element();
    let flag = |value: &str| value == "1" || value.eq_ignore_ascii_case("true");
    // Excel stores the active scaling mode independently of the saved scale
    // and page counts. Both sets of values can exist even when inactive.
    if let Some(node) = sheet
        .children()
        .find(|n| n.has_tag_name("sheetPr"))
        .and_then(|pr| pr.children().find(|n| n.has_tag_name("pageSetUpPr")))
    {
        worksheet.page_setup.model.fit_to_page = node.attribute("fitToPage").map(flag);
        worksheet.page_setup.model.auto_page_breaks = node.attribute("autoPageBreaks").map(flag);
    }
    if let Some(node) = sheet.children().find(|n| n.has_tag_name("pageMargins")) {
        worksheet.page_setup.explicit_margins = true;
        if let Some(value) = node.attribute("left").and_then(|v| v.parse::<f64>().ok()) {
            worksheet.page_setup.model.margins.left = value;
        }
        if let Some(value) = node.attribute("right").and_then(|v| v.parse::<f64>().ok()) {
            worksheet.page_setup.model.margins.right = value;
        }
        if let Some(value) = node.attribute("top").and_then(|v| v.parse::<f64>().ok()) {
            worksheet.page_setup.model.margins.top = value;
        }
        if let Some(value) = node.attribute("bottom").and_then(|v| v.parse::<f64>().ok()) {
            worksheet.page_setup.model.margins.bottom = value;
        }
        if let Some(value) = node.attribute("header").and_then(|v| v.parse::<f64>().ok()) {
            worksheet.page_setup.model.margins.header = value;
        }
        if let Some(value) = node.attribute("footer").and_then(|v| v.parse::<f64>().ok()) {
            worksheet.page_setup.model.margins.footer = value;
        }
    }

    if let Some(node) = sheet.children().find(|n| n.has_tag_name("pageSetup")) {
        for name in [
            "horizontalDpi",
            "verticalDpi",
            "copies",
            "pageOrder",
            "blackAndWhite",
            "draft",
            "cellComments",
            "errors",
            "paperWidth",
            "paperHeight",
            "usePrinterDefaults",
        ] {
            if let Some(value) = node.attribute(name) {
                worksheet
                    .page_setup
                    .model
                    .extra_setup_attributes
                    .push_str(&format!(r#" {name}="{}""#, xml_escape(value)));
            }
        }
        worksheet.page_setup.model.printer_settings_relationship_id = node
            .attribute((
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                "id",
            ))
            .map(str::to_string);
        worksheet.page_setup.model.paper_size = node
            .attribute("paperSize")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0);
        worksheet.page_setup.model.first_page_number = node
            .attribute("firstPageNumber")
            .and_then(|v| v.parse::<i32>().ok());
        worksheet.page_setup.model.use_first_page_number =
            node.attribute("useFirstPageNumber").map(flag);
        worksheet.page_setup.model.scale =
            node.attribute("scale").and_then(|v| v.parse::<i32>().ok());
        worksheet.page_setup.model.fit_to_width = node
            .attribute("fitToWidth")
            .and_then(|v| v.parse::<i32>().ok());
        worksheet.page_setup.model.fit_to_height = node
            .attribute("fitToHeight")
            .and_then(|v| v.parse::<i32>().ok());
        worksheet.page_setup.model.orientation = match node.attribute("orientation") {
            Some("portrait") => PageOrientation::Portrait,
            Some("landscape") => PageOrientation::Landscape,
            _ => PageOrientation::Default,
        };
    }

    if let Some(node) = sheet.children().find(|n| n.has_tag_name("printOptions")) {
        worksheet.page_setup.model.print_options.grid_lines_set =
            node.attribute("gridLinesSet").map(flag);
        worksheet.page_setup.model.print_options.headings = node
            .attribute("headings")
            .is_some_and(|v| matches!(v, "1" | "true" | "TRUE"));
        worksheet.page_setup.model.print_options.grid_lines = node
            .attribute("gridLines")
            .is_some_and(|v| matches!(v, "1" | "true" | "TRUE"));
        worksheet.page_setup.model.print_options.horizontal_centered = node
            .attribute("horizontalCentered")
            .is_some_and(|v| matches!(v, "1" | "true" | "TRUE"));
        worksheet.page_setup.model.print_options.vertical_centered = node
            .attribute("verticalCentered")
            .is_some_and(|v| matches!(v, "1" | "true" | "TRUE"));
    }

    if let Some(node) = sheet.children().find(|n| n.has_tag_name("headerFooter")) {
        let model = &mut worksheet.page_setup.model.header_footer;
        for key in [
            "differentOddEven",
            "differentFirst",
            "scaleWithDoc",
            "alignWithMargins",
        ] {
            if let Some(value) = node.attribute(key) {
                model
                    .attributes_xml
                    .push_str(&format!(r#" {key}="{}""#, xml_escape(value)));
            }
        }
        for tag in ["evenHeader", "evenFooter", "firstHeader", "firstFooter"] {
            if let Some(item) = node.children().find(|n| n.has_tag_name(tag)) {
                write_header_footer_text(
                    &mut model.other_pages_xml,
                    tag,
                    item.text().unwrap_or_default(),
                );
            }
        }
        if let Some(header) = node.children().find(|n| n.has_tag_name("oddHeader")) {
            assign_header_footer_sections(
                header.text().unwrap_or_default(),
                &mut worksheet.page_setup.model.header_footer.left_header,
                &mut worksheet.page_setup.model.header_footer.center_header,
                &mut worksheet.page_setup.model.header_footer.right_header,
            );
        }
        if let Some(footer) = node.children().find(|n| n.has_tag_name("oddFooter")) {
            assign_header_footer_sections(
                footer.text().unwrap_or_default(),
                &mut worksheet.page_setup.model.header_footer.left_footer,
                &mut worksheet.page_setup.model.header_footer.center_footer,
                &mut worksheet.page_setup.model.header_footer.right_footer,
            );
        }
    }

    let read_breaks = |name: &str| {
        sheet
            .children()
            .find(|n| n.has_tag_name(name))
            .into_iter()
            .flat_map(|node| node.children())
            .filter(|n| n.has_tag_name("brk"))
            .filter_map(|brk| {
                Some(PageBreakModel {
                    id: brk.attribute("id")?.parse().ok()?,
                    min: brk.attribute("min").and_then(|v| v.parse().ok()),
                    max: brk.attribute("max").and_then(|v| v.parse().ok()),
                    manual: brk.attribute("man").is_some_and(flag),
                    pivot: brk.attribute("pt").is_some_and(flag),
                })
            })
            .collect()
    };
    worksheet.page_setup.model.horizontal_page_breaks = read_breaks("rowBreaks");
    worksheet.page_setup.model.vertical_page_breaks = read_breaks("colBreaks");
}

fn assign_header_footer_sections(
    value: &str,
    left: &mut Option<String>,
    center: &mut Option<String>,
    right: &mut Option<String>,
) {
    *left = None;
    *center = None;
    *right = None;
    if value.is_empty() {
        return;
    }

    let mut current_section = 'C';
    let mut buffer = String::new();
    let chars: Vec<char> = value.chars().collect();
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] == '&' && index + 1 < chars.len() {
            let marker = chars[index + 1].to_ascii_uppercase();
            if matches!(marker, 'L' | 'C' | 'R') {
                set_section(current_section, &buffer, left, center, right);
                buffer.clear();
                current_section = marker;
                index += 2;
                continue;
            }
        }
        buffer.push(chars[index]);
        index += 1;
    }

    set_section(current_section, &buffer, left, center, right);
}

fn set_section(
    section: char,
    value: &str,
    left: &mut Option<String>,
    center: &mut Option<String>,
    right: &mut Option<String>,
) {
    let normalized = if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    };
    match section {
        'L' => *left = normalized,
        'R' => *right = normalized,
        _ => *center = normalized,
    }
}
