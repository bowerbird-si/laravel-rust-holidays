//! Holiday and substitute holiday value types.
//!
//! PHP equivalents: `Yasumi\Holiday` and `Yasumi\SubstituteHoliday`.

use std::collections::BTreeMap;
use std::fmt;

use jiff::civil::Date;

use crate::error::HolidaysError;
use crate::translations::{Translations, static_global_translations, validate_locale};

/// Default display locale (`en_US`). PHP equivalent: `Holiday::DEFAULT_LOCALE`.
pub const DEFAULT_LOCALE: &str = "en_US";

/// Pseudo-locale returning the raw holiday key. PHP equivalent: `Holiday::LOCALE_KEY`.
pub const LOCALE_KEY: &str = "_key";

/// Prefix applied to substitute holiday keys.
pub const SUBSTITUTE_PREFIX: &str = "substituteHoliday:";

/// Classification of a holiday.
///
/// PHP equivalents: `Holiday::TYPE_OFFICIAL`, `Holiday::TYPE_OBSERVANCE`,
/// `Holiday::TYPE_SEASON`, `Holiday::TYPE_BANK`, and `Holiday::TYPE_OTHER`.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Ord, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[non_exhaustive]
pub enum HolidayType {
    /// National, federal, or statutory public holiday (`Holiday::TYPE_OFFICIAL`).
    Official,
    /// Cultural, religious, or civic observance (`Holiday::TYPE_OBSERVANCE`).
    Observance,
    /// Seasonal marker such as DST start/end (`Holiday::TYPE_SEASON`).
    Season,
    /// Bank holiday (`Holiday::TYPE_BANK`).
    Bank,
    /// Other holiday classification (`Holiday::TYPE_OTHER`).
    Other,
}

impl HolidayType {
    /// Returns the Yasumi string representation (`"official"`, `"observance"`, `"season"`,
    /// `"bank"`, or `"other"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::Observance => "observance",
            Self::Season => "season",
            Self::Bank => "bank",
            Self::Other => "other",
        }
    }
}

impl fmt::Display for HolidayType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A single holiday or substitute holiday on a DST-free civil calendar date.
///
/// PHP equivalents: `Yasumi\Holiday` and `Yasumi\SubstituteHoliday`.
///
/// `Display` formats the date as `YYYY-MM-DD`, matching `Holiday::__toString()`.
#[derive(Debug, Clone, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Holiday {
    key: String,
    date: Date,
    display_locale: String,
    holiday_type: HolidayType,
    translations: BTreeMap<String, String>,
    substituted_holiday: Option<Box<Holiday>>,
    substitute_patterns: BTreeMap<String, String>,
}

impl Holiday {
    /// Creates a new regular holiday.
    ///
    /// PHP equivalent: `new Holiday($key, $translations, $date, $displayLocale, $type)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidArgument`] if `key` is empty, or
    /// [`HolidaysError::UnknownLocale`] if `display_locale` is not a valid Yasumi locale.
    pub fn new(
        key: impl Into<String>,
        translations: BTreeMap<String, String>,
        date: Date,
        display_locale: impl Into<String>,
        holiday_type: HolidayType,
    ) -> Result<Self, HolidaysError> {
        let key = key.into();
        if key.is_empty() {
            return Err(HolidaysError::InvalidArgument {
                message: "Holiday name can not be blank.".to_string(),
            });
        }
        let display_locale = display_locale.into();
        validate_locale(&display_locale)?;

        Ok(Self {
            key,
            date,
            display_locale,
            holiday_type,
            translations,
            substituted_holiday: None,
            substitute_patterns: BTreeMap::new(),
        })
    }

    /// Creates a new substitute holiday given in lieu of `substituted_holiday`.
    ///
    /// PHP equivalent: `new SubstituteHoliday($substitutedHoliday, $names, $date, $displayLocale, $type)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidArgument`] if `date` equals `substituted_holiday.date()`,
    /// or [`HolidaysError::UnknownLocale`] if `display_locale` is invalid.
    pub fn substitute(
        substituted_holiday: Holiday,
        names: BTreeMap<String, String>,
        date: Date,
        display_locale: impl Into<String>,
        holiday_type: HolidayType,
    ) -> Result<Self, HolidaysError> {
        if date == substituted_holiday.date() {
            return Err(HolidaysError::InvalidArgument {
                message: "Date must differ from the substituted holiday".to_string(),
            });
        }
        let display_locale = display_locale.into();
        validate_locale(&display_locale)?;
        let key = format!("{SUBSTITUTE_PREFIX}{}", substituted_holiday.key());

        Ok(Self {
            key,
            date,
            display_locale,
            holiday_type,
            translations: names,
            substituted_holiday: Some(Box::new(substituted_holiday)),
            substitute_patterns: BTreeMap::new(),
        })
    }

    /// Internal fast constructor for providers where `key` and `display_locale` are already validated.
    pub(crate) fn new_validated(
        key: String,
        translations: BTreeMap<String, String>,
        date: Date,
        display_locale: String,
        holiday_type: HolidayType,
    ) -> Self {
        Self {
            key,
            date,
            display_locale,
            holiday_type,
            translations,
            substituted_holiday: None,
            substitute_patterns: BTreeMap::new(),
        }
    }

    /// Internal fast constructor for substitute holidays in providers.
    pub(crate) fn substitute_validated(
        substituted_holiday: Holiday,
        names: BTreeMap<String, String>,
        date: Date,
        display_locale: String,
        holiday_type: HolidayType,
    ) -> Result<Self, HolidaysError> {
        if date == substituted_holiday.date() {
            return Err(HolidaysError::InvalidArgument {
                message: "Date must differ from the substituted holiday".to_string(),
            });
        }
        let key = format!("{SUBSTITUTE_PREFIX}{}", substituted_holiday.key());
        Ok(Self {
            key,
            date,
            display_locale,
            holiday_type,
            translations: names,
            substituted_holiday: Some(Box::new(substituted_holiday)),
            substitute_patterns: BTreeMap::new(),
        })
    }

    /// Returns the holiday key (for example `"newYearsDay"` or `"substituteHoliday:independenceDay"`).
    ///
    /// PHP equivalent: `Holiday::getKey()`.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Returns the DST-free civil date of this holiday.
    #[must_use]
    pub const fn date(&self) -> Date {
        self.date
    }

    /// Returns the holiday type.
    ///
    /// PHP equivalent: `Holiday::getType()`.
    #[must_use]
    pub const fn holiday_type(&self) -> HolidayType {
        self.holiday_type
    }

    /// Returns the display locale configured on this holiday.
    #[must_use]
    pub fn display_locale(&self) -> &str {
        &self.display_locale
    }

    /// Returns the translations map stored on this holiday.
    #[must_use]
    pub const fn translations(&self) -> &BTreeMap<String, String> {
        &self.translations
    }

    /// Returns `true` if this holiday is a substitute holiday.
    #[must_use]
    pub const fn is_substitute(&self) -> bool {
        self.substituted_holiday.is_some()
    }

    /// Returns the original holiday being substituted, if this is a substitute holiday.
    ///
    /// PHP equivalent: `SubstituteHoliday::getSubstitutedHoliday()`.
    #[must_use]
    pub fn substituted_holiday(&self) -> Option<&Holiday> {
        self.substituted_holiday.as_deref()
    }

    /// Returns the canonical deduplication key used by `count()`: for a substitute holiday,
    /// this is the substituted holiday's key; otherwise this holiday's own key.
    #[must_use]
    pub(crate) fn count_key(&self) -> &str {
        match &self.substituted_holiday {
            Some(base) => base.key(),
            None => self.key(),
        }
    }

    /// Merges global translations into this holiday while keeping local translations preferred.
    ///
    /// PHP equivalent: `Holiday::mergeGlobalTranslations($globalTranslations)` and
    /// `SubstituteHoliday::mergeGlobalTranslations($globalTranslations)`.
    pub fn merge_global_translations(&mut self, global: &Translations) {
        if let Some(sub) = self.substituted_holiday.as_mut() {
            self.substitute_patterns = global
                .get_translations("substituteHoliday")
                .cloned()
                .unwrap_or_default();
            sub.merge_global_translations(global);
        }

        if let Some(global_map) = global.get_translations(&self.key) {
            for (loc, text) in global_map {
                self.translations
                    .entry(loc.clone())
                    .or_insert_with(|| text.clone());
            }
        }
    }

    /// Fast internal merge directly against the bundled static global tables.
    pub(crate) fn merge_bundled_translations(&mut self) {
        if let Some(sub) = self.substituted_holiday.as_mut() {
            for &(loc, pat) in static_global_translations("substituteHoliday") {
                self.substitute_patterns
                    .entry(loc.to_string())
                    .or_insert_with(|| pat.to_string());
            }
            sub.merge_bundled_translations();
        }

        for &(loc, text) in static_global_translations(&self.key) {
            self.translations
                .entry(loc.to_string())
                .or_insert_with(|| text.to_string());
        }
    }

    /// Returns the localized name using the holiday's display locale, falling back to
    /// `en_US`, `en`, and finally the holiday key (`_key`).
    ///
    /// PHP equivalent: `Holiday::getName()` / `SubstituteHoliday::getName()`.
    #[must_use]
    pub fn name(&self) -> String {
        self.resolve_name(None).unwrap_or_else(|_| self.key.clone())
    }

    /// Returns the localized name by searching `locales` in order (expanding parent locales such
    /// as `ca_ES_VALENCIA -> ca_ES -> ca`).
    ///
    /// For a regular holiday, passing an empty slice falls back to the display locale, `en_US`,
    /// `en`, and `_key` (matching PHP `Holiday::getName([])`). For a substitute holiday, passing an
    /// explicit empty slice matches PHP `SubstituteHoliday::getName([])`, which searches `en_US`,
    /// `en`, and `_key` on explicit override names before falling back to the display locale's
    /// substitute pattern.
    ///
    /// PHP equivalent: `Holiday::getName($locales)` / `SubstituteHoliday::getName($locales)`.
    ///
    /// # Errors
    ///
    /// For a regular holiday, returns [`HolidaysError::MissingTranslation`] when none of the
    /// expanded locales have a translation and `_key` is not in `locales`.
    pub fn name_in(&self, locales: &[&str]) -> Result<String, HolidaysError> {
        self.resolve_name(Some(locales))
    }

    fn resolve_name(&self, locales: Option<&[&str]>) -> Result<String, HolidaysError> {
        if let Some(base) = &self.substituted_holiday {
            // Match SubstituteHoliday::getName($locales):
            // $lookupLocales = null === $locales ? null : [...$locales, DEFAULT_LOCALE, LOCALE_KEY];
            let lookup_vec: Vec<&str>;
            let lookup: Option<&[&str]> = match locales {
                None => None,
                Some(locs) => {
                    lookup_vec = locs.iter().copied().chain([DEFAULT_LOCALE, LOCALE_KEY]).collect();
                    Some(&lookup_vec)
                }
            };

            let direct = self.resolve_own_name(lookup)?;
            if direct != self.key {
                return Ok(direct);
            }

            for loc in self.expand_locales(locales) {
                if let Some(pattern) = self.substitute_patterns.get(&loc)
                    && !pattern.is_empty()
                {
                    let base_name = base.resolve_name(lookup)?;
                    return Ok(pattern.replace("{0}", &base_name));
                }
            }

            return Ok(direct);
        }

        self.resolve_own_name(locales)
    }

    fn resolve_own_name(&self, locales: Option<&[&str]>) -> Result<String, HolidaysError> {
        let expanded = self.expand_locales(locales);
        for loc in &expanded {
            if loc == LOCALE_KEY {
                return Ok(self.key.clone());
            }
            if let Some(text) = self.translations.get(loc) {
                return Ok(text.clone());
            }
        }
        Err(HolidaysError::MissingTranslation {
            key: self.key.clone(),
            locales: expanded,
        })
    }

    /// Expands locale tags into fallback order, matching `Holiday::getLocales()`.
    fn expand_locales(&self, locales: Option<&[&str]>) -> Vec<String> {
        let (input, mut expanded): (Vec<&str>, Vec<String>) = match locales {
            Some(locs) if !locs.is_empty() => (locs.to_vec(), Vec::new()),
            _ => (
                vec![self.display_locale.as_str()],
                vec![
                    LOCALE_KEY.to_string(),
                    "en".to_string(),
                    DEFAULT_LOCALE.to_string(),
                ],
            ),
        };

        for &locale in input.iter().rev() {
            let mut parts = locale.split('_').filter(|s| !s.is_empty());
            let Some(first) = parts.next() else {
                continue;
            };
            let mut parent = first.to_string();
            for child in parts {
                expanded.push(parent.clone());
                parent.push('_');
                parent.push_str(child);
            }
            expanded.push(locale.to_string());
        }

        expanded.reverse();
        expanded
    }
}

impl fmt::Display for Holiday {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02}",
            self.date.year(),
            self.date.month(),
            self.date.day()
        )
    }
}

/// Convenience builder/wrapper mirroring PHP's `Yasumi\SubstituteHoliday`.
///
/// Converts directly into [`Holiday`] via [`From<SubstituteHoliday> for Holiday`].
#[derive(Debug, Clone, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SubstituteHoliday(Holiday);

impl SubstituteHoliday {
    /// Creates a new substitute holiday in lieu of `substituted_holiday`.
    ///
    /// PHP equivalent: `new SubstituteHoliday($substitutedHoliday, $names, $date, $displayLocale, $type)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidArgument`] if `date` equals `substituted_holiday.date()`,
    /// or [`HolidaysError::UnknownLocale`] if `display_locale` is invalid.
    pub fn new(
        substituted_holiday: Holiday,
        names: BTreeMap<String, String>,
        date: Date,
        display_locale: impl Into<String>,
        holiday_type: HolidayType,
    ) -> Result<Self, HolidaysError> {
        Holiday::substitute(substituted_holiday, names, date, display_locale, holiday_type).map(Self)
    }

    /// Returns the underlying [`Holiday`].
    #[must_use]
    pub const fn as_holiday(&self) -> &Holiday {
        &self.0
    }

    /// Consumes this wrapper and returns the underlying [`Holiday`].
    #[must_use]
    pub fn into_holiday(self) -> Holiday {
        self.0
    }

    /// Returns the original holiday being substituted.
    ///
    /// PHP equivalent: `SubstituteHoliday::getSubstitutedHoliday()`.
    #[must_use]
    pub fn substituted_holiday(&self) -> Option<&Holiday> {
        self.0.substituted_holiday()
    }
}

impl From<SubstituteHoliday> for Holiday {
    fn from(value: SubstituteHoliday) -> Self {
        value.0
    }
}

impl fmt::Display for SubstituteHoliday {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
