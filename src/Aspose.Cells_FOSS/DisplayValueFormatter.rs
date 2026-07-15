use super::*;
use chrono::{Datelike, Timelike};

pub(crate) fn display_string_for_cell(
    value: Option<&CellValue>,
    formula_cached_value: Option<&CellValue>,
    style: Option<&CellStyle>,
    culture: &str,
) -> String {
    match value {
        Some(CellValue::Formula(_)) => {
            if let Some(cached) = formula_cached_value {
                format_cell_value(cached, style, culture)
            } else {
                String::new()
            }
        }
        Some(value) => format_cell_value(value, style, culture),
        None => String::new(),
    }
}

fn format_cell_value(value: &CellValue, style: Option<&CellStyle>, culture: &str) -> String {
    let format_code = style
        .and_then(|style| style.get_number_format())
        .unwrap_or("General")
        .trim()
        .to_string();
    let (format_code, resolved_culture) = apply_locale_directives(&format_code, culture);
    let section = select_format_section(&format_code, value);
    match value {
        CellValue::String(text) => format_text_value(text, &section),
        CellValue::Formula(text) => text.clone(),
        CellValue::Error(text) => text.clone(),
        CellValue::Bool(value) => {
            if section.eq_ignore_ascii_case("General") || section.is_empty() {
                if *value { "TRUE" } else { "FALSE" }.to_string()
            } else {
                format_text_value(if *value { "TRUE" } else { "FALSE" }, &section)
            }
        }
        CellValue::Number(number) => format_number_value(*number, &section, &resolved_culture),
        CellValue::DateTime(value) => format_datetime_value(*value, &section, &resolved_culture),
        CellValue::Empty => String::new(),
    }
}

fn select_format_section(format_code: &str, value: &CellValue) -> String {
    let sections = parse_format_sections(format_code);
    if sections.is_empty() {
        return "General".to_string();
    }

    match value {
        CellValue::String(_) => select_text_section(&sections)
            .map(|section| section.raw.clone())
            .unwrap_or_else(|| sections[0].raw.clone()),
        CellValue::Number(number) => select_numeric_section(&sections, *number)
            .map(|section| section.raw.clone())
            .unwrap_or_else(|| "General".to_string()),
        CellValue::DateTime(_) => select_date_time_section(&sections)
            .map(|section| section.raw.clone())
            .unwrap_or_else(|| sections[0].raw.clone()),
        _ => sections[0].raw.clone(),
    }
}

#[derive(Clone, Debug)]
struct FormatSection {
    raw: String,
    condition_operator: Option<String>,
    condition_value: Option<f64>,
}

fn parse_format_sections(format_code: &str) -> Vec<FormatSection> {
    split_format_sections(format_code)
        .into_iter()
        .map(|raw| {
            let (condition_operator, condition_value) =
                try_parse_section_condition(&raw).unwrap_or((String::new(), 0.0));
            let has_condition = !condition_operator.is_empty();
            FormatSection {
                raw,
                condition_operator: if has_condition {
                    Some(condition_operator)
                } else {
                    None
                },
                condition_value: if has_condition {
                    Some(condition_value)
                } else {
                    None
                },
            }
        })
        .collect()
}

fn split_format_sections(format_code: &str) -> Vec<String> {
    let mut sections = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let chars = format_code.chars().collect::<Vec<_>>();
    let mut i = 0usize;
    while i < chars.len() {
        match chars[i] {
            '"' => {
                in_quotes = !in_quotes;
                current.push(chars[i]);
            }
            '\\' if !in_quotes && i + 1 < chars.len() => {
                current.push(chars[i]);
                i += 1;
                current.push(chars[i]);
            }
            ';' if !in_quotes => {
                sections.push(current.trim().to_string());
                current.clear();
            }
            _ => current.push(chars[i]),
        }
        i += 1;
    }
    if !current.is_empty() || sections.is_empty() {
        sections.push(current.trim().to_string());
    }
    sections
}

fn try_parse_section_condition(section: &str) -> Option<(String, f64)> {
    let chars = section.chars().collect::<Vec<_>>();
    let mut in_quotes = false;
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '"' {
            in_quotes = !in_quotes;
            i += 1;
            continue;
        }
        if !in_quotes && chars[i] == '[' {
            let mut token = String::new();
            i += 1;
            while i < chars.len() && chars[i] != ']' {
                token.push(chars[i]);
                i += 1;
            }
            if let Some(parsed) = try_parse_condition_token(token.trim()) {
                return Some(parsed);
            }
        }
        i += 1;
    }
    None
}

fn try_parse_condition_token(token: &str) -> Option<(String, f64)> {
    for operator in [">=", "<=", "<>", ">", "<", "="] {
        if let Some(number_part) = token.strip_prefix(operator) {
            if let Ok(value) = number_part.trim().parse::<f64>() {
                return Some((operator.to_string(), value));
            }
        }
    }
    None
}

fn select_numeric_section(
    sections: &[FormatSection],
    numeric_value: f64,
) -> Option<&FormatSection> {
    let numeric_section_count = sections.len().min(3);
    if numeric_section_count == 0 {
        return None;
    }

    let mut has_condition = false;
    let mut fallback_section = None;
    for section in sections.iter().take(numeric_section_count) {
        if let (Some(operator), Some(condition_value)) = (
            section.condition_operator.as_deref(),
            section.condition_value,
        ) {
            has_condition = true;
            if evaluate_condition(operator, numeric_value, condition_value) {
                return Some(section);
            }
        } else if fallback_section.is_none() {
            fallback_section = Some(section);
        }
    }

    if has_condition {
        return fallback_section;
    }

    match numeric_section_count {
        1 => Some(&sections[0]),
        2 => {
            if numeric_value < 0.0 {
                Some(&sections[1])
            } else {
                Some(&sections[0])
            }
        }
        _ => {
            if numeric_value > 0.0 {
                Some(&sections[0])
            } else if numeric_value < 0.0 {
                Some(&sections[1])
            } else {
                Some(&sections[2])
            }
        }
    }
}

fn evaluate_condition(operator: &str, numeric_value: f64, condition_value: f64) -> bool {
    match operator {
        ">" => numeric_value > condition_value,
        ">=" => numeric_value >= condition_value,
        "<" => numeric_value < condition_value,
        "<=" => numeric_value <= condition_value,
        "=" => (numeric_value - condition_value).abs() < 1e-12,
        "<>" => (numeric_value - condition_value).abs() >= 1e-12,
        _ => false,
    }
}

fn select_text_section(sections: &[FormatSection]) -> Option<&FormatSection> {
    if sections.len() >= 4 {
        return Some(&sections[3]);
    }

    sections
        .iter()
        .find(|section| strip_directive_brackets(&section.raw, false).contains('@'))
}

fn select_date_time_section(sections: &[FormatSection]) -> Option<&FormatSection> {
    let date_section_count = sections.len().min(3);
    if date_section_count == 0 {
        return None;
    }

    sections
        .iter()
        .take(date_section_count)
        .find(|section| section_contains_datetime_placeholder(&section.raw))
        .or_else(|| sections.first())
}

fn section_contains_datetime_placeholder(section: &str) -> bool {
    let stripped = strip_directive_brackets(section, true);
    let chars = stripped.chars().collect::<Vec<_>>();
    let mut in_quotes = false;
    let mut i = 0usize;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' {
            in_quotes = !in_quotes;
            i += 1;
            continue;
        }
        if in_quotes {
            i += 1;
            continue;
        }
        if ch == '\\' || ch == '_' || ch == '*' {
            i += 2.min(chars.len().saturating_sub(i));
            continue;
        }

        let rest = chars[i..].iter().collect::<String>();
        if starts_with_ignore_case(&rest, "AM/PM") || starts_with_ignore_case(&rest, "A/P") {
            return true;
        }
        if ch == '[' {
            let mut token = String::new();
            i += 1;
            while i < chars.len() && chars[i] != ']' {
                token.push(chars[i]);
                i += 1;
            }
            if is_elapsed_token(&token) {
                return true;
            }
            i += 1;
            continue;
        }
        if matches!(ch, 'y' | 'Y' | 'd' | 'D' | 'h' | 'H' | 's' | 'S') {
            return true;
        }
        if matches!(ch, 'm' | 'M') && is_date_time_minute_or_month_context(&chars, i) {
            return true;
        }
        i += 1;
    }

    false
}

fn is_date_time_minute_or_month_context(chars: &[char], index: usize) -> bool {
    let previous = find_neighbor_token(chars, index as isize - 1, -1);
    let next = find_neighbor_token(chars, index as isize + 1, 1);
    previous == ':'
        || next == ':'
        || matches!(previous, 'y' | 'Y' | 'd' | 'D' | 'h' | 'H' | 's' | 'S')
        || matches!(next, 'y' | 'Y' | 'd' | 'D' | 'h' | 'H' | 's' | 'S')
}

fn format_text_value(text: &str, format_code: &str) -> String {
    if format_code.is_empty() || format_code.eq_ignore_ascii_case("General") {
        return text.to_string();
    }
    let pattern = strip_directive_brackets(format_code, false);
    if pattern.contains('@') {
        let formatted = expand_section_pattern(&pattern, text, true);
        if !formatted.is_empty() {
            return formatted;
        }
    }
    text.to_string()
}

fn format_number_value(number: f64, format_code: &str, culture: &str) -> String {
    if format_code.is_empty() || format_code.eq_ignore_ascii_case("General") {
        return trim_numeric(number);
    }

    if let Some(fraction) = try_format_fraction(number, format_code) {
        return fraction;
    }

    let normalized_format = strip_condition_brackets(format_code);
    let display_format = strip_directive_brackets(&normalized_format, false);
    let sanitized_section = sanitize_numeric_section(&normalized_format);
    let dbnum_style = parse_dbnum_style(&normalized_format);
    if !contains_numeric_placeholder(&sanitized_section) {
        let literal = expand_section_pattern(&display_format, "", false);
        if !literal.trim().is_empty() {
            return literal;
        }
    }
    let mut value = number;
    let mut suffix = String::new();
    let literal_prefix = quoted_literal_prefix(&display_format);
    let literal_suffix = quoted_literal_suffix(&display_format);
    let code = sanitized_section;
    let use_absolute_value = number < 0.0 && !code.contains('-');
    if use_absolute_value {
        value = value.abs();
    }
    if code.contains('%') {
        value *= 100.0;
        suffix.push('%');
    }
    if contains_scientific_notation_placeholder(&code) {
        let decimals = decimal_places(&code);
        let exponent_digits = code
            .split(['E', 'e'])
            .nth(1)
            .map(|part| part.chars().filter(|ch| *ch == '0').count())
            .unwrap_or(2)
            .max(2);
        let sign = if value < 0.0 { "-" } else { "" };
        let scientific = format!("{sign}{:.*E}", decimals, value.abs());
        let mut parts = scientific.split('E');
        let mantissa = parts.next().unwrap_or_default();
        let exponent = parts.next().unwrap_or_default();
        let exponent_value = exponent.parse::<i32>().unwrap_or_default();
        let exponent_sign = if exponent_value < 0 { '-' } else { '+' };
        let exponent_abs = exponent_value.abs();
        let localized_mantissa = localize_numeric_text(mantissa, culture);
        return format!(
            "{literal_prefix}{localized_mantissa}E{exponent_sign}{exponent_abs:0width$}{suffix}{literal_suffix}",
            width = exponent_digits
        );
    }

    let decimals = decimal_places(&code);
    let mut result = if code.contains("#,##0") {
        add_group_separators(&format!("{:.*}", decimals, value.abs()))
    } else {
        format!("{:.*}", decimals, value.abs())
    };

    if decimals == 0 {
        result = result.split('.').next().unwrap_or(&result).to_string();
    }

    if code.contains('(') && code.contains(')') && number < 0.0 {
        result = format!("({result})");
    } else if number < 0.0 && !use_absolute_value {
        result = format!("-{result}");
    }

    result = localize_numeric_text(&result, culture);
    if let Some(style) = dbnum_style {
        result = apply_dbnum_format(&result, culture, style);
    }
    format!("{literal_prefix}{result}{suffix}{literal_suffix}")
}

fn contains_scientific_notation_placeholder(format_code: &str) -> bool {
    let chars: Vec<char> = format_code.chars().collect();
    for index in 0..chars.len() {
        let current = chars[index];
        if current != 'E' && current != 'e' {
            continue;
        }

        let has_numeric_before = chars[..index]
            .iter()
            .rev()
            .any(|ch| matches!(ch, '0' | '#'));
        let has_numeric_after = chars[index + 1..].iter().any(|ch| matches!(ch, '0' | '#'));

        if has_numeric_before && has_numeric_after {
            return true;
        }
    }
    false
}

fn decimal_places(format_code: &str) -> usize {
    if let Some((_, rest)) = format_code.split_once('.') {
        rest.chars()
            .take_while(|ch| matches!(ch, '0' | '#'))
            .count()
    } else {
        0
    }
}

fn format_datetime_value(value: chrono::DateTime<Utc>, format_code: &str, culture: &str) -> String {
    if format_code.is_empty() || format_code.eq_ignore_ascii_case("General") {
        if value.hour() == 0 && value.minute() == 0 && value.second() == 0 {
            return format!("{}-{:02}-{:02}", value.year(), value.month(), value.day());
        }
        return format!(
            "{}-{:02}-{:02} {:02}:{:02}:{:02}",
            value.year(),
            value.month(),
            value.day(),
            value.hour(),
            value.minute(),
            value.second()
        );
    }

    if contains_elapsed_time_token(format_code) {
        return format_elapsed_time_value(value.time(), format_code, culture);
    }

    let dbnum_style = parse_dbnum_style(format_code);
    let display_format = strip_directive_brackets(format_code, true);
    let mut output = String::new();
    let chars = display_format.chars().collect::<Vec<_>>();
    let mut i = 0usize;
    let has_am_pm = display_format.contains("AM/PM")
        || display_format.contains("am/pm")
        || display_format.contains("A/P")
        || display_format.contains("a/p");
    while i < chars.len() {
        let rest = chars[i..].iter().collect::<String>();
        if starts_with_ignore_case(&rest, "AM/PM") {
            output.push_str(am_pm_designator(value.hour(), culture, false));
            i += 5;
            continue;
        } else if starts_with_ignore_case(&rest, "A/P") {
            output.push_str(am_pm_designator(value.hour(), culture, true));
            i += 3;
            continue;
        }

        if chars[i] == '"' {
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                output.push(chars[i]);
                i += 1;
            }
            i += 1;
            continue;
        }

        if chars[i] == '\\' {
            if i + 1 < chars.len() {
                output.push(chars[i + 1]);
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }

        if chars[i] == '_' || chars[i] == '*' {
            i += 2.min(chars.len().saturating_sub(i));
            continue;
        }

        if chars[i] == '.' {
            let zero_count = chars[i + 1..].iter().take_while(|ch| **ch == '0').count();
            if zero_count > 0 {
                output.push_str(numeric_separators(culture).0);
                let millis = value.nanosecond() / 1_000_000;
                let fraction = format!("{millis:03}");
                output.push_str(&fraction[..zero_count.min(3)]);
                i += zero_count + 1;
                continue;
            }
        }

        if rest.starts_with("yyyy") {
            output.push_str(&format!("{:04}", value.year()));
            i += 4;
        } else if rest.starts_with("yy") {
            output.push_str(&format!("{:02}", value.year() % 100));
            i += 2;
        } else if rest.starts_with("mmmmm") {
            output.push_str(month_initial(value.month(), culture));
            i += 5;
        } else if rest.starts_with("mmmm") {
            output.push_str(month_name(value.month(), culture, false));
            i += 4;
        } else if rest.starts_with("mmm") {
            output.push_str(month_name(value.month(), culture, true));
            i += 3;
        } else if rest.starts_with("dddd") {
            output.push_str(weekday_name(
                value.weekday().num_days_from_sunday(),
                culture,
                false,
            ));
            i += 4;
        } else if rest.starts_with("ddd") {
            output.push_str(weekday_name(
                value.weekday().num_days_from_sunday(),
                culture,
                true,
            ));
            i += 3;
        } else if rest.starts_with("mm") {
            if is_minute_context(&chars, i, 2) {
                output.push_str(&format!("{:02}", value.minute()));
            } else {
                output.push_str(&format!("{:02}", value.month()));
            }
            i += 2;
        } else if rest.starts_with('m') {
            if is_minute_context(&chars, i, 1) {
                output.push_str(&value.minute().to_string());
            } else {
                output.push_str(&value.month().to_string());
            }
            i += 1;
        } else if rest.starts_with("dd") {
            output.push_str(&format!("{:02}", value.day()));
            i += 2;
        } else if rest.starts_with('d') {
            output.push_str(&value.day().to_string());
            i += 1;
        } else if rest.starts_with("hh") {
            output.push_str(&format!("{:02}", display_hour(value.hour(), has_am_pm)));
            i += 2;
        } else if rest.starts_with('h') {
            output.push_str(&display_hour(value.hour(), has_am_pm).to_string());
            i += 1;
        } else if rest.starts_with("ss") {
            output.push_str(&format!("{:02}", value.second()));
            i += 2;
        } else if rest.starts_with('s') {
            output.push_str(&value.second().to_string());
            i += 1;
        } else {
            output.push(chars[i]);
            i += 1;
        }
    }

    if let Some(style) = dbnum_style {
        apply_dbnum_format(&output, culture, style)
    } else {
        output
    }
}

fn starts_with_ignore_case(text: &str, prefix: &str) -> bool {
    text.get(..prefix.len())
        .is_some_and(|value| value.eq_ignore_ascii_case(prefix))
}

fn display_hour(hour: u32, has_am_pm: bool) -> u32 {
    if !has_am_pm {
        return hour;
    }

    match hour % 12 {
        0 => 12,
        value => value,
    }
}

fn am_pm_designator(hour: u32, culture: &str, abbreviated: bool) -> &'static str {
    match (culture, abbreviated, hour < 12) {
        ("fr-FR", true, true) => "A",
        ("fr-FR", true, false) => "P",
        ("fr-FR", false, true) => "AM",
        ("fr-FR", false, false) => "PM",
        ("de-DE", true, true) => "A",
        ("de-DE", true, false) => "P",
        ("de-DE", false, true) => "AM",
        ("de-DE", false, false) => "PM",
        (_, true, true) => "A",
        (_, true, false) => "P",
        (_, false, true) => "AM",
        (_, false, false) => "PM",
    }
}

fn is_minute_context(chars: &[char], index: usize, count: usize) -> bool {
    let previous = find_neighbor_token(chars, index as isize - 1, -1);
    let next = find_neighbor_token(chars, index as isize + count as isize, 1);
    previous == ':'
        || next == ':'
        || matches!(previous, 'h' | 'H' | 's' | 'S')
        || matches!(next, 'h' | 'H' | 's' | 'S')
}

fn find_neighbor_token(chars: &[char], mut index: isize, direction: isize) -> char {
    let mut in_quotes = false;
    while index >= 0 && (index as usize) < chars.len() {
        let ch = chars[index as usize];
        if ch == '"' {
            in_quotes = !in_quotes;
            index += direction;
            continue;
        }
        if in_quotes || ch.is_whitespace() {
            index += direction;
            continue;
        }
        if ch == '\\' || ch == '_' || ch == '*' {
            index += direction * 2;
            continue;
        }
        return ch;
    }
    '\0'
}

fn trim_numeric(number: f64) -> String {
    let text = number.to_string();
    if let Some(trimmed) = text.strip_suffix(".0") {
        trimmed.to_string()
    } else {
        text
    }
}

fn try_format_fraction(number: f64, format_code: &str) -> Option<String> {
    if !format_code.contains('/') || !(format_code.contains('?') || format_code.contains('#')) {
        return None;
    }

    let slash_index = format_code.find('/')?;
    let denominator_digits = format_code[slash_index + 1..]
        .chars()
        .take_while(|ch| matches!(ch, '#' | '0' | '?'))
        .filter(|ch| matches!(ch, '#' | '0' | '?'))
        .count();
    if denominator_digits == 0 {
        return None;
    }

    let absolute_value = number.abs();
    let mut whole_part = absolute_value.floor() as i64;
    let fractional_part = absolute_value - whole_part as f64;
    if fractional_part < 1e-12 {
        return Some(apply_fraction_sign(number, whole_part.to_string()));
    }

    let max_denominator = 10_i32.pow(denominator_digits as u32) - 1;
    let mut best_numerator = 0_i32;
    let mut best_denominator = 1_i32;
    let mut best_error = f64::MAX;

    for denominator in 1..=max_denominator {
        let mut numerator = (fractional_part * denominator as f64).round() as i32;
        if numerator == 0 {
            continue;
        }
        if numerator > denominator {
            numerator = denominator;
        }

        let candidate = numerator as f64 / denominator as f64;
        let error = (fractional_part - candidate).abs();
        if error < best_error {
            best_error = error;
            best_numerator = numerator;
            best_denominator = denominator;
        }
    }

    if best_numerator == 0 {
        return Some(apply_fraction_sign(number, whole_part.to_string()));
    }

    let divisor = gcd(best_numerator, best_denominator);
    best_numerator /= divisor;
    best_denominator /= divisor;
    if best_numerator == best_denominator {
        whole_part += 1;
        best_numerator = 0;
    }

    let text = if best_numerator == 0 {
        whole_part.to_string()
    } else if whole_part == 0 {
        format!("{best_numerator}/{best_denominator}")
    } else {
        format!("{whole_part} {best_numerator}/{best_denominator}")
    };
    Some(apply_fraction_sign(number, text))
}

fn apply_fraction_sign(number: f64, text: String) -> String {
    if number < 0.0 {
        format!("-{text}")
    } else {
        text
    }
}

fn gcd(mut left: i32, mut right: i32) -> i32 {
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    left.abs().max(1)
}

fn contains_elapsed_time_token(format_code: &str) -> bool {
    let lower = format_code.to_ascii_lowercase();
    ["[h]", "[hh]", "[m]", "[mm]", "[s]", "[ss]"]
        .iter()
        .any(|token| lower.contains(token))
}

fn format_elapsed_time_value(time: chrono::NaiveTime, format_code: &str, culture: &str) -> String {
    let mut output = String::new();
    let chars = format_code.chars().collect::<Vec<_>>();
    let total_seconds = time.num_seconds_from_midnight() as u64;
    let total_minutes = total_seconds / 60;
    let total_hours = total_minutes / 60;
    let mut i = 0usize;
    let decimal_separator = numeric_separators(culture).0;

    while i < chars.len() {
        if chars[i] == '"' {
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                output.push(chars[i]);
                i += 1;
            }
            i += 1;
            continue;
        }

        if chars[i] == '[' {
            let mut token = String::new();
            i += 1;
            while i < chars.len() && chars[i] != ']' {
                token.push(chars[i].to_ascii_lowercase());
                i += 1;
            }
            match token.as_str() {
                "h" => output.push_str(&total_hours.to_string()),
                "hh" => output.push_str(&format!("{total_hours:02}")),
                "m" => output.push_str(&total_minutes.to_string()),
                "mm" => output.push_str(&format!("{total_minutes:02}")),
                "s" => output.push_str(&total_seconds.to_string()),
                "ss" => output.push_str(&format!("{total_seconds:02}")),
                _ => {
                    output.push('[');
                    output.push_str(&token);
                    output.push(']');
                }
            }
            i += 1;
            continue;
        }

        let rest = chars[i..].iter().collect::<String>().to_ascii_lowercase();
        if rest.starts_with("hh") {
            output.push_str(&format!("{:02}", time.hour()));
            i += 2;
        } else if rest.starts_with('h') {
            output.push_str(&time.hour().to_string());
            i += 1;
        } else if rest.starts_with("mm") {
            output.push_str(&format!("{:02}", time.minute()));
            i += 2;
        } else if rest.starts_with('m') {
            output.push_str(&time.minute().to_string());
            i += 1;
        } else if rest.starts_with("ss") {
            output.push_str(&format!("{:02}", time.second()));
            i += 2;
        } else if rest.starts_with('s') {
            output.push_str(&time.second().to_string());
            i += 1;
        } else if chars[i] == '.' {
            let zero_count = chars[i + 1..].iter().take_while(|ch| **ch == '0').count();
            if zero_count > 0 {
                output.push_str(decimal_separator);
                let millis = time.nanosecond() / 1_000_000;
                let fraction = format!("{millis:03}");
                output.push_str(&fraction[..zero_count.min(3)]);
                i += zero_count + 1;
            } else {
                output.push(chars[i]);
                i += 1;
            }
        } else if chars[i] == '\\' {
            if i + 1 < chars.len() {
                output.push(chars[i + 1]);
                i += 2;
            } else {
                i += 1;
            }
        } else if chars[i] == '_' || chars[i] == '*' {
            i += 2.min(chars.len().saturating_sub(i));
        } else {
            output.push(chars[i]);
            i += 1;
        }
    }

    output
}

fn apply_locale_directives(format_code: &str, fallback_culture: &str) -> (String, String) {
    let mut output = String::with_capacity(format_code.len());
    let mut chars = format_code.chars().peekable();
    let mut in_quotes = false;
    let mut section_culture = fallback_culture.to_string();

    while let Some(ch) = chars.next() {
        if ch == '"' {
            in_quotes = !in_quotes;
            output.push(ch);
            continue;
        }

        if !in_quotes && ch == '[' {
            let mut token = String::new();
            while let Some(next) = chars.peek().copied() {
                chars.next();
                if next == ']' {
                    break;
                }
                token.push(next);
            }

            if let Some((replacement, culture)) =
                try_resolve_locale_directive(&token, &section_culture)
            {
                output.push_str(&replacement);
                section_culture = culture;
                continue;
            }

            output.push('[');
            output.push_str(&token);
            output.push(']');
            continue;
        }

        output.push(ch);
    }

    (output, section_culture)
}

fn try_resolve_locale_directive(token: &str, fallback_culture: &str) -> Option<(String, String)> {
    let trimmed = token.trim();
    if !trimmed.starts_with('$') {
        return None;
    }

    let dash_index = trimmed.rfind('-')?;
    if dash_index == 0 || dash_index + 1 >= trimmed.len() {
        return None;
    }

    let symbol = &trimmed[1..dash_index];
    let locale_code = &trimmed[dash_index + 1..];
    let resolved_culture = resolve_locale_code(locale_code, fallback_culture);

    if locale_code.eq_ignore_ascii_case("F800") {
        return Some((
            long_date_pattern(&resolved_culture).to_string(),
            resolved_culture,
        ));
    }

    if locale_code.eq_ignore_ascii_case("F400") {
        return Some((
            long_time_pattern(&resolved_culture).to_string(),
            resolved_culture,
        ));
    }

    if !symbol.is_empty() {
        return Some((quote_literal(symbol), resolved_culture));
    }

    Some((String::new(), resolved_culture))
}

fn resolve_locale_code(locale_code: &str, fallback_culture: &str) -> String {
    match normalize_locale_code(locale_code).as_str() {
        "0804" => "zh-CN".to_string(),
        "040C" => "fr-FR".to_string(),
        "0407" => "de-DE".to_string(),
        "0411" => "ja-JP".to_string(),
        "0409" => "InvariantCulture".to_string(),
        _ => fallback_culture.to_string(),
    }
}

fn normalize_locale_code(locale_code: &str) -> String {
    let trimmed = locale_code.trim();
    let upper = trimmed.to_ascii_uppercase();
    if upper.len() >= 4 {
        return upper;
    }
    if upper.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return format!("{upper:0>4}");
    }
    upper
}

fn quote_literal(value: &str) -> String {
    let escaped = value.replace('"', "\"\"");
    format!("\"{escaped}\"")
}

fn long_date_pattern(culture: &str) -> &'static str {
    match culture {
        "fr-FR" => "d mmmm yyyy",
        "de-DE" => "d. mmmm yyyy",
        "ja-JP" | "zh-CN" => "yyyy\"\u{5E74}\"m\"\u{6708}\"d\"\u{65E5}\"",
        _ => "mmmm d, yyyy",
    }
}

fn long_time_pattern(culture: &str) -> &'static str {
    match culture {
        "fr-FR" | "de-DE" => "hh:mm:ss",
        _ => "hh:mm:ss",
    }
}

fn localize_numeric_text(text: &str, culture: &str) -> String {
    let (decimal_separator, group_separator) = numeric_separators(culture);
    text.replace(',', "\u{0001}")
        .replace('.', decimal_separator)
        .replace('\u{0001}', group_separator)
}

fn quoted_literal_prefix(format_code: &str) -> String {
    let trimmed = format_code.trim_start();
    if !trimmed.starts_with('"') {
        return String::new();
    }

    let rest = &trimmed[1..];
    rest.find('"')
        .map(|end| rest[..end].to_string())
        .unwrap_or_default()
}

fn quoted_literal_suffix(format_code: &str) -> String {
    let trimmed = format_code.trim_end();
    if !trimmed.ends_with('"') || trimmed.len() < 2 {
        return String::new();
    }

    let rest = &trimmed[..trimmed.len() - 1];
    rest.rfind('"')
        .map(|start| rest[start + 1..].to_string())
        .unwrap_or_default()
}

fn strip_condition_brackets(format_code: &str) -> String {
    let chars = format_code.chars().collect::<Vec<_>>();
    let mut output = String::new();
    let mut in_quotes = false;
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '"' {
            in_quotes = !in_quotes;
            output.push(chars[i]);
            i += 1;
            continue;
        }
        if !in_quotes && chars[i] == '[' {
            let mut token = String::new();
            let start = i;
            i += 1;
            while i < chars.len() && chars[i] != ']' {
                token.push(chars[i]);
                i += 1;
            }
            if try_parse_condition_token(token.trim()).is_some() {
                i += 1;
                continue;
            }
            output.push_str(
                &chars[start..=i.min(chars.len() - 1)]
                    .iter()
                    .collect::<String>(),
            );
            i += 1;
            continue;
        }
        output.push(chars[i]);
        i += 1;
    }
    output
}

fn contains_numeric_placeholder(format_code: &str) -> bool {
    let chars = format_code.chars().collect::<Vec<_>>();
    let mut in_quotes = false;
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' {
            in_quotes = !in_quotes;
            i += 1;
            continue;
        }
        if !in_quotes && matches!(ch, '0' | '#' | '?' | '.' | '%' | 'E' | 'e' | '/') {
            return true;
        }
        i += 1;
    }
    false
}

fn sanitize_numeric_section(section: &str) -> String {
    let without_directives = strip_directive_brackets(section, false);
    let chars = without_directives.chars().collect::<Vec<_>>();
    let mut output = String::new();
    let mut in_quotes = false;
    let mut i = 0usize;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' {
            output.push(ch);
            in_quotes = !in_quotes;
            i += 1;
            continue;
        }

        if !in_quotes {
            if ch == '_' || ch == '*' {
                i += 2.min(chars.len().saturating_sub(i));
                continue;
            }
            if ch == '\\' && i + 1 < chars.len() {
                i += 1;
                output.push(chars[i]);
                i += 1;
                continue;
            }
            if ch == '?' {
                output.push('#');
                i += 1;
                continue;
            }
            if ch == '[' || ch == ']' {
                i += 1;
                continue;
            }
        }

        output.push(ch);
        i += 1;
    }

    output.trim().to_string()
}

fn strip_directive_brackets(section: &str, preserve_elapsed_tokens: bool) -> String {
    let chars = section.chars().collect::<Vec<_>>();
    let mut output = String::new();
    let mut in_quotes = false;
    let mut i = 0usize;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' {
            in_quotes = !in_quotes;
            output.push(ch);
            i += 1;
            continue;
        }

        if !in_quotes && ch == '[' {
            let mut token = String::new();
            let start = i;
            i += 1;
            while i < chars.len() && chars[i] != ']' {
                token.push(chars[i]);
                i += 1;
            }

            if preserve_elapsed_tokens && is_elapsed_token(&token) {
                output.push('[');
                output.push_str(&token);
                output.push(']');
            } else if !is_display_directive_token(&token) {
                output.push_str(
                    &chars[start..=i.min(chars.len() - 1)]
                        .iter()
                        .collect::<String>(),
                );
            }

            if i < chars.len() {
                i += 1;
            }
            continue;
        }

        output.push(ch);
        i += 1;
    }

    output
}

fn is_display_directive_token(token: &str) -> bool {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return false;
    }

    let lowered = trimmed.to_ascii_lowercase();
    if matches!(
        lowered.as_str(),
        "black" | "blue" | "cyan" | "green" | "magenta" | "red" | "white" | "yellow"
    ) {
        return true;
    }

    if lowered.starts_with("color")
        && lowered[5..].chars().all(|ch| ch.is_ascii_digit())
        && lowered[5..]
            .parse::<u8>()
            .is_ok_and(|value| (1..=56).contains(&value))
    {
        return true;
    }

    lowered.starts_with("$") || lowered.starts_with("dbnum") || lowered.starts_with("locale-")
}

fn expand_section_pattern(
    pattern: &str,
    value_text: &str,
    replace_text_placeholder: bool,
) -> String {
    let chars = pattern.chars().collect::<Vec<_>>();
    let mut output = String::new();
    let mut in_quotes = false;
    let mut i = 0usize;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' {
            in_quotes = !in_quotes;
            i += 1;
            continue;
        }

        if !in_quotes {
            if ch == '@' && replace_text_placeholder {
                output.push_str(value_text);
                i += 1;
                continue;
            }
            if ch == '_' || ch == '*' {
                i += 2.min(chars.len().saturating_sub(i));
                continue;
            }
            if ch == '\\' && i + 1 < chars.len() {
                i += 1;
                output.push(chars[i]);
                i += 1;
                continue;
            }
        }

        output.push(ch);
        i += 1;
    }

    output
}

fn is_elapsed_token(token: &str) -> bool {
    matches!(
        token.trim().to_ascii_lowercase().as_str(),
        "h" | "hh" | "m" | "mm" | "s" | "ss"
    )
}

fn numeric_separators(culture: &str) -> (&'static str, &'static str) {
    match culture {
        "fr-FR" => (",", "\u{00A0}"),
        "de-DE" => (",", "."),
        "ja-JP" | "zh-CN" => (".", ","),
        _ => (".", ","),
    }
}

fn month_name(month: u32, culture: &str, abbreviated: bool) -> &'static str {
    match (culture, abbreviated, month) {
        ("fr-FR", true, 1) => "janv.",
        ("fr-FR", true, 2) => "fevr.",
        ("fr-FR", true, 3) => "mars",
        ("fr-FR", true, 4) => "avr.",
        ("fr-FR", true, 5) => "mai",
        ("fr-FR", true, 6) => "juin",
        ("fr-FR", true, 7) => "juil.",
        ("fr-FR", true, 8) => "aout",
        ("fr-FR", true, 9) => "sept.",
        ("fr-FR", true, 10) => "oct.",
        ("fr-FR", true, 11) => "nov.",
        ("fr-FR", true, _) => "dec.",
        ("fr-FR", false, 1) => "janvier",
        ("fr-FR", false, 2) => "fevrier",
        ("fr-FR", false, 3) => "mars",
        ("fr-FR", false, 4) => "avril",
        ("fr-FR", false, 5) => "mai",
        ("fr-FR", false, 6) => "juin",
        ("fr-FR", false, 7) => "juillet",
        ("fr-FR", false, 8) => "aout",
        ("fr-FR", false, 9) => "septembre",
        ("fr-FR", false, 10) => "octobre",
        ("fr-FR", false, 11) => "novembre",
        ("fr-FR", false, _) => "decembre",
        ("de-DE", true, 1) => "Jan",
        ("de-DE", true, 2) => "Feb",
        ("de-DE", true, 3) => "Mar",
        ("de-DE", true, 4) => "Apr",
        ("de-DE", true, 5) => "Mai",
        ("de-DE", true, 6) => "Jun",
        ("de-DE", true, 7) => "Jul",
        ("de-DE", true, 8) => "Aug",
        ("de-DE", true, 9) => "Sep",
        ("de-DE", true, 10) => "Okt",
        ("de-DE", true, 11) => "Nov",
        ("de-DE", true, _) => "Dez",
        ("de-DE", false, 1) => "Januar",
        ("de-DE", false, 2) => "Februar",
        ("de-DE", false, 3) => "Marz",
        ("de-DE", false, 4) => "April",
        ("de-DE", false, 5) => "Mai",
        ("de-DE", false, 6) => "Juni",
        ("de-DE", false, 7) => "Juli",
        ("de-DE", false, 8) => "August",
        ("de-DE", false, 9) => "September",
        ("de-DE", false, 10) => "Oktober",
        ("de-DE", false, 11) => "November",
        ("de-DE", false, _) => "Dezember",
        ("ja-JP", _, 1) => "1\u{6708}",
        ("ja-JP", _, 2) => "2\u{6708}",
        ("ja-JP", _, 3) => "3\u{6708}",
        ("ja-JP", _, 4) => "4\u{6708}",
        ("ja-JP", _, 5) => "5\u{6708}",
        ("ja-JP", _, 6) => "6\u{6708}",
        ("ja-JP", _, 7) => "7\u{6708}",
        ("ja-JP", _, 8) => "8\u{6708}",
        ("ja-JP", _, 9) => "9\u{6708}",
        ("ja-JP", _, 10) => "10\u{6708}",
        ("ja-JP", _, 11) => "11\u{6708}",
        ("ja-JP", _, 12) => "12\u{6708}",
        ("zh-CN", _, 1) => "1\u{6708}",
        ("zh-CN", _, 2) => "2\u{6708}",
        ("zh-CN", _, 3) => "3\u{6708}",
        ("zh-CN", _, 4) => "4\u{6708}",
        ("zh-CN", _, 5) => "5\u{6708}",
        ("zh-CN", _, 6) => "6\u{6708}",
        ("zh-CN", _, 7) => "7\u{6708}",
        ("zh-CN", _, 8) => "8\u{6708}",
        ("zh-CN", _, 9) => "9\u{6708}",
        ("zh-CN", _, 10) => "10\u{6708}",
        ("zh-CN", _, 11) => "11\u{6708}",
        ("zh-CN", _, 12) => "12\u{6708}",
        (_, true, 1) => "Jan",
        (_, true, 2) => "Feb",
        (_, true, 3) => "Mar",
        (_, true, 4) => "Apr",
        (_, true, 5) => "May",
        (_, true, 6) => "Jun",
        (_, true, 7) => "Jul",
        (_, true, 8) => "Aug",
        (_, true, 9) => "Sep",
        (_, true, 10) => "Oct",
        (_, true, 11) => "Nov",
        (_, true, _) => "Dec",
        (_, false, 1) => "January",
        (_, false, 2) => "February",
        (_, false, 3) => "March",
        (_, false, 4) => "April",
        (_, false, 5) => "May",
        (_, false, 6) => "June",
        (_, false, 7) => "July",
        (_, false, 8) => "August",
        (_, false, 9) => "September",
        (_, false, 10) => "October",
        (_, false, 11) => "November",
        (_, false, _) => "December",
    }
}

fn month_initial(month: u32, culture: &str) -> &'static str {
    match (culture, month) {
        ("fr-FR", 1) => "j",
        ("fr-FR", 2) => "f",
        ("fr-FR", 3) => "m",
        ("fr-FR", 4) => "a",
        ("fr-FR", 5) => "m",
        ("fr-FR", 6) => "j",
        ("fr-FR", 7) => "j",
        ("fr-FR", 8) => "a",
        ("fr-FR", 9) => "s",
        ("fr-FR", 10) => "o",
        ("fr-FR", 11) => "n",
        ("fr-FR", 12) => "d",
        ("ja-JP" | "zh-CN", 1) => "1",
        ("ja-JP" | "zh-CN", 2) => "2",
        ("ja-JP" | "zh-CN", 3) => "3",
        ("ja-JP" | "zh-CN", 4) => "4",
        ("ja-JP" | "zh-CN", 5) => "5",
        ("ja-JP" | "zh-CN", 6) => "6",
        ("ja-JP" | "zh-CN", 7) => "7",
        ("ja-JP" | "zh-CN", 8) => "8",
        ("ja-JP" | "zh-CN", 9) => "9",
        ("ja-JP" | "zh-CN", 10) => "1",
        ("ja-JP" | "zh-CN", 11) => "1",
        ("ja-JP" | "zh-CN", 12) => "1",
        (_, 1) => "J",
        (_, 2) => "F",
        (_, 3) => "M",
        (_, 4) => "A",
        (_, 5) => "M",
        (_, 6) => "J",
        (_, 7) => "J",
        (_, 8) => "A",
        (_, 9) => "S",
        (_, 10) => "O",
        (_, 11) => "N",
        _ => "D",
    }
}

fn weekday_name(day_from_sunday: u32, culture: &str, abbreviated: bool) -> &'static str {
    match (culture, abbreviated, day_from_sunday) {
        ("fr-FR", true, 0) => "dim",
        ("fr-FR", true, 1) => "lun",
        ("fr-FR", true, 2) => "mar",
        ("fr-FR", true, 3) => "mer",
        ("fr-FR", true, 4) => "jeu",
        ("fr-FR", true, 5) => "ven",
        ("fr-FR", true, _) => "sam",
        ("fr-FR", false, 0) => "dimanche",
        ("fr-FR", false, 1) => "lundi",
        ("fr-FR", false, 2) => "mardi",
        ("fr-FR", false, 3) => "mercredi",
        ("fr-FR", false, 4) => "jeudi",
        ("fr-FR", false, 5) => "vendredi",
        ("fr-FR", false, _) => "samedi",
        ("ja-JP", true, 0) => "\u{65E5}",
        ("ja-JP", true, 1) => "\u{6708}",
        ("ja-JP", true, 2) => "\u{706B}",
        ("ja-JP", true, 3) => "\u{6C34}",
        ("ja-JP", true, 4) => "\u{6728}",
        ("ja-JP", true, 5) => "\u{91D1}",
        ("ja-JP", true, _) => "\u{571F}",
        ("ja-JP", false, 0) => "\u{65E5}\u{66DC}\u{65E5}",
        ("ja-JP", false, 1) => "\u{6708}\u{66DC}\u{65E5}",
        ("ja-JP", false, 2) => "\u{706B}\u{66DC}\u{65E5}",
        ("ja-JP", false, 3) => "\u{6C34}\u{66DC}\u{65E5}",
        ("ja-JP", false, 4) => "\u{6728}\u{66DC}\u{65E5}",
        ("ja-JP", false, 5) => "\u{91D1}\u{66DC}\u{65E5}",
        ("ja-JP", false, _) => "\u{571F}\u{66DC}\u{65E5}",
        ("zh-CN", true, 0) => "\u{65E5}",
        ("zh-CN", true, 1) => "\u{4E00}",
        ("zh-CN", true, 2) => "\u{4E8C}",
        ("zh-CN", true, 3) => "\u{4E09}",
        ("zh-CN", true, 4) => "\u{56DB}",
        ("zh-CN", true, 5) => "\u{4E94}",
        ("zh-CN", true, _) => "\u{516D}",
        ("zh-CN", false, 0) => "\u{661F}\u{671F}\u{65E5}",
        ("zh-CN", false, 1) => "\u{661F}\u{671F}\u{4E00}",
        ("zh-CN", false, 2) => "\u{661F}\u{671F}\u{4E8C}",
        ("zh-CN", false, 3) => "\u{661F}\u{671F}\u{4E09}",
        ("zh-CN", false, 4) => "\u{661F}\u{671F}\u{56DB}",
        ("zh-CN", false, 5) => "\u{661F}\u{671F}\u{4E94}",
        ("zh-CN", false, _) => "\u{661F}\u{671F}\u{516D}",
        (_, true, 0) => "Sun",
        (_, true, 1) => "Mon",
        (_, true, 2) => "Tue",
        (_, true, 3) => "Wed",
        (_, true, 4) => "Thu",
        (_, true, 5) => "Fri",
        (_, true, _) => "Sat",
        (_, false, 0) => "Sunday",
        (_, false, 1) => "Monday",
        (_, false, 2) => "Tuesday",
        (_, false, 3) => "Wednesday",
        (_, false, 4) => "Thursday",
        (_, false, 5) => "Friday",
        (_, false, _) => "Saturday",
    }
}
fn parse_dbnum_style(format_code: &str) -> Option<u8> {
    let chars = format_code.chars().collect::<Vec<_>>();
    let mut in_quotes = false;
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '"' {
            in_quotes = !in_quotes;
            i += 1;
            continue;
        }
        if !in_quotes && chars[i] == '[' {
            let mut token = String::new();
            i += 1;
            while i < chars.len() && chars[i] != ']' {
                token.push(chars[i]);
                i += 1;
            }
            let lowered = token.trim().to_ascii_lowercase();
            if let Some(value) = lowered.strip_prefix("dbnum") {
                if let Ok(style) = value.parse::<u8>() {
                    return Some(style);
                }
            }
        }
        i += 1;
    }
    None
}
fn apply_dbnum_format(text: &str, culture: &str, style: u8) -> String {
    if style != 1 {
        return text.to_string();
    }
    let digits = match culture {
        "ja-JP" => [
            "\u{3007}", "\u{4E00}", "\u{4E8C}", "\u{4E09}", "\u{56DB}", "\u{4E94}", "\u{516D}",
            "\u{4E03}", "\u{516B}", "\u{4E5D}",
        ],
        "zh-CN" => [
            "\u{96F6}", "\u{4E00}", "\u{4E8C}", "\u{4E09}", "\u{56DB}", "\u{4E94}", "\u{516D}",
            "\u{4E03}", "\u{516B}", "\u{4E5D}",
        ],
        _ => return text.to_string(),
    };
    let mut output = String::new();
    for ch in text.chars() {
        match ch {
            '0' => output.push_str(digits[0]),
            '1' => output.push_str(digits[1]),
            '2' => output.push_str(digits[2]),
            '3' => output.push_str(digits[3]),
            '4' => output.push_str(digits[4]),
            '5' => output.push_str(digits[5]),
            '6' => output.push_str(digits[6]),
            '7' => output.push_str(digits[7]),
            '8' => output.push_str(digits[8]),
            '9' => output.push_str(digits[9]),
            '.' => output.push(if culture == "zh-CN" {
                '\u{70B9}'
            } else {
                '\u{30FB}'
            }),
            _ => output.push(ch),
        }
    }
    output
}
