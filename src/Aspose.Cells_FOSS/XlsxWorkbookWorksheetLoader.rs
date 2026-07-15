use super::*;

pub(crate) fn load_worksheet_xml(
    name: &str,
    xml: &str,
    shared_strings: &[String],
    style_infos: &[ParsedStyleInfo],
    differential_styles: &[CellStyle],
    date_system: DateSystem,
) -> Result<Worksheet, CellsError> {
    let doc = roxmltree::Document::parse(xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let mut ws = Worksheet::new_named(name, Rc::new(RefCell::new(CellStyle::default())));

    if let Some(sheet_pr) = doc.descendants().find(|n| n.has_tag_name("sheetPr")) {
        if let Some(tab_color) = sheet_pr.children().find(|n| n.has_tag_name("tabColor")) {
            ws.tab_color = tab_color.attribute("rgb").and_then(parse_argb_color);
        }
    }

    if let Some(sheet_view) = doc.descendants().find(|n| n.has_tag_name("sheetView")) {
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

    if let Some(pane_node) = doc.descendants().find(|n| n.has_tag_name("pane")) {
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
        ws.protection = Some(WorksheetProtection {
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
        });
    }

    apply_page_setup_from_xml(&mut ws, &doc);
    apply_auto_filter_from_xml(&mut ws, &doc)?;
    apply_sparklines_from_xml(&mut ws, &doc)?;
    apply_conditional_formattings_from_xml(&mut ws, &doc, differential_styles)?;
    apply_validations_from_xml(&mut ws, &doc)?;

    for row_node in doc.descendants().filter(|n| n.has_tag_name("row")) {
        if let Some(row_index) = row_node
            .attribute("r")
            .and_then(|v| v.parse::<u32>().ok())
            .and_then(|v| v.checked_sub(1))
        {
            let height = row_node.attribute("ht").and_then(|v| v.parse::<f64>().ok());
            let hidden = row_node
                .attribute("hidden")
                .map(|v| matches!(v, "1" | "true" | "TRUE"))
                .unwrap_or(false);
            if height.is_some() || hidden {
                ws.row_properties
                    .insert(row_index, RowProperties { height, hidden });
            }
        }
    }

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

    for c in doc.descendants().filter(|n| n.has_tag_name("c")) {
        let addr = c
            .attribute("r")
            .ok_or(CellsError::Unsupported("xlsx load"))?;
        let (row, col) = parse_a1_address(addr)?;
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

        let value = if let Some(vnode) = value_node {
            let raw = vnode.text().unwrap_or_default();
            match t {
                "str" => CellValue::String(raw.to_string()),
                "s" => {
                    let idx = raw
                        .parse::<usize>()
                        .map_err(|_| CellsError::Unsupported("xlsx load"))?;
                    let val = shared_strings
                        .get(idx)
                        .cloned()
                        .ok_or(CellsError::Unsupported("xlsx load"))?;
                    CellValue::String(val)
                }
                "b" => CellValue::Bool(raw == "1" || raw.eq_ignore_ascii_case("true")),
                "e" => CellValue::Error(raw.to_string()),
                _ => {
                    if let Ok(n) = raw.parse::<f64>() {
                        if style_index
                            .and_then(|idx| style_infos.get(idx))
                            .is_some_and(|info| info.is_date)
                        {
                            CellValue::DateTime(datetime_from_excel_serial(n, date_system)?)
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
            CellValue::String(extract_inline_string(c))
        } else {
            CellValue::Empty
        };

        if let Some(formula) = formula_text {
            ws.set_cell_value(row, col, CellValue::Formula(formula));
            if !matches!(value, CellValue::Empty | CellValue::Formula(_)) {
                ws.formula_cached_values.insert((row, col), value);
            }
        } else {
            ws.set_cell_value(row, col, value);
        }
        if let Some(idx) = style_index.and_then(|idx| style_infos.get(idx)) {
            if idx.number_format.is_some()
                || style_has_custom_font_info(idx)
                || idx.pattern != FillPattern::None
                || idx.fill_color.is_some()
                || idx.background_color.is_some()
                || idx.borders != Borders::default()
                || idx.horizontal_alignment.is_some()
                || idx.vertical_alignment.is_some()
                || idx.wrap_text
                || idx.indent_level > 0
                || idx.text_rotation != 0
                || idx.shrink_to_fit
                || idx.reading_order != 0
                || idx.relative_indent != 0
                || !idx.is_locked
                || idx.is_hidden
                || idx.quote_prefix
            {
                ws.cell_styles
                    .insert((row, col), style_from_parsed_info(idx));
                if let Some(style_index) = style_index {
                    ws.original_cell_style_indices
                        .insert((row, col), style_index);
                }
            }
        }
    }

    for m in doc.descendants().filter(|n| n.has_tag_name("mergeCell")) {
        if let Some(r) = m.attribute("ref") {
            ws.merge_a1(r)?;
        }
    }

    for col in doc.descendants().filter(|n| n.has_tag_name("col")) {
        let min = col.attribute("min").and_then(|v| v.parse::<u32>().ok());
        let max = col.attribute("max").and_then(|v| v.parse::<u32>().ok());
        let width = col.attribute("width").and_then(|v| v.parse::<f64>().ok());
        let hidden = col
            .attribute("hidden")
            .map(|v| matches!(v, "1" | "true" | "TRUE"))
            .unwrap_or(false);
        if let (Some(min), Some(max)) = (min, max) {
            for one_based_column in min..=max {
                let zero_based = one_based_column.saturating_sub(1);
                ws.column_properties
                    .insert(zero_based, ColumnProperties { width, hidden });
            }
        }
    }

    Ok(ws)
}

fn style_has_custom_font_info(style: &ParsedStyleInfo) -> bool {
    style.font_name != "Calibri"
        || style.font_size != FontSize(11.0)
        || style.font_underline != FontUnderlineType::None
        || style.bold
        || style.italic
        || style.strikeout
        || style.font_color.is_some()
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
