use super::*;
use chrono::Duration;
use chrono::NaiveDate;
use chrono::NaiveDateTime;

pub(crate) struct DateSerialConverter;

impl DateSerialConverter {
    fn midnight_utc(year: i32, month: u32, day: u32) -> NaiveDateTime {
        let Some(date) = NaiveDate::from_ymd_opt(year, month, day) else {
            unreachable!("built-in excel epoch date should always be valid");
        };
        let Some(datetime) = date.and_hms_opt(0, 0, 0) else {
            unreachable!("built-in excel epoch time should always be valid");
        };
        datetime
    }

    fn excel_epoch() -> NaiveDateTime {
        Self::midnight_utc(1899, 12, 31)
    }

    fn excel_epoch_for(date_system: DateSystem) -> NaiveDateTime {
        match date_system {
            DateSystem::Windows1900 => Self::excel_epoch(),
            DateSystem::Mac1904 => Self::midnight_utc(1904, 1, 1),
        }
    }

    pub(crate) fn to_serial(value: DateTime<Utc>, date_system: DateSystem) -> f64 {
        let epoch = Self::excel_epoch_for(date_system);
        let duration = value.naive_utc() - epoch;
        let micros = duration
            .num_microseconds()
            .expect("excel datetime span should fit in i64 microseconds");
        let mut serial = micros as f64 / 86_400_000_000.0;
        if date_system == DateSystem::Windows1900 && serial >= 60.0 {
            serial += 1.0;
        }
        serial
    }

    pub(crate) fn from_serial(
        serial: f64,
        date_system: DateSystem,
    ) -> Result<DateTime<Utc>, CellsError> {
        let adjusted = if date_system == DateSystem::Windows1900 && serial >= 60.0 {
            serial - 1.0
        } else {
            serial
        };
        let micros = normalize_near_second_boundary((adjusted * 86_400_000_000.0).round() as i64);
        let dt = Self::excel_epoch_for(date_system)
            .checked_add_signed(Duration::microseconds(micros))
            .ok_or_else(|| {
                CellsError::InvalidInput(format!("Date serial out of range: {serial}"))
            })?;
        Ok(DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc))
    }
}

fn normalize_near_second_boundary(micros: i64) -> i64 {
    let remainder = micros.rem_euclid(1_000_000);
    if remainder <= 1 {
        micros - remainder
    } else if remainder >= 999_999 {
        micros + (1_000_000 - remainder)
    } else {
        micros
    }
}

pub(crate) fn excel_serial_from_datetime(value: DateTime<Utc>, date_system: DateSystem) -> f64 {
    DateSerialConverter::to_serial(value, date_system)
}

pub(crate) fn datetime_from_excel_serial(
    serial: f64,
    date_system: DateSystem,
) -> Result<DateTime<Utc>, CellsError> {
    DateSerialConverter::from_serial(serial, date_system)
}
