use super::*;

pub(crate) fn auto_filter_xml(auto_filter: &AutoFilterData) -> Option<String> {
    if auto_filter.range.is_empty() {
        return None;
    }
    let mut xml = format!(r#"<autoFilter ref="{}">"#, auto_filter.range);
    for column in &auto_filter.filter_columns {
        xml.push_str(&filter_column_xml(column));
    }
    if let Some(sort_state_xml) = sort_state_xml(&auto_filter.sort_state) {
        xml.push_str(&sort_state_xml);
    }
    xml.push_str("</autoFilter>");
    Some(xml)
}

pub(crate) fn apply_auto_filter_from_xml(
    worksheet: &mut Worksheet,
    doc: &roxmltree::Document<'_>,
) -> Result<(), CellsError> {
    let Some(auto_filter_node) = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("autoFilter"))
    else {
        return Ok(());
    };
    worksheet.auto_filter.range = auto_filter_node
        .attribute("ref")
        .unwrap_or_default()
        .to_string();
    worksheet.auto_filter.filter_columns.clear();
    worksheet.auto_filter.sort_state = AutoFilterSortStateData::default();

    for column_node in auto_filter_node
        .children()
        .filter(|n| n.has_tag_name("filterColumn"))
    {
        let column_index = column_node
            .attribute("colId")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        let mut column = FilterColumnData {
            column_index,
            suppress_button: column_node
                .attribute("showButton")
                .is_some_and(|v| v == "0" || v.eq_ignore_ascii_case("false")),
            hidden_button: column_node
                .attribute("hiddenButton")
                .map(|v| matches!(v, "1" | "true" | "TRUE"))
                .unwrap_or(false),
            ..Default::default()
        };

        if let Some(filters_node) = column_node.children().find(|n| n.has_tag_name("filters")) {
            column.calendar_type = filters_node.attribute("calendarType").map(str::to_owned);
            column.include_blanks = filters_node
                .attribute("blank")
                .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
            for filter_node in filters_node.children().filter(|n| n.has_tag_name("filter")) {
                if let Some(value) = filter_node.attribute("val") {
                    column.filters.push(value.to_string());
                }
            }
            // Date groups can coexist with ordinary values and blank cells.
            for item in filters_node
                .children()
                .filter(|n| n.has_tag_name("dateGroupItem"))
            {
                column.date_group_items_xml.push_str("<dateGroupItem");
                for name in [
                    "year",
                    "month",
                    "day",
                    "hour",
                    "minute",
                    "second",
                    "dateTimeGrouping",
                ] {
                    if let Some(value) = item.attribute(name) {
                        column
                            .date_group_items_xml
                            .push_str(&format!(r#" {name}="{}""#, xml_escape(value)));
                    }
                }
                column.date_group_items_xml.push_str("/>");
            }
        }

        if let Some(custom_filters_node) = column_node
            .children()
            .find(|n| n.has_tag_name("customFilters"))
        {
            column.custom_filters_match_all = custom_filters_node
                .attribute("and")
                .map(|v| matches!(v, "1" | "true" | "TRUE"))
                .unwrap_or(false);
            for custom_filter_node in custom_filters_node
                .children()
                .filter(|n| n.has_tag_name("customFilter"))
            {
                column.custom_filters.push(AutoFilterCustomFilterData {
                    operator: parse_operator_or_default(
                        custom_filter_node.attribute("operator").unwrap_or_default(),
                    ),
                    value: custom_filter_node
                        .attribute("val")
                        .unwrap_or_default()
                        .to_string(),
                });
            }
        }

        if let Some(icon) = column_node
            .children()
            .find(|n| n.has_tag_name("iconFilter"))
        {
            if let Some(set) = icon.attribute("iconSet") {
                let id = icon.attribute("iconId").and_then(|v| v.parse().ok());
                column.icon_filter = Some((set.to_owned(), id));
            }
        }

        if let Some(color_filter_node) = column_node
            .children()
            .find(|n| n.has_tag_name("colorFilter"))
        {
            column.color_filter.enabled = true;
            column.color_filter.differential_style_id = color_filter_node
                .attribute("dxfId")
                .and_then(|v| v.parse::<u32>().ok());
            column.color_filter.cell_color = color_filter_node
                .attribute("cellColor")
                .map(|v| matches!(v, "1" | "true" | "TRUE"))
                .unwrap_or(true);
        }

        if let Some(dynamic_filter_node) = column_node
            .children()
            .find(|n| n.has_tag_name("dynamicFilter"))
        {
            column.dynamic_filter.enabled = true;
            column.dynamic_filter.filter_type = dynamic_filter_node
                .attribute("type")
                .unwrap_or_default()
                .to_string();
            column.dynamic_filter.value = dynamic_filter_node
                .attribute("val")
                .and_then(|v| v.parse::<f64>().ok());
            column.dynamic_filter.max_value = dynamic_filter_node
                .attribute("maxVal")
                .and_then(|v| v.parse::<f64>().ok());
        }

        if let Some(top10_node) = column_node.children().find(|n| n.has_tag_name("top10")) {
            column.top10.enabled = true;
            column.top10.top = top10_node
                .attribute("top")
                .map(|v| matches!(v, "1" | "true" | "TRUE"))
                .unwrap_or(true);
            column.top10.percent = top10_node
                .attribute("percent")
                .map(|v| matches!(v, "1" | "true" | "TRUE"))
                .unwrap_or(false);
            column.top10.value = top10_node
                .attribute("val")
                .and_then(|v| v.parse::<f64>().ok());
            column.top10.filter_value = top10_node
                .attribute("filterVal")
                .and_then(|v| v.parse::<f64>().ok());
        }

        worksheet.auto_filter.filter_columns.push(column);
    }
    worksheet
        .auto_filter
        .filter_columns
        .sort_by_key(|column| column.column_index);

    if let Some(sort_state_node) = auto_filter_node
        .children()
        .find(|n| n.has_tag_name("sortState"))
    {
        worksheet.auto_filter.sort_state.reference = sort_state_node
            .attribute("ref")
            .unwrap_or_default()
            .to_string();
        worksheet.auto_filter.sort_state.case_sensitive = sort_state_node
            .attribute("caseSensitive")
            .map(|v| matches!(v, "1" | "true" | "TRUE"))
            .unwrap_or(false);
        worksheet.auto_filter.sort_state.sort_method = sort_state_node
            .attribute("sortMethod")
            .unwrap_or_default()
            .to_string();
        for condition_node in sort_state_node
            .children()
            .filter(|n| n.has_tag_name("sortCondition"))
        {
            worksheet
                .auto_filter
                .sort_state
                .sort_conditions
                .push(AutoFilterSortConditionData {
                    reference: condition_node
                        .attribute("ref")
                        .unwrap_or_default()
                        .to_string(),
                    descending: condition_node
                        .attribute("descending")
                        .map(|v| matches!(v, "1" | "true" | "TRUE"))
                        .unwrap_or(false),
                    sort_by: condition_node
                        .attribute("sortBy")
                        .unwrap_or_default()
                        .to_string(),
                    custom_list: condition_node
                        .attribute("customList")
                        .unwrap_or_default()
                        .to_string(),
                    differential_style_id: condition_node
                        .attribute("dxfId")
                        .and_then(|v| v.parse::<u32>().ok()),
                    icon_set: condition_node
                        .attribute("iconSet")
                        .unwrap_or_default()
                        .to_string(),
                    icon_id: condition_node
                        .attribute("iconId")
                        .and_then(|v| v.parse::<u32>().ok()),
                });
        }
    }

    Ok(())
}

fn filter_column_xml(column: &FilterColumnData) -> String {
    let mut xml = format!(r#"<filterColumn colId="{}""#, column.column_index);
    if column.hidden_button {
        xml.push_str(r#" hiddenButton="1""#);
    }
    if column.suppress_button {
        xml.push_str(r#" showButton="0""#);
    }
    xml.push('>');

    if !column.filters.is_empty()
        || column.include_blanks
        || !column.date_group_items_xml.is_empty()
    {
        xml.push_str("<filters");
        if column.include_blanks {
            xml.push_str(r#" blank="1""#);
        }
        if let Some(calendar) = &column.calendar_type {
            xml.push_str(&format!(r#" calendarType="{}""#, xml_escape(calendar)));
        }
        xml.push('>');
        for value in &column.filters {
            xml.push_str(&format!(r#"<filter val="{}"/>"#, xml_escape(value)));
        }
        xml.push_str(&column.date_group_items_xml);
        xml.push_str("</filters>");
    }

    if !column.custom_filters.is_empty() {
        xml.push_str("<customFilters");
        if column.custom_filters_match_all {
            xml.push_str(r#" and="1""#);
        }
        xml.push('>');
        for filter in &column.custom_filters {
            xml.push_str("<customFilter");
            if let Some(operator_name) = to_operator_name(filter.operator.clone()) {
                xml.push_str(&format!(r#" operator="{}""#, operator_name));
            }
            xml.push_str(&format!(r#" val="{}"/>"#, xml_escape(&filter.value)));
        }
        xml.push_str("</customFilters>");
    }

    if let Some((icon_set, id)) = &column.icon_filter {
        xml.push_str(&format!(
            r#"<iconFilter iconSet="{}""#,
            xml_escape(icon_set)
        ));
        if let Some(id) = id {
            xml.push_str(&format!(r#" iconId="{id}""#));
        }
        xml.push_str("/>");
    }

    if column.color_filter.enabled {
        xml.push_str("<colorFilter");
        if let Some(id) = column.color_filter.differential_style_id {
            xml.push_str(&format!(r#" dxfId="{id}""#));
        }
        // Excel defaults to fill color, so font color requires an explicit zero.
        xml.push_str(if column.color_filter.cell_color {
            r#" cellColor="1""#
        } else {
            r#" cellColor="0""#
        });
        xml.push_str("/>");
    }

    if column.dynamic_filter.enabled {
        xml.push_str("<dynamicFilter");
        if !column.dynamic_filter.filter_type.is_empty() {
            xml.push_str(&format!(
                r#" type="{}""#,
                xml_escape(&column.dynamic_filter.filter_type)
            ));
        }
        if let Some(value) = column.dynamic_filter.value {
            xml.push_str(&format!(r#" val="{value}""#));
        }
        if let Some(value) = column.dynamic_filter.max_value {
            xml.push_str(&format!(r#" maxVal="{value}""#));
        }
        xml.push_str("/>");
    }

    if column.top10.enabled {
        xml.push_str("<top10");
        if !column.top10.top {
            xml.push_str(r#" top="0""#);
        }
        if column.top10.percent {
            xml.push_str(r#" percent="1""#);
        }
        if let Some(value) = column.top10.value {
            xml.push_str(&format!(r#" val="{value}""#));
        }
        if let Some(value) = column.top10.filter_value {
            xml.push_str(&format!(r#" filterVal="{value}""#));
        }
        xml.push_str("/>");
    }

    xml.push_str("</filterColumn>");
    xml
}

fn sort_state_xml(sort_state: &AutoFilterSortStateData) -> Option<String> {
    if sort_state.reference.is_empty() && sort_state.sort_conditions.is_empty() {
        return None;
    }
    let mut xml = String::from("<sortState");
    if !sort_state.reference.is_empty() {
        xml.push_str(&format!(r#" ref="{}""#, sort_state.reference));
    }
    if sort_state.case_sensitive {
        xml.push_str(r#" caseSensitive="1""#);
    }
    if !sort_state.sort_method.is_empty() {
        xml.push_str(&format!(
            r#" sortMethod="{}""#,
            xml_escape(&sort_state.sort_method)
        ));
    }
    xml.push('>');
    for condition in &sort_state.sort_conditions {
        xml.push_str("<sortCondition");
        xml.push_str(&format!(r#" ref="{}""#, condition.reference));
        if condition.descending {
            xml.push_str(r#" descending="1""#);
        }
        if !condition.sort_by.is_empty() {
            xml.push_str(&format!(r#" sortBy="{}""#, xml_escape(&condition.sort_by)));
        }
        if !condition.custom_list.is_empty() {
            xml.push_str(&format!(
                r#" customList="{}""#,
                xml_escape(&condition.custom_list)
            ));
        }
        if let Some(id) = condition.differential_style_id {
            xml.push_str(&format!(r#" dxfId="{id}""#));
        }
        if !condition.icon_set.is_empty() {
            xml.push_str(&format!(
                r#" iconSet="{}""#,
                xml_escape(&condition.icon_set)
            ));
        }
        if let Some(id) = condition.icon_id {
            xml.push_str(&format!(r#" iconId="{id}""#));
        }
        xml.push_str("/>");
    }
    xml.push_str("</sortState>");
    Some(xml)
}
