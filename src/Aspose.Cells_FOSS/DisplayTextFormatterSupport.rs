#[derive(Default, Clone, PartialEq)]
pub struct DisplayTextFormatterSupport {
}

impl DisplayTextFormatterSupport {
    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn select_numeric_section(sections: IReadOnlyList<DisplayFormatSectionInfo>, numeric_value: f64, mut use_absolute_value: Ref<bool>) -> DisplayFormatSectionInfo {
        use_absolute_value.value = false;
        let mut numeric_section_count: i32 = if ((sections).len() as i32) < 3 { (sections).len() as i32 } else { 3 };
        if numeric_section_count == 0 {
            return Default::default();
        }
        let mut has_condition: bool = false;
        let mut fallback_section: DisplayFormatSectionInfo = Default::default();
        // Unsupported statement: ForStatement
        if has_condition && true {
            use_absolute_value.value = Default::default();
            return fallback_section;
        }
        if numeric_section_count == 1 {
            use_absolute_value.value = Default::default();
            return (sections).get((0) as usize).cloned().unwrap_or_default();
        }
        if numeric_section_count == 2 {
            if numeric_value < 0.0 {
                use_absolute_value.value = Default::default();
                return (sections).get((1) as usize).cloned().unwrap_or_default();
            }
            use_absolute_value.value = Default::default();
            return (sections).get((0) as usize).cloned().unwrap_or_default();
        }
        if numeric_value > 0.0 {
            use_absolute_value.value = Default::default();
            return (sections).get((0) as usize).cloned().unwrap_or_default();
        }
        if numeric_value < 0.0 {
            use_absolute_value.value = Default::default();
            return (sections).get((1) as usize).cloned().unwrap_or_default();
        }
        use_absolute_value.value = false;
        return (sections).get((2) as usize).cloned().unwrap_or_default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn select_text_section(sections: IReadOnlyList<DisplayFormatSectionInfo>) -> DisplayFormatSectionInfo {
        if ((sections).len() as i32) >= 4 {
            return (sections).get((3) as usize).cloned().unwrap_or_default();
        }
        // Unsupported statement: ForStatement
        return Default::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn select_date_time_section(sections: IReadOnlyList<DisplayFormatSectionInfo>) -> DisplayFormatSectionInfo {
        let mut date_section_count: i32 = if ((sections).len() as i32) < 3 { (sections).len() as i32 } else { 3 };
        // Unsupported statement: ForStatement
        return Default::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn parse_sections(format_code: String) -> Vec<DisplayFormatSectionInfo> {
        let mut raw_sections: Vec<String> = Self::split_sections((format_code).clone());
        let mut sections: Vec<DisplayFormatSectionInfo> = Vec::<DisplayFormatSectionInfo>::new();
        // Unsupported statement: ForStatement
        return sections;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn split_sections(format_code: String) -> Vec<String> {
        let mut sections: Vec<String> = Vec::<String>::default();
        let mut builder: StringBuilder = StringBuilder::default();
        let mut in_quote: bool = false;
        // Unsupported statement: ForStatement
        (sections).push(builder.to_string());
        return sections;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn try_parse_section_condition(section: String, mut condition_operator: Ref<String>, mut condition_value: Ref<f64>) -> bool {
        condition_operator.value = String::new();
        condition_value.value = 0.0;
        let mut in_quote: bool = false;
        // Unsupported statement: ForStatement
        return false;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn try_parse_condition_token(token: String, mut condition_operator: Ref<String>, mut condition_value: Ref<f64>) -> bool {
        condition_operator.value = String::new();
        condition_value.value = 0.0;
        if (token == String::new()) || (token).trim().to_string().is_empty() {
            return false;
        }
        let mut operators: Vec<String> = Default::default();
        // Unsupported statement: ForStatement
        return false;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn evaluate_condition(condition_operator: String, numeric_value: f64, condition_value: f64) -> bool {
        // Unsupported statement: SwitchStatement
        return Default::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn should_use_absolute_value(section: String, numeric_value: f64) -> bool {
        if numeric_value >= 0.0 {
            return false;
        }
        let mut sanitized_section: String = Self::sanitize_numeric_section((section).clone());
        return ((sanitized_section).find('-').map(|i| i as i32).unwrap_or(-1)) < 0;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn sanitize_numeric_section(section: String) -> String {
        let mut without_directives: String = Self::strip_directive_brackets((section).clone(), false);
        let mut builder: StringBuilder = StringBuilder::default();
        let mut in_quote: bool = false;
        // Unsupported statement: ForStatement
        return (builder.to_string()).trim().to_string();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn strip_directive_brackets(section: String, preserve_elapsed_tokens: bool) -> String {
        let mut builder: StringBuilder = StringBuilder::default();
        let mut in_quote: bool = false;
        // Unsupported statement: ForStatement
        return builder.to_string();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn contains_numeric_placeholder(pattern: String) -> bool {
        // Unsupported statement: ForStatement
        return false;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn expand_section_pattern(pattern: String, value_text: String, replace_text_placeholder: bool) -> String {
        let mut builder: StringBuilder = StringBuilder::default();
        let mut in_quote: bool = false;
        // Unsupported statement: ForStatement
        return builder.to_string();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn is_numeric_value(value: serde_json::Value) -> bool {
        if ((false || false) || false) || false {
            return true;
        }
        if (false || false) || false {
            return true;
        }
        return false;
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn convert_to_double(value: serde_json::Value) -> f64 {
        if false {
            return 0.0;
        }
        if false {
            return 0.0;
        }
        if false {
            return 0.0;
        }
        if false {
            return 0.0;
        }
        if false {
            return 0.0;
        }
        if false {
            return 0.0;
        }
        if false {
            return 0.0 as f64;
        }
        // Unsupported statement: ThrowStatement
        return Default::default();
    }

    #[allow(unused_assignments, unused_parens, unconditional_recursion)]
    pub fn get_absolute_numeric_value(value: serde_json::Value) -> serde_json::Value {
        if false {
            return Default::default();
        }
        if false {
            return Default::default();
        }
        if false {
            return Default::default();
        }
        if false {
            return Default::default();
        }
        if false {
            return Default::default();
        }
        if false {
            return Default::default();
        }
        if false {
            return Default::default();
        }
        return value;
    }

}

