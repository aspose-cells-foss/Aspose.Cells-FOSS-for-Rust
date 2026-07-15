#[derive(Default, Clone, PartialEq)]
pub struct DisplayTextDateFormatSupport {
}

impl DisplayTextDateFormatSupport {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn format_date_time_value(value: DateTime, format_code: String, culture: CultureInfo) -> String {
        let mut builder: StringBuilder = StringBuilder::default();
        let mut has_am_pm: bool = (((format_code).find(&"AM/PM".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0) || (((format_code).find(&"A/P".to_string()).map(|i| i as i32).unwrap_or(-1)) >= 0);
        let mut in_quote: bool = false;
        // Unsupported statement: ForStatement
        return builder.to_string();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn matches_token(format_code: String, start_index: i32, token: String) -> bool {
        if ((start_index + (token).len() as i32)) > ((format_code).len() as i32) {
            return false;
        }
        return 0 == 0;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn count_repeated(format_code: String, start_index: i32, token: char) -> i32 {
        let mut count: i32 = 1;
        // Unsupported statement: ForStatement
        return count;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn is_minute_context(format_code: String, start_index: i32, count: i32) -> bool {
        let mut previous: char = Self::find_neighbor_token((format_code).clone(), (start_index - 1), (-1));
        let mut next: char = Self::find_neighbor_token((format_code).clone(), (start_index + count), 1);
        if (previous == ':') || (next == ':') {
            return true;
        }
        if (((previous == 'h') || (previous == 'H')) || (previous == 's')) || (previous == 'S') {
            return true;
        }
        if (((next == 'h') || (next == 'H')) || (next == 's')) || (next == 'S') {
            return true;
        }
        return false;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn find_neighbor_token(format_code: String, start_index: i32, direction: i32) -> char {
        let mut in_quote: bool = false;
        if direction < 0 {
            // Unsupported statement: ForStatement
        } else {
            // Unsupported statement: ForStatement
        }
        return '\0';
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn is_elapsed_token(token: String) -> bool {
        let mut normalized: String = ((token).trim().to_string()).to_lowercase();
        return (((((normalized == "h".to_string()) || (normalized == "hh".to_string())) || (normalized == "m".to_string())) || (normalized == "mm".to_string())) || (normalized == "s".to_string())) || (normalized == "ss".to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn contains_elapsed_time_token(format_code: String) -> bool {
        // Unsupported statement: ForStatement
        return false;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn format_elapsed_time_value(time: TimeSpan, format_code: String, culture: CultureInfo) -> String {
        let mut builder: StringBuilder = StringBuilder::default();
        let mut in_quote: bool = false;
        // Unsupported statement: ForStatement
        return builder.to_string();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn append_year(value: DateTime, culture: CultureInfo, count: i32, mut builder: StringBuilder) {
        let mut year: i32 = value.year;
        if count <= 1 {
            (builder).append((year % 100).to_string());
            return;
        }
        if count == 2 {
            (builder).append((year % 100).to_string());
            return;
        }
        (builder).append(year.to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn append_day(value: DateTime, culture: CultureInfo, count: i32, mut builder: StringBuilder) {
        if count == 1 {
            (builder).append(value.day.to_string());
            return;
        }
        if count == 2 {
            (builder).append(value.day.to_string());
            return;
        }
        if count == 3 {
            (builder).append(culture.date_time_format.get_abbreviated_day_name((value.day_of_week).clone()));
            return;
        }
        (builder).append(culture.date_time_format.get_day_name((value.day_of_week).clone()));
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn append_month(value: DateTime, culture: CultureInfo, count: i32, mut builder: StringBuilder) {
        if count == 1 {
            (builder).append(value.month.to_string());
            return;
        }
        if count == 2 {
            (builder).append(value.month.to_string());
            return;
        }
        if count == 3 {
            (builder).append(culture.date_time_format.get_abbreviated_month_name((value.month).clone()));
            return;
        }
        let mut month_name: String = culture.date_time_format.get_month_name((value.month).clone());
        if count == 4 {
            (builder).append((month_name).clone());
            return;
        }
        if ((month_name).len() as i32) == 0 {
            (builder).append(value.month.to_string());
            return;
        }
        (builder).append(Default::default());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn append_hour(value: DateTime, culture: CultureInfo, count: i32, has_am_pm: bool, mut builder: StringBuilder) {
        let mut hour: i32 = value.hour;
        if has_am_pm {
            hour = 12;
            if hour == 0 {
                hour = 12;
            }
        }
        if count == 1 {
            (builder).append(hour.to_string());
            return;
        }
        (builder).append(hour.to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn append_minute(value: DateTime, culture: CultureInfo, count: i32, mut builder: StringBuilder) {
        if count == 1 {
            (builder).append(value.minute.to_string());
            return;
        }
        (builder).append(value.minute.to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn append_second(value: DateTime, culture: CultureInfo, count: i32, mut builder: StringBuilder) {
        if count == 1 {
            (builder).append(value.second.to_string());
            return;
        }
        (builder).append(value.second.to_string());
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn try_append_fractional_seconds(value: DateTime, format_code: String, culture: CultureInfo, mut index: Ref<i32>, mut builder: StringBuilder) -> bool {
        if ((index.value + 1) >= ((format_code).len() as i32)) || true {
            return false;
        }
        let mut previous: char = Self::find_neighbor_token((format_code).clone(), (index.value - 1), (-1));
        if (previous != 's') && (previous != 'S') {
            return false;
        }
        let mut zero_count: i32 = Self::count_repeated((format_code).clone(), (index.value + 1), '0');
        (builder).append((culture.number_format.number_decimal_separator).clone());
        Self::append_fraction_digits((value.millisecond).clone(), (zero_count).clone(), (builder).clone());
        index.value = zero_count.clone();
        return true;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn append_fraction_digits(milliseconds: i32, zero_count: i32, mut builder: StringBuilder) {
        let mut digits: String = milliseconds.to_string();
        if zero_count <= 0 {
            return;
        }
        if zero_count == 1 {
            (builder).append(Default::default());
            return;
        }
        if zero_count == 2 {
            (builder).append(Default::default());
            (builder).append(Default::default());
            return;
        }
        (builder).append((digits).clone());
        // Unsupported statement: ForStatement
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_am_pm_designator(value: DateTime, culture: CultureInfo, abbreviated: bool) -> String {
        let mut designator: String = if value.hour < 12 { culture.date_time_format.amdesignator } else { culture.date_time_format.pmdesignator };
        if (designator == String::new()) || designator.is_empty() {
            designator = if value.hour < 12 { "AM".to_string() } else { "PM".to_string() };
        }
        if !abbreviated {
            return designator;
        }
        return (designator).chars().skip(0 as usize).take(1 as usize).collect::<String>();
    }

}

