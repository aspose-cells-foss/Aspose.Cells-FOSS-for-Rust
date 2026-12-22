use super::xlsx_workbook_serializer::namespaced_xml_fragment;
use super::*;

const X14: &str = "http://schemas.microsoft.com/office/spreadsheetml/2009/9/main";
const XM: &str = "http://schemas.microsoft.com/office/excel/2006/main";

fn push_extended_rules(xml: &mut String, pivot: bool, rules: &str, sqref: &str) {
    if rules.is_empty() || (!pivot && sqref.is_empty()) {
        return;
    }
    xml.push_str(if pivot {
        r#"<x14:conditionalFormatting pivot="1">"#
    } else {
        "<x14:conditionalFormatting>"
    });
    xml.push_str(rules);
    if !sqref.is_empty() {
        xml.push_str(&format!("<xm:sqref>{}</xm:sqref>", xml_escape(sqref)));
    }
    xml.push_str("</x14:conditionalFormatting>");
}

pub(super) fn conditional_formatting_extensions_xml(worksheet: &Worksheet) -> String {
    let mut rules = worksheet.standalone_conditional_formats_xml.clone();
    for formatting in &worksheet.conditional_formattings {
        for condition in &formatting.conditions {
            if condition.condition_type != FormatConditionType::DataBar {
                continue;
            }
            if let Some((_, rule)) = &condition.data_bar_extension {
                // The area can change independently of the imported rule.
                push_extended_rules(
                    &mut rules,
                    formatting.pivot,
                    rule,
                    &build_sqref(&formatting.areas),
                );
            }
        }
    }
    if rules.is_empty() {
        return rules;
    }
    format!(
        r#"<ext uri="{{78C0D931-6437-407d-A8EE-F0AAD7539E65}}" xmlns:x14="{X14}" xmlns:xm="{XM}"><x14:conditionalFormattings>{rules}</x14:conditionalFormattings></ext>"#
    )
}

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
        // Pivot tables link their conditional formats to these worksheet rules.
        let pivot = if formatting.pivot {
            r#" pivot="1""#
        } else {
            ""
        };
        xml.push_str(&format!("<conditionalFormatting{pivot}"));
        if !formatting.areas.is_empty() {
            xml.push_str(&format!(r#" sqref="{}""#, build_sqref(&formatting.areas)));
        }
        xml.push('>');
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
    if xml.is_empty() { None } else { Some(xml) }
}

pub(crate) fn apply_conditional_formattings_from_xml(
    worksheet: &mut Worksheet,
    doc: &roxmltree::Document<'_>,
    differential_styles: &[CellStyle],
) -> Result<(), CellsError> {
    worksheet.conditional_formattings.clear();
    // Excel links each base rule to its extended display settings by GUID.
    let mut data_bars: HashMap<_, _> = doc
        .root_element()
        .children()
        .filter(|node| node.has_tag_name("extLst"))
        .flat_map(|node| node.descendants())
        .filter(|node| {
            node.has_tag_name((X14, "cfRule")) && node.attribute("type") == Some("dataBar")
        })
        .filter_map(|node| Some((node.attribute("id")?, node)))
        .collect();

    for formatting_node in doc.descendants().filter(|node| {
        node.has_tag_name("conditionalFormatting") && node.tag_name().namespace() != Some(X14)
    }) {
        // A pivot area can supply the scope instead of a worksheet sqref.
        let pivot = parse_bool_attribute(formatting_node.attribute("pivot"));
        let areas = match formatting_node.attribute("sqref") {
            None if pivot => Vec::new(),
            Some(sqref) => {
                let Some(areas) = try_load_areas(sqref) else {
                    continue;
                };
                areas
            }
            None => continue,
        };
        let mut formatting = ConditionalFormattingModel {
            pivot,
            areas,
            conditions: Vec::new(),
        };

        for rule_node in formatting_node
            .children()
            .filter(|node| node.is_element() && node.has_tag_name("cfRule"))
        {
            if let Some(mut condition) =
                try_load_condition(&formatting, rule_node, differential_styles)?
            {
                if condition.condition_type == FormatConditionType::DataBar {
                    let id = rule_node
                        .descendants()
                        .find(|n| n.has_tag_name((X14, "id")))
                        .and_then(|n| n.text());
                    if let Some((id, rule)) = id.and_then(|id| data_bars.remove_entry(id)) {
                        condition.data_bar_extension = Some((
                            id.to_string(),
                            namespaced_xml_fragment(doc.input_text(), rule)?,
                        ));
                    }
                }
                formatting.conditions.push(condition);
            }
        }

        if !formatting.conditions.is_empty() {
            worksheet.conditional_formattings.push(formatting);
        }
    }

    // Only rules linked to an editable base data bar are emitted elsewhere.
    // Standalone x14 data bars may have no id at all.
    for group in doc
        .descendants()
        .filter(|n| n.has_tag_name((X14, "conditionalFormatting")))
    {
        let pivot = parse_bool_attribute(group.attribute("pivot"));
        let sqref = group
            .children()
            .find(|n| n.has_tag_name((XM, "sqref")))
            .and_then(|n| n.text())
            .unwrap_or_default();
        let mut rules = String::new();
        for rule in group.children().filter(|n| n.has_tag_name((X14, "cfRule"))) {
            if rule.attribute("type") == Some("dataBar")
                && rule
                    .attribute("id")
                    .is_some_and(|id| !data_bars.contains_key(id))
            {
                continue;
            }
            rules.push_str(&namespaced_xml_fragment(doc.input_text(), rule)?);
        }
        push_extended_rules(
            &mut worksheet.standalone_conditional_formats_xml,
            pivot,
            &rules,
            sqref,
        );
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
    if let Some((index, _)) = condition
        .original_differential_style
        .as_ref()
        .filter(|(_, style)| style == &condition.style)
    {
        // Parsed styles can compare equal despite different theme colors or
        // explicit border/fill clearing. Keep the original DXF when unchanged.
        xml.push_str(&format!(r#" dxfId="{index}""#));
    } else if condition.style != CellStyle::default() {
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
            // Excel uses "notContains" for the operator but "notContainsText" for the rule.
            let operator = match condition.condition_type {
                FormatConditionType::NotContainsText => "notContains",
                _ => to_rule_type_name(condition),
            };
            xml.push_str(&format!(r#" operator="{operator}""#));
            if let Some(text) = condition.formula1.as_deref() {
                xml.push_str(&format!(r#" text="{}""#, xml_escape(text)));
            }
            xml.push('>');
            let generated = condition.formula1.as_deref().map(|text| {
                build_text_rule_formula(
                    condition.condition_type.clone(),
                    text,
                    &get_anchor_cell_reference(formatting),
                )
            });
            let formula = condition
                .original_text_formula
                .as_ref()
                .filter(|(baseline, _)| baseline == &generated)
                .map(|(_, original)| original.as_str())
                .or(generated.as_deref());
            add_formula_element(&mut xml, formula);
            xml.push_str("</cfRule>");
        }
        FormatConditionType::TimePeriod => {
            if let Some(value) = condition.time_period.as_deref() {
                xml.push_str(&format!(r#" timePeriod="{}""#, xml_escape(value)));
            }
            if let Some(formula) = condition.formula1.as_deref() {
                xml.push('>');
                add_formula_element(&mut xml, Some(formula));
                xml.push_str("</cfRule>");
            } else {
                xml.push_str("/>");
            }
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
            finish_rule_with_fallback(&mut xml, condition);
        }
        FormatConditionType::AboveAverage | FormatConditionType::BelowAverage => {
            if matches!(condition.condition_type, FormatConditionType::BelowAverage)
                || !condition.above
            {
                xml.push_str(r#" aboveAverage="0""#);
            }
            if condition.equal_average {
                xml.push_str(r#" equalAverage="1""#);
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
            if let Some((id, _)) = &condition.data_bar_extension {
                xml.push_str(&format!(
                    r#"<extLst><ext uri="{{B025F937-C7B1-47D3-B67F-A62EFF666E3E}}" xmlns:x14="{X14}"><x14:id>{}</x14:id></ext></extLst>"#,
                    xml_escape(id)
                ));
            }
            xml.push_str("</cfRule>");
        }
        FormatConditionType::IconSet => {
            xml.push('>');
            xml.push_str(&build_icon_set_element(condition));
            xml.push_str("</cfRule>");
        }
        FormatConditionType::DuplicateValues | FormatConditionType::UniqueValues => {
            finish_rule_with_fallback(&mut xml, condition);
        }
    }

    xml
}

fn finish_rule_with_fallback(xml: &mut String, condition: &FormatConditionModel) {
    if let Some(formula) = &condition.original_fallback_formula {
        xml.push('>');
        add_formula_element(xml, Some(formula));
        xml.push_str("</cfRule>");
    } else {
        xml.push_str("/>");
    }
}

fn try_load_areas(sqref: &str) -> Option<Vec<CellArea>> {
    let mut areas = Vec::new();
    for token in sqref.split_whitespace() {
        let reference = if token.contains(':') {
            token.to_string()
        } else {
            format!("{token}:{token}")
        };
        if let Ok(range) = parse_a1_range(&reference) {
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
    // Range order determines the anchor for relative formulas in imported rules.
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
    condition.original_differential_style = rule_node
        .attribute("dxfId")
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|index| differential_styles.get(*index).is_some())
        .map(|index| (index, condition.style.clone()));

    let formulas: Vec<&str> = rule_node
        .children()
        .filter(|node| node.is_element() && node.has_tag_name("formula"))
        .filter_map(|node| node.text())
        .collect();

    match condition.condition_type {
        FormatConditionType::Expression => {
            condition.formula1 = normalize_formula(formulas.first().copied());
            // Keep Excel's specialized expression types until their formula is edited.
            condition.original_expression_type = match rule_node.attribute("type") {
                Some("containsBlanks") => Some("containsBlanks"),
                Some("notContainsBlanks") => Some("notContainsBlanks"),
                Some("containsErrors") => Some("containsErrors"),
                Some("notContainsErrors") => Some("notContainsErrors"),
                _ => None,
            };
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
            // The first sqref range need not start at the cell Excel used in
            // SEARCH. Keep that formula until the text, type or anchor changes.
            if let Some(&original) = formulas.first() {
                // Without a text attribute the formula is the only criterion.
                let baseline = condition.formula1.as_deref().map(|text| {
                    build_text_rule_formula(
                        condition.condition_type.clone(),
                        text,
                        &get_anchor_cell_reference(formatting),
                    )
                });
                if baseline.as_deref() != Some(original) {
                    condition.original_text_formula = Some((baseline, original.to_string()));
                }
            }
        }
        FormatConditionType::TimePeriod => {
            condition.time_period = normalize_text(rule_node.attribute("timePeriod"));
            condition.formula1 = normalize_formula(formulas.first().copied());
        }
        FormatConditionType::Top10 | FormatConditionType::Bottom10 => {
            condition.original_fallback_formula = normalize_formula(formulas.first().copied());
            condition.top = matches!(condition.condition_type, FormatConditionType::Top10);
            condition.percent = parse_bool_attribute(rule_node.attribute("percent"));
            condition.rank = parse_non_negative_int_attribute(rule_node.attribute("rank"));
        }
        FormatConditionType::AboveAverage | FormatConditionType::BelowAverage => {
            condition.above = matches!(condition.condition_type, FormatConditionType::AboveAverage);
            condition.equal_average = parse_bool_attribute(rule_node.attribute("equalAverage"));
            condition.standard_deviation =
                parse_non_negative_int_attribute(rule_node.attribute("stdDev"));
        }
        FormatConditionType::ColorScale => {
            load_color_scale(&mut condition, rule_node)?;
        }
        FormatConditionType::DataBar => {
            load_data_bar(&mut condition, rule_node)?;
        }
        FormatConditionType::IconSet => {
            load_icon_set(&mut condition, rule_node)?;
        }
        FormatConditionType::DuplicateValues | FormatConditionType::UniqueValues => {
            condition.original_fallback_formula = normalize_formula(formulas.first().copied());
            condition.duplicate = matches!(
                condition.condition_type,
                FormatConditionType::DuplicateValues
            );
        }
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
        Some(
            "expression" | "containsblanks" | "notcontainsblanks" | "containserrors"
            | "notcontainserrors",
        ) => Some(FormatConditionType::Expression),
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

fn load_color_scale(
    condition: &mut FormatConditionModel,
    rule_node: roxmltree::Node<'_, '_>,
) -> Result<(), CellsError> {
    let Some(color_scale_node) = rule_node
        .children()
        .find(|node| node.is_element() && node.has_tag_name("colorScale"))
    else {
        return Ok(());
    };

    condition.original_color_scale_xml = Some(namespaced_xml_fragment(
        rule_node.document().input_text(),
        color_scale_node,
    )?);
    let cfvo_count = color_scale_node
        .children()
        .filter(|node| node.is_element() && node.has_tag_name("cfvo"))
        .count();
    condition.color_scale_count = if cfvo_count >= 3 { 3 } else { 2 };

    // Theme and indexed colors still occupy their own positions in the scale.
    let mut colors = color_scale_node
        .children()
        .filter(|node| node.is_element() && node.has_tag_name("color"))
        .map(read_rgb_color);
    condition.min_color = colors.next().flatten();
    if condition.color_scale_count == 3 {
        condition.mid_color = colors.next().flatten();
    }
    condition.max_color = colors.next().flatten();
    Ok(())
}

fn load_data_bar(
    condition: &mut FormatConditionModel,
    rule_node: roxmltree::Node<'_, '_>,
) -> Result<(), CellsError> {
    let Some(data_bar_node) = rule_node
        .children()
        .find(|node| node.is_element() && node.has_tag_name("dataBar"))
    else {
        return Ok(());
    };
    // Preserve formula thresholds, showValue, lengths and theme colors that
    // cannot be represented by the public RGB color property.
    condition.original_data_bar_xml = Some(namespaced_xml_fragment(
        rule_node.document().input_text(),
        data_bar_node,
    )?);
    if let Some(color_node) = data_bar_node
        .children()
        .find(|node| node.is_element() && node.has_tag_name("color"))
    {
        condition.bar_color = read_rgb_color(color_node);
    }
    Ok(())
}

fn load_icon_set(
    condition: &mut FormatConditionModel,
    rule_node: roxmltree::Node<'_, '_>,
) -> Result<(), CellsError> {
    let Some(icon_set_node) = rule_node
        .children()
        .find(|node| node.is_element() && node.has_tag_name("iconSet"))
    else {
        return Ok(());
    };
    condition.original_icon_set_xml = Some(namespaced_xml_fragment(
        rule_node.document().input_text(),
        icon_set_node,
    )?);
    condition.icon_set_type = normalize_text(icon_set_node.attribute("iconSet"))
        .or_else(|| Some("3TrafficLights1".to_string()));
    condition.reverse_icons = parse_bool_attribute(icon_set_node.attribute("reverse"));
    condition.show_icon_only = icon_set_node.attribute("showValue").is_some()
        && !parse_bool_attribute(icon_set_node.attribute("showValue"));
    Ok(())
}

fn build_color_scale_element(condition: &FormatConditionModel) -> String {
    let min = (condition.min_color.as_deref(), "FFF8696B");
    let mid = (condition.mid_color.as_deref(), "FFFFEB84");
    let max = (condition.max_color.as_deref(), "FF63BE7B");
    let stops: &[_] = if condition.color_scale_count == 3 {
        &[min, mid, max]
    } else {
        &[min, max]
    };
    if let Some(original) = &condition.original_color_scale_xml {
        if let Ok(doc) = roxmltree::Document::parse(original) {
            let colors: Vec<_> = doc
                .root_element()
                .children()
                .filter(|node| node.has_tag_name("color"))
                .collect();
            if colors.len() == stops.len() {
                let mut xml = original.clone();
                // Replace edited RGB stops back to front so the source ranges
                // for earlier stops and all threshold formulas stay intact.
                for (node, &(color, fallback)) in colors.into_iter().zip(stops).rev() {
                    if read_rgb_color(node).as_deref() != color {
                        xml.replace_range(node.range(), &build_color_element(color, fallback));
                    }
                }
                return xml;
            }
        }
    }
    let mut xml = String::from(r#"<colorScale><cfvo type="min"/>"#);
    if condition.color_scale_count == 3 {
        xml.push_str(r#"<cfvo type="percentile" val="50"/>"#);
    }
    xml.push_str(r#"<cfvo type="max"/>"#);
    for &(color, fallback) in stops {
        xml.push_str(&build_color_element(color, fallback));
    }
    xml.push_str("</colorScale>");
    xml
}

fn build_data_bar_element(condition: &FormatConditionModel) -> String {
    let color = build_color_element(condition.bar_color.as_deref(), "FF638EC6");
    if let Some(original) = &condition.original_data_bar_xml {
        let mut xml = original.clone();
        if let Ok(doc) = roxmltree::Document::parse(original) {
            if let Some(node) = doc
                .root_element()
                .children()
                .find(|n| n.has_tag_name("color"))
            {
                if read_rgb_color(node) != condition.bar_color {
                    xml.replace_range(node.range(), &color);
                }
            }
        }
        return xml;
    }
    format!(r#"<dataBar><cfvo type="min"/><cfvo type="max"/>{color}</dataBar>"#)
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
    let icon_count = get_icon_count(icon_set_type);
    if let Some(original) = &condition.original_icon_set_xml {
        if let Ok(doc) = roxmltree::Document::parse(original) {
            let root = doc.root_element();
            let original_type = root.attribute("iconSet").unwrap_or("3TrafficLights1");
            let icon_only = root.attribute("showValue").is_some()
                && !parse_bool_attribute(root.attribute("showValue"));
            if original_type == icon_set_type
                && parse_bool_attribute(root.attribute("reverse")) == condition.reverse_icons
                && icon_only == condition.show_icon_only
            {
                return original.clone();
            }
            // Display-only edits do not change the numeric or formula cutoffs.
            if get_icon_count(original_type) == icon_count {
                if let Some(percent) = root.attribute("percent") {
                    xml.push_str(&format!(r#" percent="{}""#, xml_escape(percent)));
                }
                xml.push('>');
                for node in root.children().filter(|n| n.has_tag_name("cfvo")) {
                    if let Ok(threshold) = namespaced_xml_fragment(original, node) {
                        xml.push_str(&threshold);
                    }
                }
                xml.push_str("</iconSet>");
                return xml;
            }
        }
    }
    xml.push('>');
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
        .filter(|c| (c.pivot || !c.areas.is_empty()) && !c.conditions.is_empty())
        .collect();
    ordered.sort_by(
        |left, right| match (left.areas.first(), right.areas.first()) {
            (Some(a), Some(b)) => FormatConditionCollection::compare_areas(*a, *b).cmp(&0),
            _ => left.areas.is_empty().cmp(&right.areas.is_empty()),
        },
    );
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
        FormatConditionType::Expression => {
            condition.original_expression_type.unwrap_or("expression")
        }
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
    if rgb.len() == 8 { Some(rgb) } else { None }
}

fn parse_bool_attribute(value: Option<&str>) -> bool {
    value
        .map(|value| matches!(value, "1" | "true" | "TRUE"))
        .unwrap_or(false)
}
