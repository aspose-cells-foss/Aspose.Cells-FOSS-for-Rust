use super::*;
use chrono::{NaiveDate, NaiveDateTime, TimeZone, Utc};

/// Represents a single worksheet cell and exposes value, formula, and style operations.
pub struct Cell<'a> {
    worksheet: &'a Worksheet,
    pub(crate) row: u32,
    pub(crate) column: u32,
}

impl<'a> Cell<'a> {
    pub(crate) fn from_read(worksheet: &'a Worksheet, row: u32, column: u32) -> Self {
        Self {
            worksheet,
            row,
            column,
        }
    }

    fn effective_style_owned(&self) -> CellStyle {
        cell_effective_style_owned(self.worksheet, self.row, self.column)
    }

    /// Gets the associated value.
    pub fn name(&self) -> String {
        to_a1_address(self.row, self.column)
    }

    /// Gets the associated value.
    pub fn get_name(&self) -> String {
        self.name()
    }

    /// Gets the associated value.
    pub fn row(&self) -> u32 {
        self.row
    }

    /// Gets the associated value.
    pub fn get_row(&self) -> u32 {
        self.row()
    }

    /// Gets the associated value.
    pub fn column(&self) -> u32 {
        self.column
    }

    /// Gets the associated value.
    pub fn get_column(&self) -> u32 {
        self.column()
    }

    /// Gets the logical cell value.
    pub fn value(&self) -> Option<&CellValue> {
        self.worksheet.get_cell_value(self.row, self.column)
    }

    /// Gets the logical cell value.
    pub fn get_value(&self) -> Option<&CellValue> {
        self.value()
    }

    /// Gets the current logical cell value type.
    pub fn value_type(&self) -> CellValueType {
        self.value()
            .map(CellValue::get_type)
            .unwrap_or(CellValueType::IsNull)
    }

    /// Gets the current logical cell value type.
    pub fn get_type(&self) -> CellValueType {
        self.value_type()
    }

    /// Gets the associated value.
    pub fn int_value(&self) -> Option<i32> {
        self.value().and_then(CellValue::as_i32)
    }

    /// Gets the associated value.
    pub fn get_int_value(&self) -> Option<i32> {
        self.int_value()
    }

    /// Gets the associated value.
    pub fn long_value(&self) -> Option<i64> {
        self.value().and_then(CellValue::as_i64)
    }

    /// Gets the associated value.
    pub fn get_long_value(&self) -> Option<i64> {
        self.long_value()
    }

    /// Gets the associated value.
    pub fn double_value(&self) -> Option<f64> {
        self.value().and_then(CellValue::as_f64)
    }

    /// Gets the associated value.
    pub fn get_double_value(&self) -> Option<f64> {
        self.double_value()
    }

    /// Gets the associated value.
    pub fn bool_value(&self) -> Option<bool> {
        self.value().and_then(CellValue::as_bool)
    }

    /// Gets the associated value.
    pub fn get_bool_value(&self) -> Option<bool> {
        self.bool_value()
    }

    /// Gets the associated value.
    pub fn date_time_value(&self) -> Option<DateTime<Utc>> {
        self.value().and_then(CellValue::as_datetime)
    }

    /// Gets the associated value.
    pub fn get_date_time_value(&self) -> Option<DateTime<Utc>> {
        self.date_time_value()
    }

    /// Gets a stable string representation of the cell value without applying style-based display formatting.
    pub fn string_value(&self) -> Option<&str> {
        match self.value() {
            Some(CellValue::String(value)) => Some(value.as_str()),
            Some(CellValue::Formula(value)) => Some(value.as_str()),
            _ => None,
        }
    }

    /// Gets a stable string representation of the cell value without applying style-based display formatting.
    pub fn get_string_value(&self) -> Option<&str> {
        self.string_value()
    }

    /// Gets the associated value.
    pub fn raw_string_value(&self) -> String {
        format_cell_raw_value(self.formula_cached_value().or_else(|| self.value()))
    }

    /// Gets the associated value.
    pub fn get_raw_string_value(&self) -> String {
        self.raw_string_value()
    }

    /// Gets the display text generated from the cell value, style, and workbook culture.
    pub fn display_string_value(&self) -> String {
        let effective_style = self.effective_style_owned();
        DisplayTextFormatter::format_display_value_with_cached_formula_and_culture(
            self.value(),
            self.formula_cached_value(),
            Some(&effective_style),
            &self.worksheet.display_culture,
        )
    }

    /// Gets the display text generated from the cell value, style, and workbook culture.
    pub fn get_display_string_value(&self) -> String {
        self.display_string_value()
    }

    /// Gets the associated value.
    pub fn formatted_string_value(&self) -> String {
        self.display_string_value()
    }

    /// Gets the associated value.
    pub fn get_formatted_string_value(&self) -> String {
        self.formatted_string_value()
    }

    /// Gets the associated value.
    pub fn style(&self) -> Style {
        self.effective_style_owned()
    }

    /// Gets the associated value.
    pub fn get_style(&self) -> Style {
        self.style()
    }

    /// Gets the associated value.
    pub fn get_style_with_borders(&self, _check_borders: bool) -> Style {
        self.get_style()
    }

    /// Gets the associated value.
    pub fn border(&self) -> Option<&Border> {
        self.worksheet.get_cell_border(self.row, self.column)
    }

    /// Gets the associated value.
    pub fn get_border(&self) -> Option<&Border> {
        self.border()
    }

    /// Gets the associated value.
    pub fn formula_cached_value(&self) -> Option<&CellValue> {
        self.worksheet
            .get_formula_cached_value(self.row, self.column)
    }

    /// Gets the associated value.
    pub fn get_formula_cached_value(&self) -> Option<&CellValue> {
        self.formula_cached_value()
    }
}

/// Represents a single worksheet cell and exposes value, formula, and style operations.
pub struct CellMut<'a> {
    worksheet: &'a mut Worksheet,
    pub(crate) row: u32,
    pub(crate) column: u32,
}

impl<'a> CellMut<'a> {
    pub(crate) fn from_write(worksheet: &'a mut Worksheet, row: u32, column: u32) -> Self {
        Self {
            worksheet,
            row,
            column,
        }
    }

    fn as_read(&self) -> Cell<'_> {
        Cell::from_read(self.worksheet, self.row, self.column)
    }

    fn effective_style_owned(&self) -> CellStyle {
        cell_effective_style_owned(self.worksheet, self.row, self.column)
    }

    // --- read-only accessors (delegated) ---

    /// Gets the associated value.
    pub fn name(&self) -> String {
        to_a1_address(self.row, self.column)
    }

    /// Gets the associated value.
    pub fn get_name(&self) -> String {
        self.name()
    }

    /// Gets the associated value.
    pub fn row(&self) -> u32 {
        self.row
    }

    /// Gets the associated value.
    pub fn get_row(&self) -> u32 {
        self.row
    }

    /// Gets the associated value.
    pub fn column(&self) -> u32 {
        self.column
    }

    /// Gets the associated value.
    pub fn get_column(&self) -> u32 {
        self.column
    }

    /// Gets the logical cell value.
    pub fn value(&self) -> Option<&CellValue> {
        self.worksheet.get_cell_value(self.row, self.column)
    }

    /// Gets the logical cell value.
    pub fn get_value(&self) -> Option<&CellValue> {
        self.value()
    }

    /// Gets the current logical cell value type.
    pub fn value_type(&self) -> CellValueType {
        self.as_read().value_type()
    }

    /// Gets the current logical cell value type.
    pub fn get_type(&self) -> CellValueType {
        self.value_type()
    }

    /// Gets the associated value.
    pub fn int_value(&self) -> Option<i32> {
        self.as_read().int_value()
    }

    /// Gets the associated value.
    pub fn get_int_value(&self) -> Option<i32> {
        self.int_value()
    }

    /// Gets the associated value.
    pub fn long_value(&self) -> Option<i64> {
        self.as_read().long_value()
    }

    /// Gets the associated value.
    pub fn get_long_value(&self) -> Option<i64> {
        self.long_value()
    }

    /// Gets the associated value.
    pub fn double_value(&self) -> Option<f64> {
        self.as_read().double_value()
    }

    /// Gets the associated value.
    pub fn get_double_value(&self) -> Option<f64> {
        self.double_value()
    }

    /// Gets the associated value.
    pub fn bool_value(&self) -> Option<bool> {
        self.as_read().bool_value()
    }

    /// Gets the associated value.
    pub fn get_bool_value(&self) -> Option<bool> {
        self.bool_value()
    }

    /// Gets the associated value.
    pub fn date_time_value(&self) -> Option<DateTime<Utc>> {
        self.as_read().date_time_value()
    }

    /// Gets the associated value.
    pub fn get_date_time_value(&self) -> Option<DateTime<Utc>> {
        self.date_time_value()
    }

    /// Gets a stable string representation of the cell value without applying style-based display formatting.
    pub fn string_value(&self) -> Option<&str> {
        match self.value() {
            Some(CellValue::String(value)) => Some(value.as_str()),
            Some(CellValue::Formula(value)) => Some(value.as_str()),
            _ => None,
        }
    }

    /// Gets a stable string representation of the cell value without applying style-based display formatting.
    pub fn get_string_value(&self) -> Option<&str> {
        self.string_value()
    }

    /// Gets the associated value.
    pub fn raw_string_value(&self) -> String {
        self.as_read().raw_string_value()
    }

    /// Gets the associated value.
    pub fn get_raw_string_value(&self) -> String {
        self.raw_string_value()
    }

    /// Gets the display text generated from the cell value, style, and workbook culture.
    pub fn display_string_value(&self) -> String {
        self.as_read().display_string_value()
    }

    /// Gets the display text generated from the cell value, style, and workbook culture.
    pub fn get_display_string_value(&self) -> String {
        self.display_string_value()
    }

    /// Gets the associated value.
    pub fn formatted_string_value(&self) -> String {
        self.display_string_value()
    }

    /// Gets the associated value.
    pub fn get_formatted_string_value(&self) -> String {
        self.formatted_string_value()
    }

    /// Gets the associated value.
    pub fn style(&self) -> Style {
        self.effective_style_owned()
    }

    /// Gets the associated value.
    pub fn get_style(&self) -> Style {
        self.style()
    }

    /// Gets the associated value.
    pub fn get_style_with_borders(&self, _check_borders: bool) -> Style {
        self.get_style()
    }

    /// Gets the associated value.
    pub fn border(&self) -> Option<&Border> {
        self.worksheet.get_cell_border(self.row, self.column)
    }

    /// Gets the associated value.
    pub fn get_border(&self) -> Option<&Border> {
        self.border()
    }

    /// Gets the associated value.
    pub fn formula_cached_value(&self) -> Option<&CellValue> {
        self.worksheet
            .get_formula_cached_value(self.row, self.column)
    }

    /// Gets the associated value.
    pub fn get_formula_cached_value(&self) -> Option<&CellValue> {
        self.formula_cached_value()
    }

    // --- mutators ---

    /// Sets value.
    pub fn put_value(&mut self, value: CellValue) -> Result<(), CellsError> {
        self.worksheet.set_cell_value(self.row, self.column, value);
        Ok(())
    }

    /// Sets value object.
    pub fn put_value_object(
        &mut self,
        value: impl Into<CellObjectValue>,
    ) -> Result<(), CellsError> {
        match value.into() {
            CellObjectValue::String(value) => self.put_string(value),
            CellObjectValue::Number(value) => self.put_number(value),
            CellObjectValue::Bool(value) => self.put_bool(value),
            CellObjectValue::DateTime(value) => self.put_datetime(value),
            CellObjectValue::Empty => self.clear_value(),
        }
    }

    /// Sets number.
    pub fn put_number(&mut self, value: f64) -> Result<(), CellsError> {
        self.put_value(CellValue::Number(value))
    }

    /// Sets bool.
    pub fn put_bool(&mut self, value: bool) -> Result<(), CellsError> {
        self.put_value(CellValue::Bool(value))
    }

    /// Sets string.
    pub fn put_string(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        self.worksheet
            .set_cell_string(self.row, self.column, value.into());
        Ok(())
    }

    /// Sets value string.
    pub fn put_value_string(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        self.put_string(value)
    }

    /// Sets value i32.
    pub fn put_value_i32(&mut self, value: i32) -> Result<(), CellsError> {
        self.put_number(value as f64)
    }

    /// Sets value u8.
    pub fn put_value_u8(&mut self, value: u8) -> Result<(), CellsError> {
        self.put_number(value as f64)
    }

    /// Sets value i16.
    pub fn put_value_i16(&mut self, value: i16) -> Result<(), CellsError> {
        self.put_number(value as f64)
    }

    /// Sets value i64.
    pub fn put_value_i64(&mut self, value: i64) -> Result<(), CellsError> {
        self.put_number(value as f64)
    }

    /// Sets value f32.
    pub fn put_value_f32(&mut self, value: f32) -> Result<(), CellsError> {
        self.put_number(value as f64)
    }

    /// Sets value f64.
    pub fn put_value_f64(&mut self, value: f64) -> Result<(), CellsError> {
        self.put_number(value)
    }

    /// Sets value decimal.
    pub fn put_value_decimal(&mut self, value: f64) -> Result<(), CellsError> {
        self.put_number(value)
    }

    /// Sets value bool.
    pub fn put_value_bool(&mut self, value: bool) -> Result<(), CellsError> {
        self.put_bool(value)
    }

    /// Sets value char.
    pub fn put_value_char(&mut self, value: char) -> Result<(), CellsError> {
        self.put_string(value.to_string())
    }

    /// Sets date time.
    pub fn put_date_time(&mut self, value: DateTime<Utc>) -> Result<(), CellsError> {
        self.put_datetime(value)
    }

    /// Sets value date time.
    pub fn put_value_date_time(&mut self, value: DateTime<Utc>) -> Result<(), CellsError> {
        self.put_date_time(value)
    }

    /// Sets datetime.
    pub fn put_datetime(&mut self, value: DateTime<Utc>) -> Result<(), CellsError> {
        self.worksheet
            .set_cell_datetime(self.row, self.column, value);
        Ok(())
    }

    /// Sets formula.
    pub fn put_formula(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        self.worksheet
            .set_cell_formula(self.row, self.column, value.into());
        Ok(())
    }

    /// Sets value string converted.
    pub fn put_value_string_converted(
        &mut self,
        value: impl Into<String>,
        is_converted: bool,
    ) -> Result<(), CellsError> {
        self.put_value_string_converted_with_style(value, is_converted, true)
    }

    /// Sets value string converted with style.
    pub fn put_value_string_converted_with_style(
        &mut self,
        value: impl Into<String>,
        is_converted: bool,
        _set_style: bool,
    ) -> Result<(), CellsError> {
        let value = value.into();
        if !is_converted {
            return self.put_string(value);
        }

        if let Some(int_value) = parse_converted_i32(&value) {
            return self.put_value_i32(int_value);
        }
        if let Some(double_value) = parse_converted_f64(&value) {
            return self.put_value_f64(double_value);
        }
        if let Some(bool_value) = parse_converted_bool(&value) {
            return self.put_value_bool(bool_value);
        }
        if let Some(date_time_value) = parse_converted_datetime(&value) {
            return self.put_value_date_time(date_time_value);
        }

        self.put_string(value)
    }

    /// Sets formula with cached value.
    pub fn put_formula_with_cached_value(
        &mut self,
        formula: impl Into<String>,
        cached_value: CellValue,
    ) -> Result<(), CellsError> {
        self.worksheet.set_cell_formula_with_cached_value(
            self.row,
            self.column,
            formula.into(),
            cached_value,
        );
        Ok(())
    }

    /// Sets the associated value.
    pub fn set_style(&mut self, style: CellStyle) -> Result<(), CellsError> {
        self.worksheet.set_cell_style(self.row, self.column, style);
        Ok(())
    }

    /// Sets the associated value.
    pub fn set_style_with_explicit_flag(
        &mut self,
        style: CellStyle,
        _explicit_flag: bool,
    ) -> Result<(), CellsError> {
        self.set_style(style)
    }

    /// Sets the associated value.
    pub fn set_style_with_flag(
        &mut self,
        style: CellStyle,
        flag: StyleFlag,
    ) -> Result<(), CellsError> {
        if flag.get_all() {
            return self.set_style(style);
        }

        let mut target = self.effective_style_owned();
        apply_style_flag(&mut target, &style, &flag);
        self.set_style(target)
    }

    /// Sets the associated value.
    pub fn set_border(&mut self, border: Border) -> Result<(), CellsError> {
        self.worksheet
            .set_cell_border(self.row, self.column, border);
        Ok(())
    }

    /// Applies border line style.
    pub fn apply_border_line_style(&mut self, value: BorderLineStyle) -> Result<(), CellsError> {
        let mut border = self.border().cloned().unwrap_or_default();
        border.set_line_style(value);
        self.set_border(border)
    }

    /// Applies border color.
    pub fn apply_border_color(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        let mut border = self.border().cloned().unwrap_or_default();
        border.set_color(value);
        self.set_border(border)
    }

    /// Clears border.
    pub fn clear_border(&mut self) -> Result<(), CellsError> {
        self.worksheet.cell_borders.remove(&(self.row, self.column));
        Ok(())
    }

    /// Clears style.
    pub fn clear_style(&mut self) -> Result<(), CellsError> {
        self.worksheet.cell_styles.remove(&(self.row, self.column));
        Ok(())
    }

    /// Resets the cell style to the workbook default style.
    pub fn reset_style(&mut self) -> Result<(), CellsError> {
        self.clear_style()
    }

    /// Applies font.
    pub fn apply_font(&mut self, font: Font) -> Result<(), CellsError> {
        self.update_style(|style| style.set_font(font))
    }

    /// Applies fill.
    pub fn apply_fill(&mut self, fill: Fill) -> Result<(), CellsError> {
        self.update_style(|style| style.set_fill(fill))
    }

    /// Applies fill color.
    pub fn apply_fill_color(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        let value = value.into();
        self.update_style(|style| {
            let mut fill = style.get_fill();
            fill.set_foreground_color(value);
            style.set_fill(fill);
        })
    }

    /// Clears fill color.
    pub fn clear_fill_color(&mut self) -> Result<(), CellsError> {
        self.update_style(|style| {
            let mut fill = style.get_fill();
            fill.clear_foreground_color();
            style.set_fill(fill);
        })
    }

    /// Clears fill.
    pub fn clear_fill(&mut self) -> Result<(), CellsError> {
        self.clear_fill_color()
    }

    /// Applies bold.
    pub fn apply_bold(&mut self, value: bool) -> Result<(), CellsError> {
        self.update_style(|style| {
            style.get_font_mut().set_is_bold(value);
        })
    }

    /// Applies italic.
    pub fn apply_italic(&mut self, value: bool) -> Result<(), CellsError> {
        self.update_style(|style| {
            style.get_font_mut().set_is_italic(value);
        })
    }

    /// Clears bold.
    pub fn clear_bold(&mut self) -> Result<(), CellsError> {
        self.apply_bold(false)
    }

    /// Clears italic.
    pub fn clear_italic(&mut self) -> Result<(), CellsError> {
        self.apply_italic(false)
    }

    /// Clears font.
    pub fn clear_font(&mut self) -> Result<(), CellsError> {
        self.clear_bold()?;
        self.clear_italic()
    }

    /// Applies number format.
    pub fn apply_number_format(&mut self, value: impl Into<String>) -> Result<(), CellsError> {
        let value = value.into();
        self.update_style(|style| style.set_number_format(value))
    }

    /// Clears number format.
    pub fn clear_number_format(&mut self) -> Result<(), CellsError> {
        self.update_style(|style| style.clear_number_format())
    }

    /// Applies horizontal alignment.
    pub fn apply_horizontal_alignment(
        &mut self,
        value: HorizontalAlignment,
    ) -> Result<(), CellsError> {
        self.update_style(|style| style.set_horizontal_alignment(value))
    }

    /// Clears horizontal alignment.
    pub fn clear_horizontal_alignment(&mut self) -> Result<(), CellsError> {
        self.update_style(|style| style.clear_horizontal_alignment())
    }

    /// Applies vertical alignment.
    pub fn apply_vertical_alignment(&mut self, value: VerticalAlignment) -> Result<(), CellsError> {
        self.update_style(|style| style.set_vertical_alignment(value))
    }

    /// Clears vertical alignment.
    pub fn clear_vertical_alignment(&mut self) -> Result<(), CellsError> {
        self.update_style(|style| style.clear_vertical_alignment())
    }

    /// Clears alignment.
    pub fn clear_alignment(&mut self) -> Result<(), CellsError> {
        self.clear_horizontal_alignment()?;
        self.clear_vertical_alignment()
    }

    /// Applies text wrap.
    pub fn apply_text_wrap(&mut self, value: bool) -> Result<(), CellsError> {
        self.update_style(|style| style.set_is_text_wrapped(value))
    }

    /// Clears text wrap.
    pub fn clear_text_wrap(&mut self) -> Result<(), CellsError> {
        self.update_style(|style| style.set_is_text_wrapped(false))
    }

    /// Updates the cell style in place using the provided callback.
    pub fn update_style(&mut self, updater: impl FnOnce(&mut CellStyle)) -> Result<(), CellsError> {
        let mut style = self.effective_style_owned();
        updater(&mut style);
        self.worksheet.set_cell_style(self.row, self.column, style);
        Ok(())
    }

    /// Sets the logical cell value.
    pub fn set_value(&mut self, value: CellValue) -> Result<(), CellsError> {
        self.put_value(value)
    }

    /// Clears value.
    pub fn clear_value(&mut self) -> Result<(), CellsError> {
        self.put_value(CellValue::Empty)
    }
}

fn cell_effective_style_owned(worksheet: &Worksheet, row: u32, column: u32) -> CellStyle {
    worksheet
        .get_cell_style(row, column)
        .cloned()
        .unwrap_or_else(|| worksheet.default_style.borrow().clone())
}

fn apply_style_flag(target: &mut CellStyle, style: &CellStyle, flag: &StyleFlag) {
    if flag.get_number_format() {
        if let Some(number_format) = style.get_number_format() {
            target.set_number_format(number_format.to_string());
        } else {
            target.clear_number_format();
        }
    }

    if flag.get_cell_shading() {
        target.pattern = style.pattern;
        target.fill_color = style.fill_color.clone();
        target.background_color = style.background_color.clone();
    }

    if flag.get_font() {
        target.font = style.font.clone();
    } else {
        if flag.get_font_name() {
            target.font.name = style.font.name.clone();
        }
        if flag.get_font_size() {
            target.font.size = style.font.size;
        }
        if flag.get_font_underline() {
            target.font.underline = style.font.underline;
        }
        if flag.get_font_bold() {
            target.font.is_bold = style.font.is_bold;
        }
        if flag.get_font_italic() {
            target.font.is_italic = style.font.is_italic;
        }
        if flag.get_font_strike() {
            target.font.is_strikeout = style.font.is_strikeout;
        }
        if flag.get_font_color() {
            target.font.color = style.font.color.clone();
        }
    }

    if flag.get_borders() {
        target.borders.copy_from(&style.borders);
    } else {
        if flag.get_left_border() {
            target.borders.left.copy_from(&style.borders.left);
        }
        if flag.get_right_border() {
            target.borders.right.copy_from(&style.borders.right);
        }
        if flag.get_top_border() {
            target.borders.top.copy_from(&style.borders.top);
        }
        if flag.get_bottom_border() {
            target.borders.bottom.copy_from(&style.borders.bottom);
        }
        if flag.get_diagonal_up_border() {
            target.borders.diagonal.copy_from(&style.borders.diagonal);
            target.borders.diagonal_up = style.borders.diagonal_up;
        }
        if flag.get_diagonal_down_border() {
            target.borders.diagonal.copy_from(&style.borders.diagonal);
            target.borders.diagonal_down = style.borders.diagonal_down;
        }
    }

    if flag.get_alignments() {
        target.horizontal_alignment = style.horizontal_alignment;
        target.vertical_alignment = style.vertical_alignment;
        target.wrap_text = style.wrap_text;
        target.indent_level = style.indent_level;
        target.text_rotation = style.text_rotation;
        target.reading_order = style.reading_order;
        target.relative_indent = style.relative_indent;
        target.shrink_to_fit = style.shrink_to_fit;
    } else {
        if flag.get_horizontal_alignment() {
            target.horizontal_alignment = style.horizontal_alignment;
        }
        if flag.get_indent() {
            target.indent_level = style.indent_level;
            target.relative_indent = style.relative_indent;
        }
        if flag.get_vertical_alignment() {
            target.vertical_alignment = style.vertical_alignment;
        }
        if flag.get_wrap_text() {
            target.wrap_text = style.wrap_text;
        }
        if flag.get_rotation() {
            target.text_rotation = style.text_rotation;
        }
        if flag.get_text_direction() {
            target.reading_order = style.reading_order;
        }
        if flag.get_shrink_to_fit() {
            target.shrink_to_fit = style.shrink_to_fit;
        }
    }

    if flag.get_locked() {
        target.is_locked = style.is_locked;
    }
    if flag.get_hidden() {
        target.is_hidden = style.is_hidden;
    }
    if flag.get_quote_prefix() {
        target.quote_prefix = style.quote_prefix;
    }
}

fn parse_converted_i32(value: &str) -> Option<i32> {
    value.trim().parse::<i32>().ok()
}

fn parse_converted_f64(value: &str) -> Option<f64> {
    let trimmed = value.trim();
    trimmed.parse::<f64>().ok().or_else(|| {
        let normalized = trimmed.replace(',', "");
        if normalized == trimmed {
            None
        } else {
            normalized.parse::<f64>().ok()
        }
    })
}

fn parse_converted_bool(value: &str) -> Option<bool> {
    let trimmed = value.trim();
    if trimmed.eq_ignore_ascii_case("true") {
        Some(true)
    } else if trimmed.eq_ignore_ascii_case("false") {
        Some(false)
    } else {
        None
    }
}

fn parse_converted_datetime(value: &str) -> Option<DateTime<Utc>> {
    let trimmed = value.trim();
    if let Ok(date_time_value) = chrono::DateTime::parse_from_rfc3339(trimmed) {
        return Some(date_time_value.with_timezone(&Utc));
    }

    const DATE_TIME_FORMATS: &[&str] = &[
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M",
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M",
        "%m/%d/%Y %I:%M:%S %p",
        "%m/%d/%Y %I:%M %p",
        "%m/%d/%Y %H:%M:%S",
        "%m/%d/%Y %H:%M",
    ];
    for format in DATE_TIME_FORMATS {
        if let Ok(naive) = NaiveDateTime::parse_from_str(trimmed, format) {
            return Some(Utc.from_utc_datetime(&naive));
        }
    }

    const DATE_FORMATS: &[&str] = &["%Y-%m-%d", "%m/%d/%Y"];
    for format in DATE_FORMATS {
        if let Ok(date) = NaiveDate::parse_from_str(trimmed, format) {
            if let Some(naive) = date.and_hms_opt(0, 0, 0) {
                return Some(Utc.from_utc_datetime(&naive));
            }
        }
    }

    None
}

fn format_cell_raw_value(value: Option<&CellValue>) -> String {
    match value {
        None | Some(CellValue::Empty) => String::new(),
        Some(CellValue::String(value) | CellValue::Formula(value) | CellValue::Error(value)) => {
            value.clone()
        }
        Some(CellValue::Number(value)) => DisplayTextFormatter::format_string_value(*value),
        Some(CellValue::Bool(value)) => DisplayTextFormatter::format_string_value(*value),
        Some(CellValue::DateTime(value)) => value.to_rfc3339(),
    }
}
