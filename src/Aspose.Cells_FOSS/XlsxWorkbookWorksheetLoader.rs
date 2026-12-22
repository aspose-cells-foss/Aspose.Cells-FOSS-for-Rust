use super::*;

fn parse_merged_ranges(doc: &roxmltree::Document<'_>) -> Result<Vec<CellRange>, CellsError> {
    use std::collections::{BTreeMap, BTreeSet};

    let mut ranges = Vec::new();
    for reference in doc
        .descendants()
        .filter(|n| n.has_tag_name("mergeCell"))
        .filter_map(|n| n.attribute("ref"))
    {
        let range = if reference.contains(':') {
            parse_a1_range(reference)?
        } else {
            // Some exporters use a single A1 address for a one-cell merge.
            let start = parse_cell_ref_a1(reference)?;
            CellRange { start, end: start }
        };
        ranges.push(range);
    }

    // Check overlaps in row order without changing the serialized order.
    // Active column intervals are disjoint, so only the last interval starting
    // at or before the candidate's right edge can overlap it.
    let mut sorted: Vec<_> = ranges.iter().collect();
    sorted.sort_unstable_by_key(|range| range.start.row);
    let mut columns = BTreeMap::new();
    let mut endings = BTreeSet::new();
    for range in sorted {
        while let Some(&(row, col)) = endings.first() {
            if row >= range.start.row {
                break;
            }
            endings.pop_first();
            columns.remove(&col);
        }
        if columns
            .range(..=range.end.column)
            .next_back()
            .is_some_and(|(_, &end)| end >= range.start.column)
        {
            return Err(CellsError::OverlappingMergedRange);
        }
        columns.insert(range.start.column, range.end.column);
        endings.insert((range.end.row, range.start.column));
    }
    Ok(ranges)
}

fn parse_xlsx_date(raw: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    // Only explicit date cells may use the compact ISO form. Ordinary
    // eight-digit numbers and text must retain their original types.
    let value = raw.trim();
    if value.len() == 8 && value.bytes().all(|ch| ch.is_ascii_digit()) {
        let date = chrono::NaiveDate::parse_from_str(value, "%Y%m%d").ok()?;
        return Some(date.and_hms_opt(0, 0, 0)?.and_utc());
    }
    cell::parse_converted_datetime(value)
}

fn load_row_properties(
    ws: &mut Worksheet,
    row_node: roxmltree::Node<'_, '_>,
    row_index: u32,
    style_infos: &[ParsedStyleInfo],
) {
    let mut layout = String::new();
    for name in ["thickTop", "thickBot", "outlineLevel", "collapsed"] {
        if let Some(value) = row_node.attribute(name) {
            layout.push_str(&format!(r#" {name}="{}""#, xml_escape(value)));
        }
    }
    if let Some(value) = row_node.attribute((worksheet::ROW_DESCENT_NS, "dyDescent")) {
        layout.push_str(&format!(r#" x14ac:dyDescent="{}""#, xml_escape(value)));
    }
    // Explicit empty rows can define the bounds of Excel's UsedRange.
    // Keep the row itself without copying a stale spans cache.
    if !layout.is_empty() || !row_node.children().any(|n| n.has_tag_name("c")) {
        ws.row_layout_attributes.insert(row_index, layout);
    }
    if let Some(index) = row_node
        .attribute("s")
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|index| style_infos.get(*index).is_some())
    {
        ws.original_row_styles.insert(
            row_index,
            (
                index,
                parse_bool_attr(row_node.attribute("customFormat"), false),
            ),
        );
    }
    let height = row_node.attribute("ht").and_then(|v| v.parse::<f64>().ok());
    // Excel can cache ht for an automatic row or mark a row as
    // customHeight while using the sheet's default height.
    let custom = parse_bool_attr(row_node.attribute("customHeight"), false);
    if custom != height.is_some() {
        ws.custom_height_overrides.insert(row_index, custom);
    }
    let hidden = row_node
        .attribute("hidden")
        .map(|v| matches!(v, "1" | "true" | "TRUE"))
        .unwrap_or(false);
    if height.is_some() || hidden {
        ws.row_properties
            .insert(row_index, RowProperties { height, hidden });
    }
}

pub(crate) fn load_worksheet_xml(
    name: &str,
    xml: &str,
    shared_strings: &[(String, Option<String>)],
    style_infos: &[ParsedStyleInfo],
    differential_styles: &[CellStyle],
    date_system: DateSystem,
    strict: bool,
) -> Result<Worksheet, CellsError> {
    let doc = roxmltree::Document::parse(xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let mut ws = Worksheet::new_named(name, Rc::new(RefCell::new(CellStyle::default())));

    if let Some(format) = doc
        .root_element()
        .children()
        .find(|node| node.has_tag_name("sheetFormatPr"))
    {
        // Preserve defaults and extension attributes with their namespace bindings;
        // the containing worksheet is regenerated when saving.
        let mut fragment = String::from("<sheetFormatPr");
        for namespace in format.namespaces() {
            if let Some(prefix) = namespace.name() {
                fragment.push_str(&format!(
                    r#" xmlns:{prefix}="{}""#,
                    xml_escape(namespace.uri())
                ));
            }
        }
        for attribute in format.attributes() {
            fragment.push(' ');
            if let Some(prefix) = attribute
                .namespace()
                .and_then(|namespace| format.lookup_prefix(namespace))
            {
                fragment.push_str(prefix);
                fragment.push(':');
            }
            fragment.push_str(attribute.name());
            fragment.push_str(&format!(r#"="{}""#, xml_escape(attribute.value())));
        }
        fragment.push_str("/>");
        ws.raw_sheet_format_xml = Some(fragment);
    }

    if let Some(sheet_pr) = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("sheetPr"))
    {
        for name in [
            "codeName",
            "enableFormatConditionsCalculation",
            "filterMode",
            "transitionEntry",
            "transitionEvaluation",
        ] {
            if let Some(value) = sheet_pr.attribute(name) {
                ws.sheet_property_attributes
                    .push_str(&format!(r#" {name}="{}""#, xml_escape(value)));
            }
        }
        if let Some(outline) = sheet_pr.children().find(|n| n.has_tag_name("outlinePr")) {
            let mut xml = String::from("<outlinePr");
            for name in [
                "applyStyles",
                "summaryBelow",
                "summaryRight",
                "showOutlineSymbols",
            ] {
                if let Some(value) = outline.attribute(name) {
                    xml.push_str(&format!(r#" {name}="{}""#, xml_escape(value)));
                }
            }
            xml.push_str("/>");
            ws.original_outline_properties_xml = Some(xml);
        }
        if let Some(tab_color) = sheet_pr.children().find(|n| n.has_tag_name("tabColor")) {
            ws.tab_color = tab_color.attribute("rgb").and_then(parse_argb_color);
            // Theme/indexed colors and tint must survive without being flattened to RGB.
            let mut xml = String::from("<tabColor");
            for name in ["auto", "indexed", "rgb", "theme", "tint"] {
                if let Some(value) = tab_color.attribute(name) {
                    xml.push_str(&format!(r#" {name}="{}""#, xml_escape(value)));
                }
            }
            xml.push_str("/>");
            ws.original_tab_color_xml = Some(xml);
        }
    }

    let mut views = doc
        .root_element()
        .children()
        .filter(|node| node.has_tag_name("sheetViews"))
        .flat_map(|node| node.children())
        .filter(|node| node.has_tag_name("sheetView"));
    let sheet_view = views.next();
    if let Some(sheet_view) = sheet_view {
        ws.original_sheet_view_present = true;
        ws.workbook_view_id = sheet_view
            .attribute("workbookViewId")
            .and_then(|id| id.parse().ok())
            .unwrap_or(0);
        for view in views {
            ws.additional_sheet_views_xml.push_str(
                &xlsx_workbook_serializer::namespaced_xml_fragment(xml, view)?,
            );
        }
        for name in [
            "topLeftCell",
            "tabSelected",
            "showOutlineSymbols",
            "zoomScaleNormal",
            "zoomScaleSheetLayoutView",
            "zoomScalePageLayoutView",
            "showFormulas",
            "defaultGridColor",
            "colorId",
            "windowProtection",
            "showWhiteSpace",
            "showRuler",
        ] {
            if let Some(value) = sheet_view.attribute(name) {
                ws.sheet_view_position_attributes
                    .push_str(&format!(r#" {name}="{}""#, xml_escape(value)));
            }
        }
        for selection in sheet_view
            .children()
            .filter(|node| node.has_tag_name("selection"))
        {
            ws.sheet_view_selections_xml.push_str("<selection");
            for name in ["pane", "activeCell", "activeCellId", "sqref"] {
                if let Some(value) = selection.attribute(name) {
                    ws.sheet_view_selections_xml
                        .push_str(&format!(r#" {name}="{}""#, xml_escape(value)));
                }
            }
            ws.sheet_view_selections_xml.push_str("/>");
        }
        for pivot in sheet_view
            .children()
            .filter(|n| n.has_tag_name("pivotSelection"))
        {
            ws.sheet_view_selections_xml.push_str(
                &xlsx_workbook_serializer::namespaced_xml_fragment(xml, pivot)?,
            );
        }
        ws.sheet_view_mode = sheet_view
            .attribute("view")
            .filter(|mode| matches!(*mode, "normal" | "pageBreakPreview" | "pageLayout"))
            .map(str::to_string);
        ws.show_grid_lines = parse_bool_attr(sheet_view.attribute("showGridLines"), true);
        ws.show_row_column_headers =
            parse_bool_attr(sheet_view.attribute("showRowColHeaders"), true);
        ws.show_zeros = parse_bool_attr(sheet_view.attribute("showZeros"), true);
        ws.right_to_left = parse_bool_attr(sheet_view.attribute("rightToLeft"), false);
        ws.zoom_scale = sheet_view
            .attribute("zoomScale")
            .and_then(|v| v.parse::<i32>().ok())
            .filter(|v| (10..=400).contains(v))
            .unwrap_or(100);
    }

    if let Some(pane_node) =
        sheet_view.and_then(|view| view.children().find(|n| n.has_tag_name("pane")))
    {
        // The scroll origin is independent of the frozen row/column counts.
        // Retain the imported pane until the caller changes the freeze settings.
        let mut pane_xml = String::from("<pane");
        for name in ["xSplit", "ySplit", "topLeftCell", "activePane", "state"] {
            if let Some(value) = pane_node.attribute(name) {
                pane_xml.push_str(&format!(r#" {name}="{}""#, xml_escape(value)));
            }
        }
        pane_xml.push_str("/>");
        ws.original_pane_xml = Some(pane_xml);
        let x_split = pane_node
            .attribute("xSplit")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        let y_split = pane_node
            .attribute("ySplit")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        if x_split > 0 || y_split > 0 {
            ws.freeze_pane = Some(FreezePane {
                row_split: y_split,
                column_split: x_split,
            });
        }
    }

    if let Some(protection_node) = doc
        .descendants()
        .find(|n| n.has_tag_name("sheetProtection"))
    {
        let protection = WorksheetProtection {
            sheet: parse_bool_attr(protection_node.attribute("sheet"), true),
            objects: parse_bool_attr(protection_node.attribute("objects"), false),
            scenarios: parse_bool_attr(protection_node.attribute("scenarios"), false),
            format_cells: parse_bool_attr(protection_node.attribute("formatCells"), false),
            format_columns: parse_bool_attr(protection_node.attribute("formatColumns"), false),
            format_rows: parse_bool_attr(protection_node.attribute("formatRows"), false),
            insert_columns: parse_bool_attr(protection_node.attribute("insertColumns"), false),
            insert_rows: parse_bool_attr(protection_node.attribute("insertRows"), false),
            insert_hyperlinks: parse_bool_attr(
                protection_node.attribute("insertHyperlinks"),
                false,
            ),
            delete_columns: parse_bool_attr(protection_node.attribute("deleteColumns"), false),
            delete_rows: parse_bool_attr(protection_node.attribute("deleteRows"), false),
            select_locked_cells: parse_bool_attr(
                protection_node.attribute("selectLockedCells"),
                false,
            ),
            sort: parse_bool_attr(protection_node.attribute("sort"), false),
            auto_filter: parse_bool_attr(protection_node.attribute("autoFilter"), false),
            pivot_tables: parse_bool_attr(protection_node.attribute("pivotTables"), false),
            select_unlocked_cells: parse_bool_attr(
                protection_node.attribute("selectUnlockedCells"),
                false,
            ),
        };
        ws.protection = Some(protection);
        // Preserve password hashes and explicit false flags that the public
        // boolean model cannot distinguish from absent attributes.
        ws.original_sheet_protection = Some((
            protection,
            xlsx_workbook_serializer::namespaced_xml_fragment(xml, protection_node)?,
        ));
    }

    apply_page_setup_from_xml(&mut ws, &doc);
    apply_auto_filter_from_xml(&mut ws, &doc)?;
    // A worksheet sort is independent of any sort nested inside autoFilter.
    for node in doc.root_element().children().filter(|n| n.is_element()) {
        let target = match node.tag_name().name() {
            "sortState" => &mut ws.sheet_sort_state_xml,
            "sheetCalcPr" => &mut ws.sheet_calc_properties_xml,
            "protectedRanges" => &mut ws.protected_ranges_xml,
            "scenarios" => &mut ws.scenarios_xml,
            "phoneticPr" => &mut ws.phonetic_properties_xml,
            "cellWatches" => &mut ws.cell_watches_xml,
            "ignoredErrors" => &mut ws.ignored_errors_xml,
            "webPublishItems" => &mut ws.web_publish_items_xml,
            _ => continue,
        };
        *target = Some(xlsx_workbook_serializer::namespaced_xml_fragment(
            xml, node,
        )?);
    }
    apply_sparklines_from_xml(&mut ws, &doc)?;
    apply_conditional_formattings_from_xml(&mut ws, &doc, differential_styles)?;
    apply_validations_from_xml(&mut ws, &doc)?;

    // Build the shared-formula master table: si -> (formula text, anchor row, anchor col).
    // A shared-formula dependent cell serializes as an empty `<f t="shared" si="N"/>`;
    // its formula must be derived by translating the master's relative references.
    // Resolving this at load time is required, otherwise dependents round-trip as an
    // empty `<f></f>`, which Excel treats as unreadable content and offers to repair.
    let mut shared_formulas: HashMap<u32, (String, u32, u32)> = HashMap::new();
    for f in doc.descendants().filter(|n| n.has_tag_name("f")) {
        if f.attribute("t") != Some("shared") {
            continue;
        }
        let Some(si) = f.attribute("si").and_then(|v| v.parse::<u32>().ok()) else {
            continue;
        };
        let text = f.text().unwrap_or_default();
        if text.is_empty() {
            continue; // dependent cell, not a master
        }
        let anchor = f
            .attribute("ref")
            .map(|r| r.split(':').next().unwrap_or(r))
            .or_else(|| f.parent().and_then(|c| c.attribute("r")))
            .and_then(|addr| parse_a1_address(addr).ok());
        if let Some((anchor_row, anchor_col)) = anchor {
            shared_formulas
                .entry(si)
                .or_insert_with(|| (text.to_string(), anchor_row, anchor_col));
        }
    }

    // Row and cell references are optional. Explicit addresses reset the cursor
    // so gaps before a run of unnumbered cells are preserved.
    let mut row_number = 0u32;
    let mut next_col = 0;
    // Drawing anchors can also contain <xdr:row>. They are not worksheet rows.
    let sheet_data = doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("sheetData"));
    for c in sheet_data
        .flat_map(|data| data.descendants())
        .filter(|n| n.has_tag_name("row") || n.has_tag_name("c"))
    {
        if c.has_tag_name("row") {
            row_number = match c.attribute("r") {
                Some(r) => r
                    .parse()
                    .map_err(|_| CellsError::InvalidCellReference(r.to_string()))?,
                None => row_number
                    .checked_add(1)
                    .ok_or(CellsError::Unsupported("xlsx load"))?,
            };
            if let Some(index) = row_number.checked_sub(1) {
                load_row_properties(&mut ws, c, index, style_infos);
            }
            next_col = 0;
            continue;
        }
        let (row, col) = match c.attribute("r") {
            // Some writers concatenate the zero-based column number and row
            // (01, 11, 21). Recover only when both match the row's cursor.
            Some(addr)
                if row_number != 0
                    && addr.as_bytes().first().is_some_and(u8::is_ascii_digit)
                    && addr == format!("{next_col}{row_number}") =>
            {
                (row_number - 1, next_col)
            }
            Some(addr) if !addr.is_empty() && addr.bytes().all(|b| b.is_ascii_alphabetic()) => {
                parse_a1_address(&format!("{addr}{row_number}"))?
            }
            Some(addr) => parse_a1_address(addr)?,
            None => (
                row_number
                    .checked_sub(1)
                    .ok_or(CellsError::Unsupported("xlsx load"))?,
                next_col,
            ),
        };
        row_number = row + 1;
        next_col = col
            .checked_add(1)
            .ok_or(CellsError::Unsupported("xlsx load"))?;
        let t = c.attribute("t").unwrap_or_default();
        let style_index = c.attribute("s").and_then(|s| s.parse::<usize>().ok());
        let value_node = c.children().find(|n| n.has_tag_name("v"));

        let formula_node = c.children().find(|n| n.has_tag_name("f"));
        let formula_text = formula_node.map(|node| {
            let text = node.text().unwrap_or_default();
            if !text.is_empty() {
                return normalize_formula(text.to_string());
            }
            // Empty formula text means a shared-formula dependent: translate the master.
            if node.attribute("t") == Some("shared") {
                if let Some(si) = node.attribute("si").and_then(|v| v.parse::<u32>().ok()) {
                    if let Some((master, anchor_row, anchor_col)) = shared_formulas.get(&si) {
                        return translate_shared_formula(
                            master,
                            row as i64 - *anchor_row as i64,
                            col as i64 - *anchor_col as i64,
                        );
                    }
                }
            }
            String::new()
        });

        let mut original_serial = None;
        let value = if let Some(vnode) = value_node {
            let raw = vnode.text().unwrap_or_default();
            match t {
                "str" => CellValue::String(raw.to_string()),
                "d" => match parse_xlsx_date(raw) {
                    Some(date) => {
                        if strict {
                            // Excel reads Strict ISO dates from 1899-12-30 without
                            // the fictitious leap day, and clamps pre-epoch dates.
                            let serial = excel_serial_from_datetime(date, date_system);
                            if date_system == DateSystem::Windows1900 && serial < 60.0 {
                                original_serial = Some((serial + 1.0).max(0.0));
                            } else if serial < 0.0 {
                                original_serial = Some(0.0);
                            }
                        }
                        CellValue::DateTime(date)
                    }
                    None => CellValue::String(raw.to_string()),
                },
                // Blank numeric and shared-string values can still carry styles.
                "" | "n" | "s" if raw.trim().is_empty() => CellValue::Empty,
                "s" => {
                    let idx = raw
                        .trim()
                        .parse::<usize>()
                        .map_err(|_| CellsError::Unsupported("xlsx load"))?;
                    let (val, rich_xml) = shared_strings
                        .get(idx)
                        .ok_or(CellsError::Unsupported("xlsx load"))?;
                    if let Some(rich_xml) = rich_xml {
                        ws.rich_text_cells
                            .insert((row, col), (val.clone(), rich_xml.clone()));
                    }
                    CellValue::String(val.clone())
                }
                "b" => CellValue::Bool(raw == "1" || raw.eq_ignore_ascii_case("true")),
                "e" => CellValue::Error(raw.to_string()),
                _ => {
                    if let Ok(n) = raw.parse::<f64>() {
                        if style_index
                            .and_then(|idx| style_infos.get(idx))
                            .is_some_and(|info| info.is_date)
                        {
                            datetime_from_excel_serial(n, date_system).map_or(
                                CellValue::Number(n),
                                |date| {
                                    // Retain only serials that lose precision in the date model.
                                    if excel_serial_from_datetime(date, date_system) != n {
                                        original_serial = Some(n);
                                    }
                                    CellValue::DateTime(date)
                                },
                            )
                        } else {
                            CellValue::Number(n)
                        }
                    } else {
                        CellValue::String(raw.to_string())
                    }
                }
            }
        } else if let Some(ref formula) = formula_text {
            CellValue::Formula(formula.clone())
        } else if t == "inlineStr" {
            let text = extract_inline_string(c);
            if let Some(rich_xml) = c
                .children()
                .find(|node| node.has_tag_name("is"))
                .and_then(rich_inline_string_xml)
            {
                ws.rich_text_cells
                    .insert((row, col), (text.clone(), rich_xml));
            }
            CellValue::String(text)
        } else {
            CellValue::Empty
        };

        if let Some(formula) = formula_text {
            ws.set_cell_value(row, col, CellValue::Formula(formula));
            if !matches!(value, CellValue::Empty | CellValue::Formula(_)) {
                ws.formula_cached_values.insert((row, col), value);
            } else if value_node.is_none() {
                if let Some(kind) = ["str", "b", "e"].into_iter().find(|kind| *kind == t) {
                    ws.uncached_formula_types.insert((row, col), kind);
                }
            }
        } else {
            ws.set_cell_value(row, col, value);
        }
        if let Some(serial) = original_serial {
            ws.original_date_serials
                .insert((row, col), (date_system, serial));
        }
        // A rich value may have only a #VALUE! fallback in the worksheet.
        if let Some(index) = c.attribute("vm").and_then(|v| v.parse().ok()) {
            ws.value_metadata_indices.insert((row, col), index);
        }
        if let Some(node) = formula_node.filter(|node| node.attribute("t") == Some("dataTable")) {
            let mut attributes = String::from(r#" t="dataTable""#);
            for name in ["ref", "dt2D", "dtr", "r1", "r2", "del1", "del2", "ca"] {
                if let Some(value) = node.attribute(name) {
                    attributes.push_str(&format!(r#" {name}="{}""#, xml_escape(value)));
                }
            }
            ws.imported_formulas.insert(
                (row, col),
                worksheet::ImportedFormula::DataTable(attributes),
            );
        } else if let Some(node) = formula_node.filter(|node| node.attribute("t") == Some("array"))
        {
            let mut attributes = String::from(r#" t="array""#);
            for name in ["ref", "aca", "ca", "bx"] {
                if let Some(value) = node.attribute(name) {
                    attributes.push_str(&format!(r#" {name}="{}""#, xml_escape(value)));
                }
            }
            ws.imported_formulas.insert(
                (row, col),
                worksheet::ImportedFormula::Array {
                    attributes,
                    metadata_index: c.attribute("cm").and_then(|v| v.parse().ok()),
                },
            );
        } else if formula_node.is_some_and(|node| parse_bool_attr(node.attribute("ca"), false)) {
            // Expanded shared formulas still carry their own calculation flag.
            ws.imported_formulas
                .insert((row, col), worksheet::ImportedFormula::CalculateCell);
        }
        if let Some(index) = style_index.filter(|index| style_infos.get(*index).is_some()) {
            // An explicit default-looking style still overrides row/column
            // fonts and borders, which Excel uses when computing automatic heights.
            ws.cell_styles
                .insert((row, col), style_from_parsed_info(&style_infos[index]));
            ws.original_cell_style_indices.insert((row, col), index);
        }
    }

    ws.merged_ranges = parse_merged_ranges(&doc)?;

    for col in doc.descendants().filter(|n| n.has_tag_name("col")) {
        let mut outline = String::new();
        for name in ["outlineLevel", "collapsed"] {
            if let Some(value) = col.attribute(name) {
                outline.push_str(&format!(r#" {name}="{}""#, xml_escape(value)));
            }
        }
        let style_index = col
            .attribute("style")
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|index| style_infos.get(*index).is_some());
        let min = col.attribute("min").and_then(|v| v.parse::<u32>().ok());
        let max = col.attribute("max").and_then(|v| v.parse::<u32>().ok());
        let width = col.attribute("width").and_then(|v| v.parse::<f64>().ok());
        let hidden = col
            .attribute("hidden")
            .map(|v| matches!(v, "1" | "true" | "TRUE"))
            .unwrap_or(false);
        let layout = worksheet::ColumnLayout {
            width,
            hidden,
            custom_width: parse_bool_attr(col.attribute("customWidth"), false),
            best_fit: parse_bool_attr(col.attribute("bestFit"), false),
        };
        if let (Some(min), Some(max)) = (min, max) {
            for one_based_column in min..=max {
                let zero_based = one_based_column.saturating_sub(1);
                ws.column_properties.insert(zero_based, layout);
                if !outline.is_empty() {
                    ws.column_outline_attributes
                        .insert(zero_based, outline.clone());
                }
                if let Some(index) = style_index {
                    ws.original_column_styles.insert(zero_based, index);
                }
            }
        }
    }

    Ok(ws)
}

fn parse_bool_attr(value: Option<&str>, default: bool) -> bool {
    match value {
        Some("0") => false,
        Some("1") => true,
        Some(v) if v.eq_ignore_ascii_case("false") => false,
        Some(v) if v.eq_ignore_ascii_case("true") => true,
        _ => default,
    }
}

fn parse_argb_color(rgb: &str) -> Option<ColorValue> {
    let rgb = rgb.trim();
    if rgb.len() != 8 {
        return None;
    }
    let a = u8::from_str_radix(&rgb[0..2], 16).ok()?;
    let r = u8::from_str_radix(&rgb[2..4], 16).ok()?;
    let g = u8::from_str_radix(&rgb[4..6], 16).ok()?;
    let b = u8::from_str_radix(&rgb[6..8], 16).ok()?;
    Some(ColorValue { a, r, g, b })
}

/// Derive a shared-formula dependent's formula from its master by shifting every
/// relative (non-`$`) A1 reference by the given row/column offset. Absolute parts,
/// string literals, and quoted sheet names are left untouched.
fn translate_shared_formula(master: &str, row_delta: i64, col_delta: i64) -> String {
    if row_delta == 0 && col_delta == 0 {
        return master.to_string();
    }

    let chars: Vec<char> = master.chars().collect();
    let mut out = String::with_capacity(master.len());
    let mut i = 0usize;

    while i < chars.len() {
        let c = chars[i];

        // Copy string literals verbatim, honoring the "" escape for embedded quotes.
        if c == '"' {
            out.push(c);
            i += 1;
            while i < chars.len() {
                let ch = chars[i];
                out.push(ch);
                i += 1;
                if ch == '"' {
                    if chars.get(i) == Some(&'"') {
                        out.push('"');
                        i += 1;
                        continue;
                    }
                    break;
                }
            }
            continue;
        }

        // Copy quoted sheet names verbatim.
        if c == '\'' {
            out.push(c);
            i += 1;
            while i < chars.len() {
                let ch = chars[i];
                out.push(ch);
                i += 1;
                if ch == '\'' {
                    break;
                }
            }
            continue;
        }

        // A reference can only start here if the previous emitted character is not
        // part of an identifier, so we never split function or defined names.
        let prev_is_ident = out
            .chars()
            .last()
            .is_some_and(|p| p.is_ascii_alphanumeric() || p == '_' || p == '.');
        if !prev_is_ident && (c == '$' || c.is_ascii_alphabetic()) {
            if let Some((consumed, token)) = try_parse_reference(&chars[i..]) {
                // A cell reference is never immediately followed by '(' (that would be
                // a function call such as LOG10(...)).
                if chars.get(i + consumed) != Some(&'(') {
                    if let Some(shifted) = shift_reference(&token, row_delta, col_delta) {
                        out.push_str(&shifted);
                        i += consumed;
                        continue;
                    }
                }
            }
        }

        out.push(c);
        i += 1;
    }

    out
}

/// Try to read an A1 reference token (`$?[A-Za-z]{1,3}$?[0-9]+`) from the front of
/// `chars`, returning the number of characters consumed and the token text.
fn try_parse_reference(chars: &[char]) -> Option<(usize, String)> {
    let mut i = 0usize;
    if chars.first() == Some(&'$') {
        i += 1;
    }
    let col_start = i;
    while i < chars.len() && chars[i].is_ascii_alphabetic() {
        i += 1;
    }
    let col_len = i - col_start;
    if col_len == 0 || col_len > 3 {
        return None;
    }
    if chars.get(i) == Some(&'$') {
        i += 1;
    }
    let row_start = i;
    while i < chars.len() && chars[i].is_ascii_digit() {
        i += 1;
    }
    if i == row_start {
        return None;
    }
    // Reject if the token runs straight into another identifier character.
    if chars
        .get(i)
        .is_some_and(|&c| c.is_ascii_alphanumeric() || c == '_')
    {
        return None;
    }
    Some((i, chars[..i].iter().collect()))
}

/// Shift an A1 reference token by the given deltas, leaving `$`-anchored parts fixed.
/// Returns `None` (keeping the original) if the result would fall off the grid.
fn shift_reference(token: &str, row_delta: i64, col_delta: i64) -> Option<String> {
    let chars: Vec<char> = token.chars().collect();
    let mut i = 0usize;
    let col_abs = chars.first() == Some(&'$');
    if col_abs {
        i += 1;
    }
    let col_start = i;
    while i < chars.len() && chars[i].is_ascii_alphabetic() {
        i += 1;
    }
    let col_name: String = chars[col_start..i].iter().collect();
    let row_abs = chars.get(i) == Some(&'$');
    if row_abs {
        i += 1;
    }
    let row_str: String = chars[i..].iter().collect();
    let row_one_based: i64 = row_str.parse().ok()?;

    let mut col_index: i64 = 0;
    for ch in col_name.chars() {
        col_index = col_index * 26 + (ch.to_ascii_uppercase() as i64 - 'A' as i64 + 1);
    }
    col_index -= 1;

    let new_col = if col_abs {
        col_index
    } else {
        col_index + col_delta
    };
    let new_row = if row_abs {
        row_one_based - 1
    } else {
        row_one_based - 1 + row_delta
    };
    if new_col < 0 || new_row < 0 {
        return None;
    }

    let mut result = String::new();
    if col_abs {
        result.push('$');
    }
    result.push_str(&column_index_to_name(new_col as u32));
    if row_abs {
        result.push('$');
    }
    result.push_str(&(new_row + 1).to_string());
    Some(result)
}

fn column_index_to_name(column_index: u32) -> String {
    let mut index = column_index + 1;
    let mut chars = Vec::new();
    while index > 0 {
        index -= 1;
        chars.push((b'A' + (index % 26) as u8) as char);
        index /= 26;
    }
    chars.iter().rev().collect()
}
