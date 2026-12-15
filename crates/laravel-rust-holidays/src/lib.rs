//! Rust port of `azuyalabs/yasumi`: public holidays, movable feasts, filters, working-day
//! calculations, validation rules, and Blade helpers for Laravel for Rust.
//!
//! Upstream: <https://github.com/azuyalabs/yasumi>
//!
//! ```
//! use laravel_rust_holidays::{Holidays, jiff::civil::date};
//!
//! let holidays = Holidays::new("BE", "nl_BE")?;
//! assert!(holidays.is_holiday(date(2026, 7, 21))?);
//! assert_eq!(
//!     holidays.holiday_name(date(2026, 7, 21))?,
//!     Some("Nationale feestdag".to_string())
//! );
//! assert_eq!(
//!     holidays.next_working_day(date(2026, 7, 20), 1)?,
//!     date(2026, 7, 22)
//! );
//! # Ok::<(), laravel_rust_holidays::HolidaysError>(())
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(feature = "oxblade")]
pub mod blade;
mod config;
pub mod helpers;
mod provider;
mod rules;
mod service;

pub use config::{DEFAULT_PROVIDER, HolidaysConfig};
pub use laravel_rust_holidays_core::{
    BankHolidaysFilter, BetweenFilter, DEFAULT_LOCALE, Holiday, HolidayCalendar, HolidayList, HolidayType,
    HolidaysError, LOCALE_KEY, ObservedHolidaysFilter, OfficialHolidaysFilter, OnFilter, OtherHolidaysFilter,
    SUBSTITUTE_PREFIX, SeasonalHolidaysFilter, SubstituteHoliday, Translations, YEAR_LOWER_BOUND,
    YEAR_UPPER_BOUND, Yasumi, calendar, filters, is_valid_locale, jiff, validate_locale,
    weekend_days_for_iso,
};
pub use provider::HolidaysServiceProvider;
pub use rules::{
    DEFAULT_HOLIDAY_DATE_MESSAGE, DEFAULT_NOT_HOLIDAY_MESSAGE, DEFAULT_WORKING_DAY_MESSAGE, HolidayDate,
    NotHoliday, WorkingDay,
};
pub use service::{Holidays, resolve_provider_name};

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_holidays::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
