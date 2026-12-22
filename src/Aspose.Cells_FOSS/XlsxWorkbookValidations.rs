use super::*;

const X14: &str = "http://schemas.microsoft.com/office/spreadsheetml/2009/9/main";
const XM: &str = "http://schemas.microsoft.com/office/excel/2006/main";

pub(crate) fn data_validations_xml(worksheet: &Worksheet, is_x14: bool) -> Option<String> {
    let ordered = get_ordered_validations(&worksheet.validations, is_x14);
    if ordered.is_empty() {
        return None;
    }

    let count = ordered.len();
    let prefix = if is_x14 { "x14:" } else { "" };
    let mut body = String::new();
    if is_x14 {
        body.push_str(&format!(
            r#"<ext uri="{{CCE6A557-97BC-4b89-ADB6-D9C93CAAB3DF}}" xmlns:x14="{X14}" xmlns:xm="{XM}">"#
        ));
    }
    let attrs = if is_x14 {
        &worksheet.extended_validation_attributes
    } else {
        &worksheet.validation_attributes
    };
    body.push_str(&format!(
        r#"<{prefix}dataValidations count="{count}"{attrs}>"#
    ));

    for validation in ordered {
        let sqref = build_sqref(&validation.areas);
        body.push_str(&format!("<{prefix}dataValidation"));
        if !is_x14 {
            body.push_str(&format!(r#" sqref="{sqref}""#));
        }

        if validation.is_checkbox {
            body.push_str(r#" type="checkbox""#);
        } else if let Some(type_name) = to_validation_type_name(&validation.validation_type) {
            body.push_str(&format!(r#" type="{type_name}""#));
        }
        if let Some(operator_name) = to_operator_name(&validation.operator) {
            body.push_str(&format!(r#" operator="{operator_name}""#));
        }
        if validation.alert_style != ValidationAlertType::Stop {
            body.push_str(&format!(
                r#" errorStyle="{}""#,
                to_alert_style_name(&validation.alert_style)
            ));
        }
        if let Some(mode) = &validation.ime_mode {
            body.push_str(&format!(r#" imeMode="{}""#, xml_escape(mode)));
        }
        if validation.ignore_blank {
            body.push_str(r#" allowBlank="1""#);
        }
        if !validation.in_cell_drop_down {
            body.push_str(r#" showDropDown="1""#);
        }
        if validation.show_input {
            body.push_str(r#" showInputMessage="1""#);
        }
        if validation.show_error {
            body.push_str(r#" showErrorMessage="1""#);
        }
        if let Some(value) = &validation.error_title {
            body.push_str(&format!(r#" errorTitle="{}""#, xml_escape(value)));
        }
        if let Some(value) = &validation.error_message {
            body.push_str(&format!(r#" error="{}""#, xml_escape(value)));
        }
        if let Some(value) = &validation.input_title {
            body.push_str(&format!(r#" promptTitle="{}""#, xml_escape(value)));
        }
        if let Some(value) = &validation.input_message {
            body.push_str(&format!(r#" prompt="{}""#, xml_escape(value)));
        }
        body.push('>');
        for (tag, formula) in [
            ("formula1", &validation.formula1),
            ("formula2", &validation.formula2),
        ] {
            if tag == "formula1" {
                if let Some(alternate) = &validation.alternate_list_xml {
                    body.push_str(alternate);
                    continue;
                }
            }
            if let Some(value) = formula {
                body.push_str(&format!("<{prefix}{tag}>"));
                if is_x14 {
                    body.push_str(&format!("<xm:f>{}</xm:f>", xml_escape(value)));
                } else {
                    body.push_str(&xml_escape(value));
                }
                body.push_str(&format!("</{prefix}{tag}>"));
            }
        }
        if is_x14 {
            body.push_str(&format!("<xm:sqref>{sqref}</xm:sqref>"));
        }
        body.push_str(&format!("</{prefix}dataValidation>"));
    }

    body.push_str(&format!("</{prefix}dataValidations>"));
    if is_x14 {
        body.push_str("</ext>");
    }
    Some(body)
}

pub(crate) fn apply_validations_from_xml(
    worksheet: &mut Worksheet,
    doc: &roxmltree::Document<'_>,
) -> Result<(), CellsError> {
    worksheet.validations.clear();
    let attributes = |node: roxmltree::Node<'_, '_>| {
        let mut attrs = String::new();
        for name in ["disablePrompts", "xWindow", "yWindow"] {
            if let Some(value) = node.attribute(name) {
                attrs.push_str(&format!(r#" {name}="{}""#, xml_escape(value)));
            }
        }
        attrs
    };
    worksheet.validation_attributes = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("dataValidations"))
        .map(attributes)
        .unwrap_or_default();
    worksheet.extended_validation_attributes = doc
        .descendants()
        .find(|n| n.has_tag_name((X14, "dataValidations")))
        .map(attributes)
        .unwrap_or_default();

    for validation_node in doc
        .descendants()
        .filter(|n| n.has_tag_name("dataValidation"))
    {
        let is_x14 = validation_node.tag_name().namespace() == Some(X14);
        let sqref = if is_x14 {
            validation_node
                .children()
                .find(|n| n.has_tag_name((XM, "sqref")))
                .and_then(|n| n.text())
        } else {
            validation_node.attribute("sqref")
        }
        .unwrap_or_default();
        let areas = parse_sqref(sqref)?;
        if areas.is_empty() {
            continue;
        }

        // x12ac:list preserves quoted commas that are ambiguous in Excel's
        // legacy formula1. Expose the fallback and retain both until edited.
        let alternate = validation_node.children().find(|n| {
            n.has_tag_name("AlternateContent")
                && n.descendants().any(|child| {
                    child.has_tag_name((
                        "http://schemas.microsoft.com/office/spreadsheetml/2011/1/ac",
                        "list",
                    ))
                })
        });
        let formula = |tag: &str| {
            let node = validation_node
                .children()
                .find(|n| n.has_tag_name(tag))
                .or_else(|| alternate?.descendants().find(|n| n.has_tag_name(tag)))?;
            let text = if is_x14 {
                node.children().find(|n| n.has_tag_name((XM, "f")))?.text()
            } else {
                node.text()
            };
            text.and_then(normalize_formula_text)
        };

        worksheet.validations.push(ValidationModel {
            is_x14,
            is_checkbox: validation_node.attribute("type") == Some("checkbox"),
            ime_mode: validation_node.attribute("imeMode").map(str::to_owned),
            alternate_list_xml: alternate
                .map(|node| {
                    xlsx_workbook_serializer::namespaced_xml_fragment(doc.input_text(), node)
                })
                .transpose()?,
            areas,
            validation_type: parse_validation_type(validation_node.attribute("type")),
            alert_style: parse_alert_style(validation_node.attribute("errorStyle")),
            operator: parse_operator_type(validation_node.attribute("operator")),
            formula1: formula("formula1"),
            formula2: formula("formula2"),
            ignore_blank: validation_node
                .attribute("allowBlank")
                .is_some_and(|v| matches!(v, "1" | "true" | "TRUE")),
            in_cell_drop_down: !validation_node
                .attribute("showDropDown")
                .is_some_and(|v| matches!(v, "1" | "true" | "TRUE")),
            input_title: validation_node
                .attribute("promptTitle")
                .and_then(normalize_text),
            input_message: validation_node.attribute("prompt").and_then(normalize_text),
            error_title: validation_node
                .attribute("errorTitle")
                .and_then(normalize_text),
            error_message: validation_node.attribute("error").and_then(normalize_text),
            show_input: validation_node
                .attribute("showInputMessage")
                .is_some_and(|v| matches!(v, "1" | "true" | "TRUE")),
            show_error: validation_node
                .attribute("showErrorMessage")
                .is_some_and(|v| matches!(v, "1" | "true" | "TRUE")),
        });
    }

    Ok(())
}

fn parse_sqref(value: &str) -> Result<Vec<CellArea>, CellsError> {
    if value.trim().is_empty() {
        return Ok(Vec::new());
    }

    let mut areas = Vec::new();
    for token in value.split_whitespace() {
        // Excel can leave a deleted target in a validation's sqref. Keep
        // the remaining ranges, and omit the rule if no target survives.
        if token == "#REF!" {
            continue;
        }
        areas.push(parse_area_reference(token)?);
    }
    ValidationCollection::sort_areas(&mut areas);
    Ok(areas)
}

fn parse_area_reference(value: &str) -> Result<CellArea, CellsError> {
    let parts: Vec<&str> = value.split(':').collect();
    let first = parse_cell_ref_a1(parts[0])?;
    if parts.len() == 1 {
        return CellArea::create_cell_area(
            first.row as i32,
            first.column as i32,
            first.row as i32,
            first.column as i32,
        );
    }
    if parts.len() != 2 {
        return Err(CellsError::InvalidCellReference(value.to_string()));
    }
    let last = parse_cell_ref_a1(parts[1])?;
    CellArea::create_cell_area(
        first.row.min(last.row) as i32,
        first.column.min(last.column) as i32,
        first.row.max(last.row) as i32,
        first.column.max(last.column) as i32,
    )
}

fn get_ordered_validations(validations: &[ValidationModel], is_x14: bool) -> Vec<ValidationModel> {
    let mut ordered = validations
        .iter()
        .filter(|validation| validation.is_x14 == is_x14 && !validation.areas.is_empty())
        .cloned()
        .collect::<Vec<_>>();
    for validation in &mut ordered {
        ValidationCollection::sort_areas(&mut validation.areas);
    }
    ordered.sort_by(|left, right| match compare_validations(left, right) {
        value if value < 0 => std::cmp::Ordering::Less,
        value if value > 0 => std::cmp::Ordering::Greater,
        _ => std::cmp::Ordering::Equal,
    });
    ordered
}

fn compare_validations(left: &ValidationModel, right: &ValidationModel) -> i32 {
    ValidationCollection::compare_areas(left.areas[0], right.areas[0])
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

fn parse_validation_type(text: Option<&str>) -> ValidationType {
    match normalize_token(text).as_deref() {
        Some("whole") => ValidationType::WholeNumber,
        Some("decimal") => ValidationType::Decimal,
        Some("list") => ValidationType::List,
        Some("date") => ValidationType::Date,
        Some("time") => ValidationType::Time,
        Some("textlength") => ValidationType::TextLength,
        Some("custom") => ValidationType::Custom,
        _ => ValidationType::AnyValue,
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

fn parse_alert_style(text: Option<&str>) -> ValidationAlertType {
    match normalize_token(text).as_deref() {
        Some("warning") => ValidationAlertType::Warning,
        Some("information") => ValidationAlertType::Information,
        _ => ValidationAlertType::Stop,
    }
}

fn normalize_token(value: Option<&str>) -> Option<String> {
    value.map(|token| token.trim().to_ascii_lowercase())
}

fn normalize_formula_text(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.trim_start_matches('=').to_string())
    }
}

fn normalize_text(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn to_validation_type_name(validation_type: &ValidationType) -> Option<&'static str> {
    match validation_type {
        ValidationType::WholeNumber => Some("whole"),
        ValidationType::Decimal => Some("decimal"),
        ValidationType::List => Some("list"),
        ValidationType::Date => Some("date"),
        ValidationType::Time => Some("time"),
        ValidationType::TextLength => Some("textLength"),
        ValidationType::Custom => Some("custom"),
        ValidationType::AnyValue => None,
    }
}

fn to_operator_name(operator: &OperatorType) -> Option<&'static str> {
    match operator {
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

fn to_alert_style_name(alert_style: &ValidationAlertType) -> &'static str {
    match alert_style {
        ValidationAlertType::Stop => "stop",
        ValidationAlertType::Warning => "warning",
        ValidationAlertType::Information => "information",
    }
}
