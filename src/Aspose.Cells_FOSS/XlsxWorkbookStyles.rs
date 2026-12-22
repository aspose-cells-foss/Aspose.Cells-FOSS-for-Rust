use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParsedStyleInfo {
    pub(crate) number: i32,
    pub(crate) custom: Option<String>,
    pub(crate) number_format: Option<String>,
    pub(crate) horizontal_alignment: Option<HorizontalAlignment>,
    pub(crate) vertical_alignment: Option<VerticalAlignment>,
    pub(crate) wrap_text: bool,
    pub(crate) indent_level: u8,
    pub(crate) text_rotation: u16,
    pub(crate) shrink_to_fit: bool,
    pub(crate) reading_order: u8,
    pub(crate) relative_indent: i32,
    pub(crate) pattern: FillPattern,
    pub(crate) background_color: Option<String>,
    pub(crate) font_name: String,
    pub(crate) font_size: FontSize,
    pub(crate) font_underline: FontUnderlineType,
    pub(crate) bold: bool,
    pub(crate) italic: bool,
    pub(crate) strikeout: bool,
    pub(crate) font_color: Option<String>,
    pub(crate) fill_color: Option<String>,
    pub(crate) borders: Borders,
    pub(crate) is_locked: bool,
    pub(crate) is_hidden: bool,
    pub(crate) quote_prefix: bool,
    pub(crate) is_date: bool,
}

type ParsedFontInfo = (
    String,
    FontSize,
    FontUnderlineType,
    bool,
    bool,
    bool,
    Option<String>,
);

// Style IDs are positional. Use the standard fallback for unsupported extensions
// in place, without counting both Choice and Fallback or skipping a style.
fn style_entries<'a, 'input: 'a>(
    table: roxmltree::Node<'a, 'input>,
    name: &'static str,
) -> impl Iterator<Item = roxmltree::Node<'a, 'input>> {
    const MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";
    table
        .children()
        .flat_map(|node| {
            let fallback = node
                .has_tag_name((MC, "AlternateContent"))
                .then(|| node.children().find(|n| n.has_tag_name((MC, "Fallback"))))
                .flatten();
            std::iter::once(node).chain(fallback.into_iter().flat_map(|n| n.children()))
        })
        .filter(move |n| n.has_tag_name(name))
}

pub(crate) fn parse_differential_style_infos(xml: &str) -> Result<Vec<CellStyle>, CellsError> {
    let doc = roxmltree::Document::parse(xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let mut styles = Vec::new();
    let Some(dxfs) = doc.descendants().find(|n| n.has_tag_name("dxfs")) else {
        return Ok(styles);
    };

    for dxf in style_entries(dxfs, "dxf") {
        let mut style = CellStyle::default();
        if let Some(font) = dxf
            .children()
            .find(|n| n.is_element() && n.has_tag_name("font"))
        {
            style.font.name = font
                .children()
                .find(|n| n.is_element() && n.has_tag_name("name"))
                .and_then(|name| name.attribute("val"))
                .unwrap_or("Calibri")
                .to_string();
            style.font.size = FontSize(
                font.children()
                    .find(|n| n.is_element() && n.has_tag_name("sz"))
                    .and_then(|sz| sz.attribute("val"))
                    .and_then(|value| value.parse::<f64>().ok())
                    .unwrap_or(11.0),
            );
            style.font.underline = font
                .children()
                .find(|n| n.is_element() && n.has_tag_name("u"))
                .map(parse_underline_type)
                .unwrap_or(FontUnderlineType::None);
            style.font.is_bold = font
                .children()
                .any(|n| n.is_element() && n.has_tag_name("b"));
            style.font.is_italic = font
                .children()
                .any(|n| n.is_element() && n.has_tag_name("i"));
            style.font.is_strikeout = font
                .children()
                .any(|n| n.is_element() && n.has_tag_name("strike"));
            style.font.color = font
                .children()
                .find(|n| n.is_element() && n.has_tag_name("color"))
                .and_then(|color| color.attribute("rgb"))
                .map(normalize_fill_color);
        }
        if let Some(fill) = dxf
            .children()
            .find(|n| n.is_element() && n.has_tag_name("fill"))
        {
            if let Some(pattern_fill) = fill
                .children()
                .find(|n| n.is_element() && n.has_tag_name("patternFill"))
            {
                style.pattern = parse_fill_pattern(pattern_fill.attribute("patternType"));
                style.fill_color = pattern_fill
                    .children()
                    .find(|n| n.is_element() && n.has_tag_name("fgColor"))
                    .and_then(|fg| fg.attribute("rgb"))
                    .map(normalize_fill_color);
                style.background_color = pattern_fill
                    .children()
                    .find(|n| n.is_element() && n.has_tag_name("bgColor"))
                    .and_then(|bg| bg.attribute("rgb"))
                    .map(normalize_fill_color);
            }
        }
        if let Some(num_fmt) = dxf
            .children()
            .find(|n| n.is_element() && n.has_tag_name("numFmt"))
        {
            if let Some(format_code) = num_fmt.attribute("formatCode") {
                style.set_number_format(format_code.to_string());
            }
        }
        if let Some(alignment) = dxf
            .children()
            .find(|n| n.is_element() && n.has_tag_name("alignment"))
        {
            style.horizontal_alignment = alignment
                .attribute("horizontal")
                .and_then(parse_horizontal_alignment);
            style.vertical_alignment = alignment
                .attribute("vertical")
                .and_then(parse_vertical_alignment);
            style.wrap_text = alignment
                .attribute("wrapText")
                .map(|v| matches!(v, "1" | "true" | "TRUE"))
                .unwrap_or(false);
            style.indent_level = parse_u8_attribute(alignment.attribute("indent"));
            style.text_rotation = parse_u16_attribute(alignment.attribute("textRotation"));
            style.shrink_to_fit = alignment
                .attribute("shrinkToFit")
                .map(|v| matches!(v, "1" | "true" | "TRUE"))
                .unwrap_or(false);
            style.reading_order = parse_u8_attribute(alignment.attribute("readingOrder"));
            style.relative_indent = parse_i32_attribute(alignment.attribute("relativeIndent"));
        }
        if let Some(border) = dxf
            .children()
            .find(|n| n.is_element() && n.has_tag_name("border"))
        {
            style.borders.left = read_border_side(&border, "left");
            style.borders.right = read_border_side(&border, "right");
            style.borders.top = read_border_side(&border, "top");
            style.borders.bottom = read_border_side(&border, "bottom");
            style.borders.diagonal = read_border_side(&border, "diagonal");
            style.borders.diagonal_up = border
                .attribute("diagonalUp")
                .is_some_and(|value| matches!(value, "1" | "true" | "TRUE"));
            style.borders.diagonal_down = border
                .attribute("diagonalDown")
                .is_some_and(|value| matches!(value, "1" | "true" | "TRUE"));
        }
        styles.push(style);
    }

    Ok(styles)
}

pub(crate) fn parse_style_infos(xml: &str) -> Result<Vec<ParsedStyleInfo>, CellsError> {
    let doc = roxmltree::Document::parse(xml).map_err(|_| CellsError::Unsupported("xlsx load"))?;
    let mut custom_formats = HashMap::new();
    for num_fmt in doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("numFmts"))
        .flat_map(|formats| style_entries(formats, "numFmt"))
    {
        if let (Some(id), Some(code)) = (
            num_fmt.attribute("numFmtId"),
            num_fmt.attribute("formatCode"),
        ) {
            if let Ok(id) = id.parse::<u32>() {
                custom_formats.insert(id, code.to_string());
            }
        }
    }

    let mut styles = Vec::new();
    let Some(cell_xfs) = doc.descendants().find(|n| n.has_tag_name("cellXfs")) else {
        return Ok(styles);
    };
    let fonts: Vec<ParsedFontInfo> = doc
        .descendants()
        .find(|n| n.has_tag_name("fonts"))
        .map(|fonts| {
            style_entries(fonts, "font")
                .map(|font| {
                    (
                        font.children()
                            .find(|n| n.is_element() && n.has_tag_name("name"))
                            .and_then(|name| name.attribute("val"))
                            .unwrap_or("Calibri")
                            .to_string(),
                        FontSize(
                            font.children()
                                .find(|n| n.is_element() && n.has_tag_name("sz"))
                                .and_then(|sz| sz.attribute("val"))
                                .and_then(|value| value.parse::<f64>().ok())
                                .unwrap_or(11.0),
                        ),
                        font.children()
                            .find(|n| n.is_element() && n.has_tag_name("u"))
                            .map(parse_underline_type)
                            .unwrap_or(FontUnderlineType::None),
                        font.children()
                            .any(|n| n.is_element() && n.has_tag_name("b")),
                        font.children()
                            .any(|n| n.is_element() && n.has_tag_name("i")),
                        font.children()
                            .any(|n| n.is_element() && n.has_tag_name("strike")),
                        font.children()
                            .find(|n| n.is_element() && n.has_tag_name("color"))
                            .and_then(|color| color.attribute("rgb"))
                            .map(normalize_fill_color),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let fills: Vec<(FillPattern, Option<String>, Option<String>)> = doc
        .descendants()
        .find(|n| n.has_tag_name("fills"))
        .map(|fills| {
            style_entries(fills, "fill")
                .map(|fill| {
                    let pattern_fill = fill
                        .children()
                        .find(|n| n.is_element() && n.has_tag_name("patternFill"));
                    let pattern = pattern_fill
                        .and_then(|pf| pf.attribute("patternType"))
                        .map(|value| parse_fill_pattern(Some(value)))
                        .unwrap_or(FillPattern::None);
                    let foreground = pattern_fill
                        .and_then(|pf| {
                            pf.children()
                                .find(|n| n.is_element() && n.has_tag_name("fgColor"))
                        })
                        .and_then(|fg| fg.attribute("rgb"))
                        .map(normalize_fill_color);
                    let background = pattern_fill
                        .and_then(|pf| {
                            pf.children()
                                .find(|n| n.is_element() && n.has_tag_name("bgColor"))
                        })
                        .and_then(|bg| bg.attribute("rgb"))
                        .map(normalize_fill_color);
                    (pattern, foreground, background)
                })
                .collect()
        })
        .unwrap_or_default();
    let borders: Vec<Borders> = doc
        .descendants()
        .find(|n| n.has_tag_name("borders"))
        .map(|borders| {
            style_entries(borders, "border")
                .map(|border| Borders {
                    left: read_border_side(&border, "left"),
                    right: read_border_side(&border, "right"),
                    top: read_border_side(&border, "top"),
                    bottom: read_border_side(&border, "bottom"),
                    diagonal: read_border_side(&border, "diagonal"),
                    diagonal_up: border
                        .attribute("diagonalUp")
                        .is_some_and(|value| matches!(value, "1" | "true" | "TRUE")),
                    diagonal_down: border
                        .attribute("diagonalDown")
                        .is_some_and(|value| matches!(value, "1" | "true" | "TRUE")),
                })
                .collect()
        })
        .unwrap_or_default();

    for xf in style_entries(cell_xfs, "xf") {
        let num_fmt_id = xf
            .attribute("numFmtId")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        let font_id = xf
            .attribute("fontId")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        let fill_id = xf
            .attribute("fillId")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        let border_id = xf
            .attribute("borderId")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        let custom = custom_formats.get(&num_fmt_id).cloned();
        let number = if custom.is_some() {
            0
        } else {
            i32::try_from(num_fmt_id).unwrap_or(0)
        };
        let number_format = if let Some(custom) = custom.clone() {
            Some(custom)
        } else if num_fmt_id != 0 {
            Some(NumberFormat::get_built_in_format(number))
        } else {
            None
        };
        let alignment = xf
            .children()
            .find(|n| n.is_element() && n.has_tag_name("alignment"));
        let horizontal_alignment = alignment
            .and_then(|alignment| alignment.attribute("horizontal"))
            .and_then(parse_horizontal_alignment);
        let vertical_alignment = alignment
            .and_then(|alignment| alignment.attribute("vertical"))
            .and_then(parse_vertical_alignment);
        let wrap_text = alignment
            .and_then(|alignment| alignment.attribute("wrapText"))
            .map(|v| matches!(v, "1" | "true" | "TRUE"))
            .unwrap_or(false);
        let indent_level = alignment
            .and_then(|alignment| alignment.attribute("indent"))
            .map(parse_u8_attribute_value)
            .unwrap_or(0);
        let text_rotation = alignment
            .and_then(|alignment| alignment.attribute("textRotation"))
            .map(parse_u16_attribute_value)
            .unwrap_or(0);
        let shrink_to_fit = alignment
            .and_then(|alignment| alignment.attribute("shrinkToFit"))
            .map(|v| matches!(v, "1" | "true" | "TRUE"))
            .unwrap_or(false);
        let reading_order = alignment
            .and_then(|alignment| alignment.attribute("readingOrder"))
            .map(parse_u8_attribute_value)
            .unwrap_or(0);
        let relative_indent = alignment
            .and_then(|alignment| alignment.attribute("relativeIndent"))
            .map(parse_i32_attribute_value)
            .unwrap_or(0);
        let protection = xf
            .children()
            .find(|n| n.is_element() && n.has_tag_name("protection"));
        let is_locked = protection
            .and_then(|protection| protection.attribute("locked"))
            .map(|v| matches!(v, "1" | "true" | "TRUE"))
            .unwrap_or(true);
        let is_hidden = protection
            .and_then(|protection| protection.attribute("hidden"))
            .map(|v| matches!(v, "1" | "true" | "TRUE"))
            .unwrap_or(false);
        let quote_prefix = xf
            .attribute("quotePrefix")
            .map(|v| matches!(v, "1" | "true" | "TRUE"))
            .unwrap_or(false);
        let (font_name, font_size, font_underline, bold, italic, strikeout, font_color) =
            fonts.get(font_id).cloned().unwrap_or((
                "Calibri".to_string(),
                FontSize(11.0),
                FontUnderlineType::None,
                false,
                false,
                false,
                None,
            ));
        let (pattern, fill_color, background_color) =
            fills
                .get(fill_id)
                .cloned()
                .unwrap_or((FillPattern::None, None, None));
        let border = borders.get(border_id).cloned().unwrap_or_default();
        let is_date = is_date_num_fmt_id(num_fmt_id)
            || number_format.as_deref().is_some_and(looks_like_date_format);
        styles.push(ParsedStyleInfo {
            number,
            custom,
            number_format,
            horizontal_alignment,
            vertical_alignment,
            wrap_text,
            indent_level,
            text_rotation,
            shrink_to_fit,
            reading_order,
            relative_indent,
            pattern,
            background_color,
            font_name,
            font_size,
            font_underline,
            bold,
            italic,
            strikeout,
            font_color,
            fill_color,
            borders: border,
            is_locked,
            is_hidden,
            quote_prefix,
            is_date,
        });
    }
    Ok(styles)
}

pub(crate) fn workbook_default_style(workbook: &Workbook) -> CellStyle {
    workbook.default_style.borrow().clone()
}

pub(crate) fn collect_custom_styles(workbook: &Workbook) -> Vec<CellStyle> {
    let default_style = workbook_default_style(workbook);
    let mut styles = Vec::new();
    for worksheet in workbook.worksheets() {
        for style in worksheet.cell_styles.values() {
            if style != &default_style && !styles.contains(style) {
                styles.push(style.clone());
            }
        }
    }
    styles
}

pub(crate) fn style_from_parsed_info(info: &ParsedStyleInfo) -> CellStyle {
    CellStyle {
        number: info.number,
        custom: info.custom.clone(),
        number_format: info.number_format.clone(),
        horizontal_alignment: info.horizontal_alignment,
        vertical_alignment: info.vertical_alignment,
        wrap_text: info.wrap_text,
        indent_level: info.indent_level,
        text_rotation: info.text_rotation,
        shrink_to_fit: info.shrink_to_fit,
        reading_order: info.reading_order,
        relative_indent: info.relative_indent,
        pattern: info.pattern,
        background_color: info.background_color.clone(),
        font: Font {
            name: info.font_name.clone(),
            size: info.font_size,
            underline: info.font_underline,
            is_bold: info.bold,
            is_italic: info.italic,
            is_strikeout: info.strikeout,
            color: info.font_color.clone(),
        },
        fill_color: info.fill_color.clone(),
        borders: info.borders.clone(),
        is_locked: info.is_locked,
        is_hidden: info.is_hidden,
        quote_prefix: info.quote_prefix,
    }
}

pub(crate) fn collect_differential_styles(workbook: &Workbook) -> Vec<CellStyle> {
    // The imported stylesheet is retained, so its existing DXF indices are fixed.
    let mut styles = workbook.original_differential_styles.clone();
    for worksheet in workbook.worksheets() {
        for formatting in &worksheet.conditional_formattings {
            for condition in &formatting.conditions {
                if condition.style != CellStyle::default() && !styles.contains(&condition.style) {
                    styles.push(condition.style.clone());
                }
            }
        }
    }
    styles
}

pub(crate) fn required_differential_style_count_for_auto_filters(workbook: &Workbook) -> usize {
    workbook
        .worksheets()
        .iter()
        .flat_map(|worksheet| {
            worksheet
                .auto_filter
                .filter_columns
                .iter()
                .filter_map(|column| column.color_filter.differential_style_id)
                .chain(
                    worksheet
                        .auto_filter
                        .sort_state
                        .sort_conditions
                        .iter()
                        .filter_map(|condition| condition.differential_style_id),
                )
        })
        .max()
        .map_or(0, |max_id| max_id as usize + 1)
}

pub(crate) fn custom_style_index_map(styles: &[CellStyle]) -> HashMap<CellStyle, usize> {
    let mut map = HashMap::new();
    for (idx, style) in styles.iter().enumerate() {
        map.insert(style.clone(), idx + 2);
    }
    map
}

pub(crate) fn differential_style_index_map(styles: &[CellStyle]) -> HashMap<CellStyle, usize> {
    let mut map = HashMap::new();
    for (idx, style) in styles.iter().enumerate() {
        map.insert(style.clone(), idx);
    }
    map
}

pub(crate) fn styles_xml(
    default_style: &CellStyle,
    styles: &[CellStyle],
    differential_styles: &[CellStyle],
    minimum_differential_style_count: usize,
) -> String {
    let mut next_num_fmt_id = 165_u32;
    let mut number_formats = Vec::<(u32, String)>::new();
    let mut num_fmt_ids = HashMap::<String, u32>::new();
    let default_font = font_dedup_key(&default_style.font);
    let mut fonts = vec![default_font.clone()];
    let mut font_ids = HashMap::<Font, usize>::new();
    font_ids.insert(default_font, 0);
    let mut fills = vec![
        (
            default_style.pattern,
            default_style
                .fill_color
                .as_ref()
                .map(|v| normalize_fill_color(v)),
            default_style
                .background_color
                .as_ref()
                .map(|v| normalize_fill_color(v)),
        ),
        (FillPattern::Gray125, None, None),
    ];
    let mut fill_ids = HashMap::<(FillPattern, Option<String>, Option<String>), usize>::new();
    fill_ids.insert(fills[0].clone(), 0);
    fill_ids.insert((FillPattern::Gray125, None, None), 1);
    let mut borders = vec![default_style.borders.clone()];
    let mut border_ids = HashMap::<Borders, usize>::new();
    border_ids.insert(default_style.borders.clone(), 0);
    if let Some(code) = default_style.get_custom() {
        num_fmt_ids.insert(code.to_string(), next_num_fmt_id);
        number_formats.push((next_num_fmt_id, code.to_string()));
        next_num_fmt_id += 1;
    }
    for style in styles {
        if let Some(code) = style.get_custom() {
            if !num_fmt_ids.contains_key(code) {
                num_fmt_ids.insert(code.to_string(), next_num_fmt_id);
                number_formats.push((next_num_fmt_id, code.to_string()));
                next_num_fmt_id += 1;
            }
        }
        let font_key = font_dedup_key(&style.font);
        font_ids.entry(font_key.clone()).or_insert_with(|| {
            let id = fonts.len();
            fonts.push(font_key.clone());
            id
        });
        let fill_key = (
            style.pattern,
            style.fill_color.as_ref().map(|v| normalize_fill_color(v)),
            style
                .background_color
                .as_ref()
                .map(|v| normalize_fill_color(v)),
        );
        fill_ids.entry(fill_key.clone()).or_insert_with(|| {
            let id = fills.len();
            fills.push(fill_key);
            id
        });
        let border_key = style.borders.clone();
        border_ids.entry(border_key.clone()).or_insert_with(|| {
            let id = borders.len();
            borders.push(border_key);
            id
        });
    }

    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">"#,
    );
    xml.push_str(&format!(
        r#"<numFmts count="{}">"#,
        number_formats.len() + 1
    ));
    xml.push_str(r#"<numFmt numFmtId="164" formatCode="yyyy-mm-dd hh:mm:ss"/>"#);
    for (id, code) in &number_formats {
        xml.push_str(&format!(
            r#"<numFmt numFmtId="{id}" formatCode="{}"/>"#,
            xml_escape(code)
        ));
    }
    xml.push_str("</numFmts>");
    xml.push_str(&format!(r#"<fonts count="{}">"#, fonts.len()));
    for font in &fonts {
        xml.push_str("<font>");
        if font.is_bold {
            xml.push_str("<b/>");
        }
        if font.is_italic {
            xml.push_str("<i/>");
        }
        if font.is_strikeout {
            xml.push_str("<strike/>");
        }
        if font.underline != FontUnderlineType::None {
            xml.push_str(&build_underline_xml(font.underline));
        }
        xml.push_str(&format!(r#"<sz val="{}"/>"#, trim_font_size(font.size.0)));
        if let Some(color) = &font.color {
            xml.push_str(&format!(r#"<color rgb="{color}"/>"#));
        }
        xml.push_str(&format!(
            r#"<name val="{}"/></font>"#,
            xml_escape(&font.name)
        ));
    }
    xml.push_str("</fonts>");
    xml.push_str(&format!(r#"<fills count="{}">"#, fills.len()));
    for (pattern, foreground, background) in &fills {
        xml.push_str(&build_fill_xml(
            *pattern,
            foreground.as_deref(),
            background.as_deref(),
        ));
    }
    xml.push_str("</fills>");
    xml.push_str(&format!(r#"<borders count="{}">"#, borders.len()));
    for border in &borders {
        xml.push_str("<border");
        if border.diagonal_up {
            xml.push_str(r#" diagonalUp="1""#);
        }
        if border.diagonal_down {
            xml.push_str(r#" diagonalDown="1""#);
        }
        xml.push('>');
        xml.push_str(&build_border_side_xml("left", &border.left));
        xml.push_str(&build_border_side_xml("right", &border.right));
        xml.push_str(&build_border_side_xml("top", &border.top));
        xml.push_str(&build_border_side_xml("bottom", &border.bottom));
        xml.push_str(&build_border_side_xml("diagonal", &border.diagonal));
        xml.push_str("</border>");
    }
    xml.push_str("</borders>");
    let default_num_fmt_id = if let Some(custom) = default_style.get_custom() {
        num_fmt_ids.get(custom).copied().unwrap_or(0)
    } else {
        u32::try_from(default_style.get_number()).unwrap_or(0)
    };
    let default_has_alignment = default_style.horizontal_alignment.is_some()
        || default_style.vertical_alignment.is_some()
        || default_style.wrap_text
        || default_style.indent_level > 0
        || default_style.text_rotation != 0
        || default_style.shrink_to_fit
        || default_style.reading_order != 0
        || default_style.relative_indent != 0;
    let default_has_protection = !default_style.is_locked || default_style.is_hidden;

    xml.push_str(r#"<cellStyleXfs count="1">"#);
    xml.push_str(&format!(
        r#"<xf numFmtId="{default_num_fmt_id}" fontId="0" fillId="0" borderId="0"{}{}{}{}{}{}{}"#,
        if default_style.get_number_format().is_some() {
            r#" applyNumberFormat="1""#
        } else {
            ""
        },
        if style_has_custom_font(default_style) {
            r#" applyFont="1""#
        } else {
            ""
        },
        if default_style.pattern != FillPattern::None
            || default_style.fill_color.is_some()
            || default_style.background_color.is_some()
        {
            r#" applyFill="1""#
        } else {
            ""
        },
        if default_style.borders != Borders::default() {
            r#" applyBorder="1""#
        } else {
            ""
        },
        if default_has_alignment {
            r#" applyAlignment="1""#
        } else {
            ""
        },
        if default_has_protection {
            r#" applyProtection="1""#
        } else {
            ""
        },
        if default_style.quote_prefix {
            r#" quotePrefix="1""#
        } else {
            ""
        }
    ));
    if default_has_alignment || default_has_protection {
        xml.push('>');
        if default_has_alignment {
            xml.push_str(&build_alignment_xml(default_style));
        }
        if default_has_protection {
            xml.push_str(&build_protection_xml(default_style));
        }
        xml.push_str("</xf>");
    } else {
        xml.push_str("/>");
    }
    xml.push_str("</cellStyleXfs>");
    xml.push_str(&format!(r#"<cellXfs count="{}">"#, styles.len() + 2));
    xml.push_str(&format!(
        r#"<xf numFmtId="{default_num_fmt_id}" fontId="0" fillId="0" borderId="0" xfId="0"{}{}{}{}{}{}{}"#,
        if default_style.get_number_format().is_some() {
            r#" applyNumberFormat="1""#
        } else {
            ""
        },
        if style_has_custom_font(default_style) {
            r#" applyFont="1""#
        } else {
            ""
        },
        if default_style.pattern != FillPattern::None
            || default_style.fill_color.is_some()
            || default_style.background_color.is_some()
        {
            r#" applyFill="1""#
        } else {
            ""
        },
        if default_style.borders != Borders::default() {
            r#" applyBorder="1""#
        } else {
            ""
        },
        if default_has_alignment {
            r#" applyAlignment="1""#
        } else {
            ""
        },
        if default_has_protection {
            r#" applyProtection="1""#
        } else {
            ""
        },
        if default_style.quote_prefix {
            r#" quotePrefix="1""#
        } else {
            ""
        }
    ));
    if default_has_alignment || default_has_protection {
        xml.push('>');
        if default_has_alignment {
            xml.push_str(&build_alignment_xml(default_style));
        }
        if default_has_protection {
            xml.push_str(&build_protection_xml(default_style));
        }
        xml.push_str("</xf>");
    } else {
        xml.push_str("/>");
    }
    xml.push_str(
        r#"<xf numFmtId="164" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>"#,
    );
    for style in styles {
        let num_fmt_id = if let Some(custom) = style.get_custom() {
            num_fmt_ids.get(custom).copied().unwrap_or(0)
        } else {
            u32::try_from(style.get_number()).unwrap_or(0)
        };
        let font_id = font_ids
            .get(&font_dedup_key(&style.font))
            .copied()
            .unwrap_or(0);
        let fill_id = fill_ids
            .get(&(
                style.pattern,
                style.fill_color.as_ref().map(|v| normalize_fill_color(v)),
                style
                    .background_color
                    .as_ref()
                    .map(|v| normalize_fill_color(v)),
            ))
            .copied()
            .unwrap_or(0);
        let border_id = border_ids.get(&style.borders).copied().unwrap_or(0);
        let has_alignment = style.horizontal_alignment.is_some()
            || style.vertical_alignment.is_some()
            || style.wrap_text
            || style.indent_level > 0
            || style.text_rotation != 0
            || style.shrink_to_fit
            || style.reading_order != 0
            || style.relative_indent != 0;
        let has_protection = !style.is_locked || style.is_hidden;
        if has_alignment || has_protection {
            xml.push_str(&format!(
                r#"<xf numFmtId="{num_fmt_id}" fontId="{font_id}" fillId="{fill_id}" borderId="{border_id}" xfId="0"{}{}{}{}{}{}{}>"#,
                if style.get_number_format().is_some() {
                    r#" applyNumberFormat="1""#
                } else {
                    ""
                },
                if style_has_custom_font(style) {
                    r#" applyFont="1""#
                } else {
                    ""
                },
                if style.pattern != FillPattern::None
                    || style.fill_color.is_some()
                    || style.background_color.is_some()
                {
                    r#" applyFill="1""#
                } else {
                    ""
                },
                if style.borders != Borders::default() {
                    r#" applyBorder="1""#
                } else {
                    ""
                },
                if has_alignment {
                    r#" applyAlignment="1""#
                } else {
                    ""
                },
                if has_protection {
                    r#" applyProtection="1""#
                } else {
                    ""
                },
                if style.quote_prefix {
                    r#" quotePrefix="1""#
                } else {
                    ""
                }
            ));
            if has_alignment {
                xml.push_str(&build_alignment_xml(style));
            }
            if has_protection {
                xml.push_str(&build_protection_xml(style));
            }
            xml.push_str("</xf>");
        } else {
            xml.push_str(&format!(
                r#"<xf numFmtId="{num_fmt_id}" fontId="{font_id}" fillId="{fill_id}" borderId="{border_id}" xfId="0"{}{}{}{}{}{}{} />"#,
                if style.get_number_format().is_some() {
                    r#" applyNumberFormat="1""#
                } else {
                    ""
                },
                if style_has_custom_font(style) {
                    r#" applyFont="1""#
                } else {
                    ""
                },
                if style.pattern != FillPattern::None
                    || style.fill_color.is_some()
                    || style.background_color.is_some()
                {
                    r#" applyFill="1""#
                } else {
                    ""
                },
                if style.borders != Borders::default() {
                    r#" applyBorder="1""#
                } else {
                    ""
                },
                if has_protection {
                    r#" applyProtection="1""#
                } else {
                    ""
                },
                if has_alignment {
                    r#" applyAlignment="1""#
                } else {
                    ""
                },
                if style.quote_prefix {
                    r#" quotePrefix="1""#
                } else {
                    ""
                }
            ));
        }
    }
    xml.push_str("</cellXfs>");
    xml.push_str(
        r#"<cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles>"#,
    );
    let total_differential_style_count = differential_styles
        .len()
        .max(minimum_differential_style_count);
    if total_differential_style_count > 0 {
        xml.push_str(&format!(
            r#"<dxfs count="{}">"#,
            total_differential_style_count
        ));
        for style in differential_styles {
            xml.push_str("<dxf>");
            if let Some(code) = style.get_number_format() {
                xml.push_str(&format!(
                    r#"<numFmt numFmtId="0" formatCode="{}"/>"#,
                    xml_escape(code)
                ));
            }
            if style_has_custom_font(style) {
                xml.push_str("<font>");
                if style.font.underline != FontUnderlineType::None {
                    xml.push_str(&build_underline_xml(style.font.underline));
                }
                if style.font.is_bold {
                    xml.push_str("<b/>");
                }
                if style.font.is_italic {
                    xml.push_str("<i/>");
                }
                if style.font.is_strikeout {
                    xml.push_str("<strike/>");
                }
                xml.push_str(&format!(
                    r#"<sz val="{}"/>"#,
                    trim_font_size(style.font.size.0)
                ));
                if let Some(color) = style
                    .font
                    .color
                    .as_ref()
                    .map(|value| normalize_fill_color(value))
                {
                    xml.push_str(&format!(r#"<color rgb="{color}"/>"#));
                }
                xml.push_str(&format!(
                    r#"<name val="{}"/></font>"#,
                    xml_escape(&style.font.name)
                ));
            }
            if style.pattern != FillPattern::None
                || style.fill_color.is_some()
                || style.background_color.is_some()
            {
                let differential_background = if matches!(style.pattern, FillPattern::Solid)
                    && style.background_color.is_none()
                {
                    style.fill_color.as_deref()
                } else {
                    style.background_color.as_deref()
                };
                xml.push_str(&build_fill_xml(
                    style.pattern,
                    style.fill_color.as_deref(),
                    differential_background,
                ));
            }
            if style.horizontal_alignment.is_some()
                || style.vertical_alignment.is_some()
                || style.wrap_text
                || style.indent_level > 0
                || style.text_rotation != 0
                || style.shrink_to_fit
                || style.reading_order != 0
                || style.relative_indent != 0
            {
                xml.push_str(&build_alignment_xml(style));
            }
            if style.borders != Borders::default() {
                xml.push_str("<border");
                if style.borders.diagonal_up {
                    xml.push_str(r#" diagonalUp="1""#);
                }
                if style.borders.diagonal_down {
                    xml.push_str(r#" diagonalDown="1""#);
                }
                xml.push('>');
                xml.push_str(&build_border_side_xml("left", &style.borders.left));
                xml.push_str(&build_border_side_xml("right", &style.borders.right));
                xml.push_str(&build_border_side_xml("top", &style.borders.top));
                xml.push_str(&build_border_side_xml("bottom", &style.borders.bottom));
                xml.push_str(&build_border_side_xml("diagonal", &style.borders.diagonal));
                xml.push_str("</border>");
            }
            if !style.is_locked || style.is_hidden {
                xml.push_str(&build_protection_xml(style));
            }
            xml.push_str("</dxf>");
        }
        for _ in differential_styles.len()..total_differential_style_count {
            xml.push_str("<dxf/>");
        }
        xml.push_str("</dxfs>");
    }
    xml.push_str("</styleSheet>");
    xml
}

fn is_date_num_fmt_id(num_fmt_id: u32) -> bool {
    matches!(num_fmt_id, 14..=22 | 45..=47)
}

fn looks_like_date_format(code: &str) -> bool {
    let without_literals = strip_quoted_sections(code);
    let has_date_tokens = without_literals.contains('y')
        || without_literals.contains('d')
        || without_literals.contains("am/pm")
        || without_literals.contains("h:");
    has_date_tokens && without_literals.contains('m') || without_literals.contains('s')
}

fn strip_quoted_sections(code: &str) -> String {
    let mut out = String::new();
    let mut in_quotes = false;
    for ch in code.chars() {
        if ch == '"' {
            in_quotes = !in_quotes;
            continue;
        }
        if !in_quotes {
            out.push(ch);
        }
    }
    out
}

fn parse_horizontal_alignment(value: &str) -> Option<HorizontalAlignment> {
    match value {
        "general" => Some(HorizontalAlignment::General),
        "left" => Some(HorizontalAlignment::Left),
        "center" => Some(HorizontalAlignment::Center),
        "right" => Some(HorizontalAlignment::Right),
        "fill" => Some(HorizontalAlignment::Fill),
        "justify" => Some(HorizontalAlignment::Justify),
        "centerContinuous" => Some(HorizontalAlignment::CenterContinuous),
        "distributed" => Some(HorizontalAlignment::Distributed),
        _ => None,
    }
}

fn parse_vertical_alignment(value: &str) -> Option<VerticalAlignment> {
    match value {
        "top" => Some(VerticalAlignment::Top),
        "center" => Some(VerticalAlignment::Center),
        "bottom" => Some(VerticalAlignment::Bottom),
        "justify" => Some(VerticalAlignment::Justify),
        "distributed" => Some(VerticalAlignment::Distributed),
        _ => None,
    }
}

fn normalize_fill_color(value: &str) -> String {
    let trimmed = value.trim().to_ascii_uppercase();
    if trimmed.len() == 6 {
        format!("FF{trimmed}")
    } else {
        trimmed
    }
}

fn parse_fill_pattern(value: Option<&str>) -> FillPattern {
    match value.unwrap_or("none") {
        "solid" => FillPattern::Solid,
        "mediumGray" => FillPattern::MediumGray,
        "darkGray" => FillPattern::DarkGray,
        "gray125" => FillPattern::Gray125,
        "gray0625" => FillPattern::Gray0625,
        "darkHorizontal" => FillPattern::DarkHorizontal,
        "darkVertical" => FillPattern::DarkVertical,
        "darkDown" => FillPattern::DarkDown,
        "darkUp" => FillPattern::DarkUp,
        "darkGrid" => FillPattern::DarkGrid,
        "darkTrellis" => FillPattern::DarkTrellis,
        "lightHorizontal" => FillPattern::LightHorizontal,
        "lightVertical" => FillPattern::LightVertical,
        "lightDown" => FillPattern::LightDown,
        "lightUp" => FillPattern::LightUp,
        "lightGrid" => FillPattern::LightGrid,
        "lightTrellis" => FillPattern::LightTrellis,
        _ => FillPattern::None,
    }
}

fn fill_pattern_xml(value: FillPattern) -> &'static str {
    match value {
        FillPattern::None => "none",
        FillPattern::Solid => "solid",
        FillPattern::MediumGray => "mediumGray",
        FillPattern::DarkGray => "darkGray",
        FillPattern::Gray125 => "gray125",
        FillPattern::Gray0625 => "gray0625",
        FillPattern::DarkHorizontal => "darkHorizontal",
        FillPattern::DarkVertical => "darkVertical",
        FillPattern::DarkDown => "darkDown",
        FillPattern::DarkUp => "darkUp",
        FillPattern::DarkGrid => "darkGrid",
        FillPattern::DarkTrellis => "darkTrellis",
        FillPattern::LightHorizontal => "lightHorizontal",
        FillPattern::LightVertical => "lightVertical",
        FillPattern::LightDown => "lightDown",
        FillPattern::LightUp => "lightUp",
        FillPattern::LightGrid => "lightGrid",
        FillPattern::LightTrellis => "lightTrellis",
    }
}

fn build_fill_xml(
    pattern: FillPattern,
    foreground: Option<&str>,
    background: Option<&str>,
) -> String {
    let mut xml = format!(
        r#"<fill><patternFill patternType="{}">"#,
        fill_pattern_xml(pattern)
    );
    if let Some(foreground) = foreground.map(normalize_fill_color) {
        xml.push_str(&format!(r#"<fgColor rgb="{foreground}"/>"#));
    }
    if let Some(background) = background.map(normalize_fill_color) {
        xml.push_str(&format!(r#"<bgColor rgb="{background}"/>"#));
    }
    xml.push_str("</patternFill></fill>");
    xml
}

fn parse_underline_type(node: roxmltree::Node<'_, '_>) -> FontUnderlineType {
    match node.attribute("val").unwrap_or("single") {
        "double" => FontUnderlineType::Double,
        "singleAccounting" => FontUnderlineType::Accounting,
        "doubleAccounting" => FontUnderlineType::DoubleAccounting,
        "none" => FontUnderlineType::None,
        _ => FontUnderlineType::Single,
    }
}

fn build_underline_xml(value: FontUnderlineType) -> String {
    match value {
        FontUnderlineType::None => String::new(),
        FontUnderlineType::Single => "<u/>".to_string(),
        FontUnderlineType::Double => r#"<u val="double"/>"#.to_string(),
        FontUnderlineType::Accounting => r#"<u val="singleAccounting"/>"#.to_string(),
        FontUnderlineType::DoubleAccounting => r#"<u val="doubleAccounting"/>"#.to_string(),
        _ => "<u/>".to_string(),
    }
}

fn trim_font_size(value: f64) -> String {
    let text = value.to_string();
    if let Some(trimmed) = text.strip_suffix(".0") {
        trimmed.to_string()
    } else {
        text
    }
}

fn style_has_custom_font(style: &CellStyle) -> bool {
    style.font != Font::default()
}

/// Builds the key a font is deduplicated by in the `fonts` table. Colors are
/// normalized so that equivalent spellings collapse onto one entry.
fn font_dedup_key(font: &Font) -> Font {
    let mut key = font.clone();
    key.color = key.color.map(|value| normalize_fill_color(&value));
    key
}

fn horizontal_alignment_xml(value: HorizontalAlignment) -> &'static str {
    match value {
        HorizontalAlignment::General => "general",
        HorizontalAlignment::Left => "left",
        HorizontalAlignment::Center => "center",
        HorizontalAlignment::Right => "right",
        HorizontalAlignment::Fill => "fill",
        HorizontalAlignment::Justify => "justify",
        HorizontalAlignment::CenterContinuous => "centerContinuous",
        HorizontalAlignment::Distributed => "distributed",
    }
}

fn build_alignment_xml(style: &CellStyle) -> String {
    let mut xml = String::from("<alignment");
    if let Some(value) = style.horizontal_alignment {
        xml.push_str(&format!(
            r#" horizontal="{}""#,
            horizontal_alignment_xml(value)
        ));
    }
    if let Some(value) = style.vertical_alignment {
        xml.push_str(&format!(r#" vertical="{}""#, vertical_alignment_xml(value)));
    }
    if style.wrap_text {
        xml.push_str(r#" wrapText="1""#);
    }
    if style.indent_level > 0 {
        xml.push_str(&format!(r#" indent="{}""#, style.indent_level));
    }
    if style.text_rotation != 0 {
        xml.push_str(&format!(r#" textRotation="{}""#, style.text_rotation));
    }
    if style.shrink_to_fit {
        xml.push_str(r#" shrinkToFit="1""#);
    }
    if style.reading_order != 0 {
        xml.push_str(&format!(r#" readingOrder="{}""#, style.reading_order));
    }
    if style.relative_indent != 0 {
        xml.push_str(&format!(r#" relativeIndent="{}""#, style.relative_indent));
    }
    xml.push_str("/>");
    xml
}

fn build_protection_xml(style: &CellStyle) -> String {
    let mut xml = String::from("<protection");
    if !style.is_locked {
        xml.push_str(r#" locked="0""#);
    }
    if style.is_hidden {
        xml.push_str(r#" hidden="1""#);
    }
    xml.push_str("/>");
    xml
}

fn parse_u8_attribute(value: Option<&str>) -> u8 {
    value.map(parse_u8_attribute_value).unwrap_or(0)
}

fn parse_u8_attribute_value(value: &str) -> u8 {
    value
        .parse::<u16>()
        .ok()
        .map(|v| v.min(250) as u8)
        .unwrap_or(0)
}

fn parse_u16_attribute(value: Option<&str>) -> u16 {
    value.map(parse_u16_attribute_value).unwrap_or(0)
}

fn parse_u16_attribute_value(value: &str) -> u16 {
    value
        .parse::<u16>()
        .ok()
        .filter(|v| *v <= 180 || *v == 255)
        .unwrap_or(0)
}

fn parse_i32_attribute(value: Option<&str>) -> i32 {
    value.map(parse_i32_attribute_value).unwrap_or(0)
}

fn parse_i32_attribute_value(value: &str) -> i32 {
    value.parse::<i32>().unwrap_or(0)
}

fn parse_border_line_style(value: Option<&str>) -> BorderLineStyle {
    match value {
        Some("thin") => BorderLineStyle::Thin,
        Some("dotted") => BorderLineStyle::Dotted,
        Some("dashed") => BorderLineStyle::Dashed,
        Some("hair") => BorderLineStyle::Hair,
        Some("medium") => BorderLineStyle::Medium,
        Some("mediumDashed") => BorderLineStyle::MediumDashed,
        Some("mediumDashDot") => BorderLineStyle::MediumDashDot,
        Some("dashDot") => BorderLineStyle::DashDot,
        Some("dashDotDot") => BorderLineStyle::DashDotDot,
        Some("mediumDashDotDot") => BorderLineStyle::MediumDashDotDot,
        Some("double") => BorderLineStyle::Double,
        Some("slantDashDot") => BorderLineStyle::SlantedDashDot,
        Some("thick") => BorderLineStyle::Thick,
        _ => BorderLineStyle::None,
    }
}

fn read_border_side(border: &roxmltree::Node<'_, '_>, tag_name: &str) -> Border {
    let Some(side) = border
        .children()
        .find(|n| n.is_element() && n.has_tag_name(tag_name))
    else {
        return Border::default();
    };

    Border {
        line_style: parse_border_line_style(side.attribute("style")),
        color: side
            .children()
            .find(|n| n.is_element() && n.has_tag_name("color"))
            .and_then(|color| color.attribute("rgb"))
            .map(normalize_fill_color),
    }
}

fn build_border_side_xml(name: &str, border: &Border) -> String {
    if border.line_style == BorderLineStyle::None && border.color.is_none() {
        return format!("<{name}/>");
    }
    let mut xml = format!(r#"<{name}"#);
    match border.line_style {
        BorderLineStyle::Thin => xml.push_str(r#" style="thin""#),
        BorderLineStyle::Dotted => xml.push_str(r#" style="dotted""#),
        BorderLineStyle::Dashed => xml.push_str(r#" style="dashed""#),
        BorderLineStyle::Hair => xml.push_str(r#" style="hair""#),
        BorderLineStyle::Medium => xml.push_str(r#" style="medium""#),
        BorderLineStyle::MediumDashed => xml.push_str(r#" style="mediumDashed""#),
        BorderLineStyle::MediumDashDot => xml.push_str(r#" style="mediumDashDot""#),
        BorderLineStyle::DashDot => xml.push_str(r#" style="dashDot""#),
        BorderLineStyle::DashDotDot => xml.push_str(r#" style="dashDotDot""#),
        BorderLineStyle::MediumDashDotDot => xml.push_str(r#" style="mediumDashDotDot""#),
        BorderLineStyle::Double => xml.push_str(r#" style="double""#),
        BorderLineStyle::SlantedDashDot => xml.push_str(r#" style="slantDashDot""#),
        BorderLineStyle::Thick => xml.push_str(r#" style="thick""#),
        BorderLineStyle::None => {}
    }
    xml.push('>');
    if let Some(color) = border
        .color
        .as_ref()
        .map(|value| normalize_fill_color(value))
    {
        xml.push_str(&format!(r#"<color rgb="{color}"/>"#));
    }
    xml.push_str(&format!("</{name}>"));
    xml
}

fn vertical_alignment_xml(value: VerticalAlignment) -> &'static str {
    match value {
        VerticalAlignment::Top => "top",
        VerticalAlignment::Center => "center",
        VerticalAlignment::Bottom => "bottom",
        VerticalAlignment::Justify => "justify",
        VerticalAlignment::Distributed => "distributed",
    }
}
