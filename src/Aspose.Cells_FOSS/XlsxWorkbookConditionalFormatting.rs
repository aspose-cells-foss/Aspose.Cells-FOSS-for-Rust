use super::*;

pub(crate) fn conditional_formatting_xml(
    worksheet: &Worksheet,
    differential_style_index_map: &HashMap<CellStyle, usize>,
) -> Option<String> {
    let ordered = get_ordered_conditional_formattings(&worksheet.conditional_formattings);
    if ordered.is_empty() {
        return None;
    }

    let mut xml = String::new();
    for formatting in ordered {
        if formatting.areas.is_empty() || formatting.conditions.is_empty() {
            continue;
        }
        xml.push_str(&format!(
            r#"<conditionalFormatting sqref="{}">"#,
            build_sqref(&formatting.areas)
        ));
        for (condition_index, condition) in formatting.conditions.iter().enumerate() {
            xml.push_str(&build_condition_rule(
                formatting,
                condition,
                condition_index + 1,
                differential_style_index_map,
            ));
        }
        xml.push_str("</conditionalFormatting>");
    }
    if xml.is_empty() {
        None
    } else {
        Some(xml)
    }
}

pub(crate) fn apply_conditional_formattings_from_xml(
    worksheet: &mut Worksheet,
    doc: &roxmltree::Document<'_>,
    differential_styles: &[CellStyle],
) -> Result<(), CellsError> {
    worksheet.conditional_formattings.clear();

    for formatting_node in doc
        .descendants()
        .filter(|node| node.has_tag_name("conditionalFormatting"))
    {
        let Some(sqref) = formatting_node.attribute("sqref") else {
            continue;
        };
        let Some(areas) = try_load_areas(sqref) else {
            continue;
        };
        let mut formatting = ConditionalFormattingModel {
            areas,
            conditions: Vec::new(),
        };

        for rule_node in formatting_node
            .children()
            .filter(|node| node.is_element() && node.has_tag_name("cfRule"))
        {
            if let Some(condition) =
                try_load_condition(&formatting, rule_node, differential_styles)?
            {
                formatting.conditions.push(condition);
            }
        }

        if !formatting.conditions.is_empty() {
            worksheet.conditional_formattings.push(formatting);
        }
    }

    Ok(())
}

fn build_condition_rule(
    formatting: &ConditionalFormattingModel,
    condition: &FormatConditionModel,
    fallback_priority: usize,
    differential_style_index_map: &HashMap<CellStyle, usize>,
) -> String {
    let mut xml = format!(
        r#"<cfRule type="{}" priority="{}""#,
        to_rule_type_name(condition),
        if condition.priority > 0 {
            condition.priority
        } else {
            fallback_priority as i32
        }
    );
    if condition.stop_if_true {
        xml.push_str(r#" stopIfTrue="1""#);
    }
    if condition.style != CellStyle::default() {
        if let Some(dxf_id) = differential_style_index_map.get(&condition.style) {
            xml.push_str(&format!(r#" dxfId="{dxf_id}""#));
        }
    }

    match condition.condition_type {
        FormatConditionType::CellValue => {
            if let Some(operator_name) = to_operator_name(condition.operator.clone()) {
                xml.push_str(&format!(r#" operator="{operator_name}""#));
            }
            xml.push('>');
            add_formula_element(&mut xml, condition.formula1.as_deref());
            add_formula_element(&mut xml, condition.formula2.as_deref());
            xml.push_str("</cfRule>");
        }
        FormatConditionType::Expression => {
            xml.push('>');
            add_formula_element(&mut xml, condition.formula1.as_deref());
            xml.push_str("</cfRule>");
        }
        FormatConditionType::ContainsText
        | FormatConditionType::NotContainsText
        | FormatConditionType::BeginsWith
        | FormatConditionType::EndsWith => {
            if let Some(text) = condition.formula1.as_deref() {
                xml.push_str(&format!(r#" text="{}""#, xml_escape(text)));
            }
            xml.push('>');
            if let Some(text) = condition.formula1.as_deref() {
                let anchor = get_anchor_cell_reference(formatting);
                add_formula_element(
                    &mut xml,
                    Some(&build_text_rule_formula(
                        condition.condition_type.clone(),
                        text,
                        &anchor,
                    )),
                );
            }
            xml.push_str("</cfRule>");
        }
        FormatConditionType::TimePeriod => {
            if let Some(value) = condition.time_period.as_deref() {
                xml.push_str(&format!(r#" timePeriod="{}""#, xml_escape(value)));
            }
            xml.push_str("/>");
        }
        FormatConditionType::Top10 | FormatConditionType::Bottom10 => {
            if matches!(condition.condition_type, FormatConditionType::Bottom10) || !condition.top {
                xml.push_str(r#" bottom="1""#);
            }
            if condition.percent {
                xml.push_str(r#" percent="1""#);
            }
            if condition.rank > 0 {
                xml.push_str(&format!(r#" rank="{}""#, condition.rank));
            }
            xml.push_str("/>");
        }
        FormatConditionType::AboveAverage | FormatConditionType::BelowAverage => {
            if matches!(condition.condition_type, FormatConditionType::BelowAverage)
                || !condition.above
            {
                xml.push_str(r#" aboveAverage="0""#);
            }
            if condition.standard_deviation > 0 {
                xml.push_str(&format!(r#" stdDev="{}""#, condition.standard_deviation));
            }
            xml.push_str("/>");
        }
        FormatConditionType::ColorScale => {
            xml.push('>');
            xml.push_str(&build_color_scale_element(condition));
            xml.push_str("</cfRule>");
        }
        FormatConditionType::DataBar => {
            xml.push('>');
            xml.push_str(&build_data_bar_element(condition));
            xml.push_str("</cfRule>");
        }
        FormatConditionType::IconSet => {
            xml.push('>');
            xml.push_str(&build_icon_set_element(condition));
            xml.push_str("</cfRule>");
        }
        FormatConditionType::DuplicateValues | FormatConditionType::UniqueValues => {
            xml.push_str("/>");
        }
    }

    xml
}

fn try_load_areas(sqref: &str) -> Option<Vec<CellArea>> {
    let mut areas = Vec::new();
    for token in sqref.split_whitespace() {
        if let Ok(range) = parse_a1_range(token) {
            if let Ok(area) = CellArea::create_cell_area(
                range.start.row as i32,
                range.start.column as i32,
                range.end.row as i32,
                range.end.column as i32,
            ) {
                areas.push(area);
            }
        }
    }
    if areas.is_empty() {
        return None;
    }
    FormatConditionCollection::sort_areas(&mut areas);
    Some(areas)
}

fn try_load_condition(
    formatting: &ConditionalFormattingModel,
    rule_node: roxmltree::Node<'_, '_>,
    differential_styles: &[CellStyle],
) -> Result<Option<FormatConditionModel>, CellsError> {
    let Some(condition_type) = try_parse_rule_type(rule_node) else {
        return Ok(None);
    };

    let mut condition = FormatConditionModel {
        condition_type,
        operator: parse_operator_type(rule_node.attribute("operator")),
        stop_if_true: parse_bool_attribute(rule_node.attribute("stopIfTrue")),
        priority: parse_priority(rule_node.attribute("priority"), formatting),
        style: resolve_differential_style(rule_node.attribute("dxfId"), differential_styles),
        ..FormatConditionModel::default()
    };
    FormatConditionCollection::initialize_defaults(&mut condition);

    let formulas: Vec<&str> = rule_node
        .children()
        .filter(|node| node.is_element() && node.has_tag_name("formula"))
        .filter_map(|node| node.text())
        .collect();

    match condition.condition_type {
        FormatConditionType::Expression => {
            condition.formula1 = normalize_formula(formulas.first().copied());
        }
        FormatConditionType::CellValue => {
            condition.formula1 = normalize_formula(formulas.first().copied());
            condition.formula2 = normalize_formula(formulas.get(1).copied());
        }
        FormatConditionType::ContainsText
        | FormatConditionType::NotContainsText
        | FormatConditionType::BeginsWith
        | FormatConditionType::EndsWith => {
            condition.formula1 = normalize_text(rule_node.attribute("text"));
        }
        FormatConditionType::TimePeriod => {
            condition.time_period = normalize_text(rule_node.attribute("timePeriod"));
        }
        FormatConditionType::Top10 | FormatConditionType::Bottom10 => {
            condition.top = matches!(condition.condition_type, FormatConditionType::Top10);
            condition.percent = parse_bool_attribute(rule_node.attribute("percent"));
            condition.rank = parse_non_negative_int_attribute(rule_node.attribute("rank"));
        }
        FormatConditionType::AboveAverage | FormatConditionType::BelowAverage => {
            condition.above = matches!(condition.condition_type, FormatConditionType::AboveAverage);
            condition.standard_deviation =
                parse_non_negative_int_attribute(rule_node.attribute("stdDev"));
        }
        FormatConditionType::ColorScale => {
            load_color_scale(&mut condition, rule_node);
        }
        FormatConditionType::DataBar => {
            load_data_bar(&mut condition, rule_node);
        }
        FormatConditionType::IconSet => {
            load_icon_set(&mut condition, rule_node);
        }
        FormatConditionType::DuplicateValues => condition.duplicate = true,
        FormatConditionType::UniqueValues => condition.duplicate = false,
    }

    Ok(Some(condition))
}

fn resolve_differential_style(
    dxf_id: Option<&str>,
    differential_styles: &[CellStyle],
) -> CellStyle {
    dxf_id
        .and_then(|value| value.parse::<usize>().ok())
        .and_then(|index| differential_styles.get(index))
        .cloned()
        .unwrap_or_default()
}

fn try_parse_rule_type(rule_node: roxmltree::Node<'_, '_>) -> Option<FormatConditionType> {
    match normalize_token(rule_node.attribute("type")).as_deref() {
        Some("cellis") => Some(FormatConditionType::CellValue),
        Some("expression") => Some(FormatConditionType::Expression),
        Some("containstext") => Some(FormatConditionType::ContainsText),
        Some("notcontainstext") => Some(FormatConditionType::NotContainsText),
        Some("beginswith") => Some(FormatConditionType::BeginsWith),
        Some("endswith") => Some(FormatConditionType::EndsWith),
        Some("timeperiod") => Some(FormatConditionType::TimePeriod),
        Some("duplicatevalues") => Some(FormatConditionType::DuplicateValues),
        Some("uniquevalues") => Some(FormatConditionType::UniqueValues),
        Some("top10") => Some(if parse_bool_attribute(rule_node.attribute("bottom")) {
            FormatConditionType::Bottom10
        } else {
            FormatConditionType::Top10
        }),
        Some("aboveaverage") => Some(
            if rule_node.attribute("aboveAverage").is_some()
                && !parse_bool_attribute(rule_node.attribute("aboveAverage"))
            {
                FormatConditionType::BelowAverage
            } else {
                FormatConditionType::AboveAverage
            },
        ),
        Some("colorscale") => Some(FormatConditionType::ColorScale),
        Some("databar") => Some(FormatConditionType::DataBar),
        Some("iconset") => Some(FormatConditionType::IconSet),
        _ => None,
    }
}

fn parse_priority(attribute: Option<&str>, formatting: &ConditionalFormattingModel) -> i32 {
    attribute
        .and_then(|value| value.parse::<i32>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(formatting.conditions.len() as i32 + 1)
}

fn load_color_scale(condition: &mut FormatConditionModel, rule_node: roxmltree::Node<'_, '_>) {
    let Some(color_scale_node) = rule_node
        .children()
        .find(|node| node.is_element() && node.has_tag_name("colorScale"))
    else {
        return;
    };

    let cfvo_count = color_scale_node
        .children()
        .filter(|node| node.is_element() && node.has_tag_name("cfvo"))
        .count();
    condition.color_scale_count = if cfvo_count >= 3 { 3 } else { 2 };

    let colors: Vec<String> = color_scale_node
        .children()
        .filter(|node| node.is_element() && node.has_tag_name("color"))
        .filter_map(read_rgb_color)
        .collect();

    if let Some(color) = colors.first() {
        condition.min_color = Some(color.clone());
    }
    if condition.color_scale_count == 3 && colors.len() > 2 {
        condition.mid_color = Some(colors[1].clone());
        condition.max_color = Some(colors[2].clone());
    } else if colors.len() > 1 {
        condition.max_color = Some(colors[1].clone());
    }
}

fn load_data_bar(condition: &mut FormatConditionModel, rule_node: roxmltree::Node<'_, '_>) {
    let Some(data_bar_node) = rule_node
        .children()
        .find(|node| node.is_element() && node.has_tag_name("dataBar"))
    else {
        return;
    };
    if let Some(color_node) = data_bar_node
        .children()
        .find(|node| node.is_element() && node.has_tag_name("color"))
    {
        condition.bar_color = read_rgb_color(color_node);
    }
}

fn load_icon_set(condition: &mut FormatConditionModel, rule_node: roxmltree::Node<'_, '_>) {
    let Some(icon_set_node) = rule_node
        .children()
        .find(|node| node.is_element() && node.has_tag_name("iconSet"))
    else {
        return;
    };
    condition.icon_set_type = normalize_text(icon_set_node.attribute("iconSet"))
        .or_else(|| Some("3TrafficLights1".to_string()));
    condition.reverse_icons = parse_bool_attribute(icon_set_node.attribute("reverse"));
    condition.show_icon_only = icon_set_node.attribute("showValue").is_some()
        && !parse_bool_attribute(icon_set_node.attribute("showValue"));
}

fn build_color_scale_element(condition: &FormatConditionModel) -> String {
    let mut xml = String::from(r#"<colorScale><cfvo type="min"/>"#);
    if condition.color_scale_count == 3 {
        xml.push_str(r#"<cfvo type="percentile" val="50"/>"#);
    }
    xml.push_str(r#"<cfvo type="max"/>"#);
    xml.push_str(&build_color_element(
        condition.min_color.as_deref(),
        "FFF8696B",
    ));
    if condition.color_scale_count == 3 {
        xml.push_str(&build_color_element(
            condition.mid_color.as_deref(),
            "FFFFEB84",
        ));
    }
    xml.push_str(&build_color_element(
        condition.max_color.as_deref(),
        "FF63BE7B",
    ));
    xml.push_str("</colorScale>");
    xml
}

fn build_data_bar_element(condition: &FormatConditionModel) -> String {
    format!(
        "{}{}{}{}",
        r#"<dataBar><cfvo type="min"/><cfvo type="max"/>"#,
        build_color_element(condition.bar_color.as_deref(), "FF638EC6"),
        "</dataBar>",
        ""
    )
}

fn build_icon_set_element(condition: &FormatConditionModel) -> String {
    let icon_set_type = condition
        .icon_set_type
        .as_deref()
        .filter(|value| !value.is_empty())
        .unwrap_or("3TrafficLights1");
    let mut xml = format!(r#"<iconSet iconSet="{}""#, xml_escape(icon_set_type));
    if condition.reverse_icons {
        xml.push_str(r#" reverse="1""#);
    }
    if condition.show_icon_only {
        xml.push_str(r#" showValue="0""#);
    }
    xml.push('>');
    let icon_count = get_icon_count(icon_set_type);
    for index in 0..icon_count {
        xml.push_str(&format!(
            r#"<cfvo type="percent" val="{}"/>"#,
            (100 * index) / icon_count
        ));
    }
    xml.push_str("</iconSet>");
    xml
}

fn build_color_element(actual: Option<&str>, fallback: &str) -> String {
    let color = actual.filter(|value| value.len() == 8).unwrap_or(fallback);
    format!(r#"<color rgb="{}"/>"#, xml_escape(color))
}

fn add_formula_element(parent: &mut String, formula: Option<&str>) {
    if let Some(formula) = formula.filter(|formula| !formula.is_empty()) {
        parent.push_str(&format!(r#"<formula>{}</formula>"#, xml_escape(formula)));
    }
}

fn build_text_rule_formula(
    condition_type: FormatConditionType,
    text: &str,
    first_cell: &str,
) -> String {
    let escaped_text = text.replace('"', "\"\"");
    match condition_type {
        FormatConditionType::ContainsText => {
            format!(r#"NOT(ISERROR(SEARCH("{}",{})))"#, escaped_text, first_cell)
        }
        FormatConditionType::NotContainsText => {
            format!(r#"ISERROR(SEARCH("{}",{}))"#, escaped_text, first_cell)
        }
        FormatConditionType::BeginsWith => {
            format!(
                r#"LEFT({},LEN("{}"))="{}""#,
                first_cell, escaped_text, escaped_text
            )
        }
        FormatConditionType::EndsWith => {
            format!(
                r#"RIGHT({},LEN("{}"))="{}""#,
                first_cell, escaped_text, escaped_text
            )
        }
        _ => String::new(),
    }
}

fn get_anchor_cell_reference(formatting: &ConditionalFormattingModel) -> String {
    formatting
        .areas
        .first()
        .map(|area| to_a1_address(area.start_row as u32, area.start_column as u32))
        .unwrap_or_else(|| "A1".to_string())
}

fn get_ordered_conditional_formattings(
    collections: &[ConditionalFormattingModel],
) -> Vec<&ConditionalFormattingModel> {
    let mut ordered: Vec<&ConditionalFormattingModel> = collections
        .iter()
        .filter(|collection| !collection.areas.is_empty() && !collection.conditions.is_empty())
        .collect();
    ordered.sort_by(|left, right| {
        match FormatConditionCollection::compare_areas(left.areas[0], right.areas[0]) {
            value if value < 0 => std::cmp::Ordering::Less,
            value if value > 0 => std::cmp::Ordering::Greater,
            _ => std::cmp::Ordering::Equal,
        }
    });
    ordered
}

fn build_sqref(areas: &[CellArea]) -> String {
    areas
        .iter()
        .map(|area| to_area_reference(*area))
        .collect::<Vec<_>>()
        .join(" ")
}

fn to_area_reference(area: CellArea) -> String {
    let first = to_a1_address(area.start_row as u32, area.start_column as u32);
    if area.start_row == area.end_row && area.start_column == area.end_column {
        return first;
    }
    let last = to_a1_address(area.end_row as u32, area.end_column as u32);
    format!("{first}:{last}")
}

fn to_rule_type_name(condition: &FormatConditionModel) -> &'static str {
    match condition.condition_type {
        FormatConditionType::Expression => "expression",
        FormatConditionType::ContainsText => "containsText",
        FormatConditionType::NotContainsText => "notContainsText",
        FormatConditionType::BeginsWith => "beginsWith",
        FormatConditionType::EndsWith => "endsWith",
        FormatConditionType::TimePeriod => "timePeriod",
        FormatConditionType::DuplicateValues => "duplicateValues",
        FormatConditionType::UniqueValues => "uniqueValues",
        FormatConditionType::Top10 | FormatConditionType::Bottom10 => "top10",
        FormatConditionType::AboveAverage | FormatConditionType::BelowAverage => "aboveAverage",
        FormatConditionType::ColorScale => "colorScale",
        FormatConditionType::DataBar => "dataBar",
        FormatConditionType::IconSet => "iconSet",
        FormatConditionType::CellValue => "cellIs",
    }
}

fn to_operator_name(operator_type: OperatorType) -> Option<&'static str> {
    match operator_type {
        OperatorType::Between => Some("between"),
        OperatorType::Equal => Some("equal"),
        OperatorType::GreaterThan => Some("greaterThan"),
        OperatorType::GreaterOrEqual => Some("greaterThanOrEqual"),
        OperatorType::LessThan => Some("lessThan"),
        OperatorType::LessOrEqual => Some("lessThanOrEqual"),
        OperatorType::NotBetween => Some("notBetween"),
        OperatorType::NotEqual => Some("notEqual"),
        OperatorType::None => None,
    }
}

fn parse_operator_type(text: Option<&str>) -> OperatorType {
    match normalize_token(text).as_deref() {
        Some("between") => OperatorType::Between,
        Some("equal") => OperatorType::Equal,
        Some("greaterthan") => OperatorType::GreaterThan,
        Some("greaterthanorequal") => OperatorType::GreaterOrEqual,
        Some("lessthan") => OperatorType::LessThan,
        Some("lessthanorequal") => OperatorType::LessOrEqual,
        Some("notbetween") => OperatorType::NotBetween,
        Some("notequal") => OperatorType::NotEqual,
        _ => OperatorType::None,
    }
}

fn parse_non_negative_int_attribute(text: Option<&str>) -> i32 {
    text.and_then(|value| value.parse::<i32>().ok())
        .filter(|value| *value >= 0)
        .unwrap_or(0)
}

fn get_icon_count(icon_set_type: &str) -> i32 {
    match icon_set_type.chars().next() {
        Some('4') => 4,
        Some('5') => 5,
        _ => 3,
    }
}

fn normalize_token(value: Option<&str>) -> Option<String> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }
    Some(value.to_ascii_lowercase())
}

fn normalize_formula(value: Option<&str>) -> Option<String> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }
    Some(value.trim_start_matches('=').to_string())
}

fn normalize_text(value: Option<&str>) -> Option<String> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }
    Some(value.to_string())
}

fn read_rgb_color(node: roxmltree::Node<'_, '_>) -> Option<String> {
    let rgb = normalize_text(node.attribute("rgb"))?;
    if rgb.len() == 8 {
        Some(rgb)
    } else {
        None
    }
}

fn parse_bool_attribute(value: Option<&str>) -> bool {
    value
        .map(|value| matches!(value, "1" | "true" | "TRUE"))
        .unwrap_or(false)
}
