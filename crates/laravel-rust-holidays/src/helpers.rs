//! Blade-friendly free helper functions for views and controllers.

use jiff::civil::Date;
use laravel_rust_holidays_core::{DEFAULT_LOCALE, HolidaysError};

use crate::service::Holidays;

/// Returns `true` if `date` is a holiday for `provider_or_iso` (canonical name or ISO 3166-2 code).
///
/// # Errors
///
/// Returns an error if `provider_or_iso` is unknown or `date.year()` is outside `1000..=9999`.
pub fn is_holiday(provider_or_iso: &str, date: Date) -> Result<bool, HolidaysError> {
    Holidays::new(provider_or_iso, DEFAULT_LOCALE)?.is_holiday(date)
}

/// Returns `true` if `date` is a working day (neither holiday nor weekend) for `provider_or_iso`.
///
/// # Errors
///
/// Returns an error if `provider_or_iso` is unknown or `date.year()` is outside `1000..=9999`.
pub fn is_working_day(provider_or_iso: &str, date: Date) -> Result<bool, HolidaysError> {
    Holidays::new(provider_or_iso, DEFAULT_LOCALE)?.is_working_day(date)
}

/// Returns the localized name of the first holiday falling on `date` for `provider_or_iso`, or
/// `None` when `date` is not a holiday.
///
/// # Errors
///
/// Returns an error if `provider_or_iso`, `locale`, or `date.year()` is invalid.
pub fn holiday_name(
    provider_or_iso: &str,
    date: Date,
    locale: Option<&str>,
) -> Result<Option<String>, HolidaysError> {
    Holidays::new(provider_or_iso, locale.unwrap_or(DEFAULT_LOCALE))?.holiday_name(date)
}

/// Finds the `working_days`-th working day after `start_date` for `provider_or_iso`.
///
/// # Errors
///
/// Returns an error if `provider_or_iso` is unknown or traversal leaves `1000..=9999`.
pub fn next_working_day(
    provider_or_iso: &str,
    start_date: Date,
    working_days: u32,
) -> Result<Date, HolidaysError> {
    Holidays::new(provider_or_iso, DEFAULT_LOCALE)?.next_working_day(start_date, working_days)
}

/// Finds the `working_days`-th working day before `start_date` for `provider_or_iso`.
///
/// # Errors
///
/// Returns an error if `provider_or_iso` is unknown or traversal leaves `1000..=9999`.
pub fn prev_working_day(
    provider_or_iso: &str,
    start_date: Date,
    working_days: u32,
) -> Result<Date, HolidaysError> {
    Holidays::new(provider_or_iso, DEFAULT_LOCALE)?.prev_working_day(start_date, working_days)
}
