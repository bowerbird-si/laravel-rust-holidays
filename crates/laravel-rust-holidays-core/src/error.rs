//! Error types for `laravel-rust-holidays-core`.
//!
//! PHP equivalents: `Yasumi\Exception\*` and `\InvalidArgumentException`.

use thiserror::Error;

/// Errors returned by holiday provider construction, lookup, and calendar operations.
///
/// PHP equivalents: `ProviderNotFoundException`, `InvalidYearException`,
/// `UnknownLocaleException`, `HolidayNotFoundException`, `MissingTranslationException`,
/// and `\InvalidArgumentException`.
#[derive(Debug, Clone, Eq, PartialEq, Error)]
#[non_exhaustive]
pub enum HolidaysError {
    /// Requested provider name or ISO 3166-2 code does not match any known provider.
    ///
    /// PHP equivalent: `Yasumi\Exception\ProviderNotFoundException`.
    #[error("Unable to find holiday provider \"{name}\".")]
    ProviderNotFound {
        /// The requested provider name or ISO 3166-2 code.
        name: String,
    },

    /// Requested year is outside Yasumi's supported bounds (`1000..=9999`).
    ///
    /// PHP equivalent: `Yasumi\Exception\InvalidYearException`.
    #[error("Year needs to be between {min} and {max} ({year} given).")]
    InvalidYear {
        /// The supplied year.
        year: i32,
        /// Inclusive lower bound (`1000`).
        min: i32,
        /// Inclusive upper bound (`9999`).
        max: i32,
    },

    /// Requested locale is not in Yasumi's supported locale list.
    ///
    /// PHP equivalent: `Yasumi\Exception\UnknownLocaleException`.
    #[error("Locale \"{locale}\" is not a valid locale.")]
    UnknownLocale {
        /// The invalid locale string.
        locale: String,
    },

    /// Requested holiday key is not defined for the provider's year.
    ///
    /// PHP equivalent: `Yasumi\Exception\HolidayNotFoundException`.
    #[error("Holiday \"{key}\" is not defined for the year {year}.")]
    HolidayNotFound {
        /// The holiday key that was queried.
        key: String,
        /// The calendar year queried.
        year: i32,
    },

    /// No translation was found for any of the requested locales.
    ///
    /// PHP equivalent: `Yasumi\Exception\MissingTranslationException`.
    #[error("Translation for '{key}' not found in locales: {}", locales.join(", "))]
    MissingTranslation {
        /// The holiday key whose name was requested.
        key: String,
        /// The expanded list of locales searched.
        locales: Vec<String>,
    },

    /// An invalid argument was supplied (for example a blank holiday key, a substitute holiday
    /// sharing the same date as its base holiday, or an inverted date range).
    ///
    /// PHP equivalent: `\InvalidArgumentException`.
    #[error("{message}")]
    InvalidArgument {
        /// Explanation of why the argument was rejected.
        message: String,
    },
}
