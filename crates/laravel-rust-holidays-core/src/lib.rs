//! Framework-free public holiday calculator ported from `azuyalabs/yasumi` 2.13.0.
//!
//! Provides the [`Yasumi`] factory, [`Holiday`] and [`SubstituteHoliday`] types, all 160 country
//! and sub-region holiday providers, movable-feast and astronomical/lunar helpers in [`calendar`],
//! composable holiday filters in [`filters`], and bundled translations in [`Translations`].
//!
//! Upstream: <https://github.com/azuyalabs/yasumi>
//!
//! ```
//! use laravel_rust_holidays_core::{HolidayType, Yasumi};
//!
//! let belgium = Yasumi::create("Belgium", 2026, Some("nl_BE"))?;
//! assert_eq!(belgium.count(), 12);
//! let national = belgium.holiday("nationalDay");
//! assert_eq!(national.map(|h| h.name()), Some("Nationale feestdag".to_string()));
//! assert_eq!(national.map(|h| h.holiday_type()), Some(HolidayType::Official));
//! # Ok::<(), laravel_rust_holidays_core::HolidaysError>(())
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod calendar;
mod data;
mod error;
pub mod filters;
mod holiday;
mod provider;
mod providers;
mod translations;
mod yasumi;

pub use jiff;

pub use error::HolidaysError;
pub use filters::{
    BankHolidaysFilter, BetweenFilter, HolidayList, ObservedHolidaysFilter, OfficialHolidaysFilter, OnFilter,
    OtherHolidaysFilter, SeasonalHolidaysFilter,
};
pub use holiday::{DEFAULT_LOCALE, Holiday, HolidayType, LOCALE_KEY, SUBSTITUTE_PREFIX, SubstituteHoliday};
pub use provider::{HolidayCalendar, weekend_days_for_iso};
pub use translations::{Translations, is_valid_locale, validate_locale};
pub use yasumi::{YEAR_LOWER_BOUND, YEAR_UPPER_BOUND, Yasumi};
