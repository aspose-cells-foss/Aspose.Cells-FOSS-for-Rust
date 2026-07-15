use super::*;

pub(crate) fn workbook_defined_names_xml(
    workbook: &Workbook,
) -> Result<Option<String>, CellsError> {
    let mut entries = String::new();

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
        entries.push_str(&format!(
            r#"<definedName name="{}"{}>{}</definedName>"#,
            xml_escape(&defined_name.name),
            attrs,
            xml_escape(&defined_name.formula)
        ));
    }

    for (sheet_index, worksheet) in workbook.worksheets().iter().enumerate() {
        let print_area =
            normalize_print_area_list(worksheet.page_setup.get_print_area(), worksheet.name())?;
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
            worksheet.page_setup.model.print_area = Some(normalize_loaded_print_area(text)?);
        } else {
            parse_loaded_print_titles(text, &mut worksheet.page_setup)?;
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
    for defined_name in doc.descendants().filter(|n| n.has_tag_name("definedName")) {
        let Some(name) = defined_name.attribute("name") else {
            continue;
        };
        if DefinedNameUtility::is_reserved_name(name) {
            continue;
        }

        let formula = defined_name.text().unwrap_or_default().trim();
        if formula.is_empty() {
            continue;
        }

        let local_sheet_index = defined_name
            .attribute("localSheetId")
            .and_then(|value| value.parse::<usize>().ok());
        workbook.ensure_valid_defined_name_scope(local_sheet_index)?;

        let normalized_name = DefinedNameUtility::normalize_name(name)?;
        workbook.ensure_unique_defined_name(None, &normalized_name, local_sheet_index)?;

        workbook.defined_names.push(DefinedNameData {
            name: normalized_name,
            formula: DefinedNameUtility::normalize_formula(formula)?,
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

    Ok(())
}

pub(crate) fn sheet_properties_xml(
    page_setup: &PageSetup,
    tab_color: Option<ColorValue>,
) -> Option<String> {
    if page_setup.get_fit_to_pages_wide().is_none()
        && page_setup.get_fit_to_pages_tall().is_none()
        && tab_color.is_none()
    {
        return None;
    }

    let mut xml = String::from("<sheetPr>");
    if let Some(color) = tab_color {
        xml.push_str(&format!(
            r#"<tabColor rgb="{:02X}{:02X}{:02X}{:02X}"/>"#,
            color.a, color.r, color.g, color.b
        ));
    }
    if page_setup.get_fit_to_pages_wide().is_some() || page_setup.get_fit_to_pages_tall().is_some()
    {
        xml.push_str(r#"<pageSetUpPr fitToPage="1"/>"#);
    }
    xml.push_str("</sheetPr>");
    Some(xml)
}

pub(crate) fn print_options_xml(page_setup: &PageSetup) -> Option<String> {
    if !page_setup.get_print_gridlines()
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
        xml.push_str(r#" gridLines="1" gridLinesSet="1""#);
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
    if margins == &PageMarginsModel::default() {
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
        && page_setup.model.scale.is_none()
        && page_setup.model.fit_to_width.is_none()
        && page_setup.model.fit_to_height.is_none()
        && page_setup.model.printer_settings_relationship_id.is_none()
    {
        return None;
    }

    let mut xml = String::from("<pageSetup");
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
        xml.push_str(&format!(
            r#" firstPageNumber="{value}" useFirstPageNumber="1""#
        ));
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
    if !has_header && !has_footer {
        return None;
    }

    let mut xml = String::from("<headerFooter>");
    if has_header {
        xml.push_str("<oddHeader>");
        xml.push_str(&xml_escape(&compose_header_footer_text(
            header_footer.left_header.as_deref(),
            header_footer.center_header.as_deref(),
            header_footer.right_header.as_deref(),
        )));
        xml.push_str("</oddHeader>");
    }
    if has_footer {
        xml.push_str("<oddFooter>");
        xml.push_str(&xml_escape(&compose_header_footer_text(
            header_footer.left_footer.as_deref(),
            header_footer.center_footer.as_deref(),
            header_footer.right_footer.as_deref(),
        )));
        xml.push_str("</oddFooter>");
    }
    xml.push_str("</headerFooter>");
    Some(xml)
}

pub(crate) fn row_breaks_xml(page_setup: &PageSetup) -> Option<String> {
    breaks_xml(
        "rowBreaks",
        &page_setup.model.horizontal_page_breaks,
        16_383,
    )
}

pub(crate) fn column_breaks_xml(page_setup: &PageSetup) -> Option<String> {
    breaks_xml(
        "colBreaks",
        &page_setup.model.vertical_page_breaks,
        1_048_575,
    )
}

fn breaks_xml(element_name: &str, values: &[i32], max_index: i32) -> Option<String> {
    let ordered = PageSetup::get_ordered_breaks(values);
    if ordered.is_empty() {
        return None;
    }

    let mut xml = format!(
        r#"<{element_name} count="{0}" manualBreakCount="{0}">"#,
        ordered.len()
    );
    for value in ordered {
        xml.push_str(&format!(r#"<brk id="{value}" max="{max_index}" man="1"/>"#));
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
            &normalize_area_reference(&remove_worksheet_qualifier(&segment)?)?,
        ));
    }
    Ok(segments.join(","))
}

fn normalize_loaded_print_area(value: &str) -> Result<String, CellsError> {
    let mut segments = Vec::new();
    for segment in split_reference_list(value) {
        segments.push(normalize_area_reference(&remove_worksheet_qualifier(
            &segment,
        )?)?);
    }
    Ok(segments.join(","))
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
    if let Some(node) = doc.descendants().find(|n| n.has_tag_name("pageMargins")) {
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

    if let Some(node) = doc.descendants().find(|n| n.has_tag_name("pageSetup")) {
        worksheet.page_setup.model.paper_size = node
            .attribute("paperSize")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0);
        worksheet.page_setup.model.first_page_number = node
            .attribute("firstPageNumber")
            .and_then(|v| v.parse::<i32>().ok());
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

    if let Some(node) = doc.descendants().find(|n| n.has_tag_name("printOptions")) {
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

    if let Some(node) = doc.descendants().find(|n| n.has_tag_name("headerFooter")) {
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

    worksheet.page_setup.model.horizontal_page_breaks.clear();
    if let Some(node) = doc.descendants().find(|n| n.has_tag_name("rowBreaks")) {
        for brk in node.children().filter(|n| n.has_tag_name("brk")) {
            if let Some(value) = brk.attribute("id").and_then(|v| v.parse::<i32>().ok()) {
                if !worksheet
                    .page_setup
                    .model
                    .horizontal_page_breaks
                    .contains(&value)
                {
                    worksheet
                        .page_setup
                        .model
                        .horizontal_page_breaks
                        .push(value);
                }
            }
        }
    }

    worksheet.page_setup.model.vertical_page_breaks.clear();
    if let Some(node) = doc.descendants().find(|n| n.has_tag_name("colBreaks")) {
        for brk in node.children().filter(|n| n.has_tag_name("brk")) {
            if let Some(value) = brk.attribute("id").and_then(|v| v.parse::<i32>().ok()) {
                if !worksheet
                    .page_setup
                    .model
                    .vertical_page_breaks
                    .contains(&value)
                {
                    worksheet.page_setup.model.vertical_page_breaks.push(value);
                }
            }
        }
    }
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
