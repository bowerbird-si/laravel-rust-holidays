//! Global and custom holiday translation tables.
//!
//! PHP equivalents: `Yasumi\Translations` and `Yasumi\TranslationsInterface`.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::data::locales::AVAILABLE_LOCALES;
use crate::data::translations::GLOBAL_TRANSLATIONS;
use crate::error::HolidaysError;

/// Returns `true` if `locale` is one of Yasumi's supported locales.
#[must_use]
pub fn is_valid_locale(locale: &str) -> bool {
    AVAILABLE_LOCALES.binary_search(&locale).is_ok()
}

/// Validates that `locale` is a known Yasumi locale.
///
/// # Errors
///
/// Returns [`HolidaysError::UnknownLocale`] if `locale` is not in [`crate::Yasumi::available_locales`].
pub fn validate_locale(locale: &str) -> Result<(), HolidaysError> {
    if is_valid_locale(locale) {
        Ok(())
    } else {
        Err(HolidaysError::UnknownLocale {
            locale: locale.to_string(),
        })
    }
}

/// Collection of localized holiday names keyed by holiday key and locale.
///
/// PHP equivalent: `Yasumi\Translations`.
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct Translations {
    entries: BTreeMap<String, BTreeMap<String, String>>,
}

impl Translations {
    /// Creates an empty translation table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a shared reference to the bundled global Yasumi translations
    /// (loaded once from the generated data tables for all 97 global holiday keys).
    #[must_use]
    pub fn global() -> &'static Self {
        static GLOBAL: OnceLock<Translations> = OnceLock::new();
        GLOBAL.get_or_init(|| {
            let mut entries = BTreeMap::new();
            for &(key, map) in GLOBAL_TRANSLATIONS {
                let mut locales = BTreeMap::new();
                for &(loc, text) in map {
                    locales.insert(loc.to_string(), text.to_string());
                }
                entries.insert(key.to_string(), locales);
            }
            Self { entries }
        })
    }

    /// Adds or replaces a translation for `key` in `locale`.
    ///
    /// PHP equivalent: `Translations::addTranslation($key, $locale, $translation)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::UnknownLocale`] when `locale` is not a valid Yasumi locale.
    pub fn add_translation(
        &mut self,
        key: impl Into<String>,
        locale: impl Into<String>,
        translation: impl Into<String>,
    ) -> Result<(), HolidaysError> {
        let locale = locale.into();
        validate_locale(&locale)?;
        self.entries
            .entry(key.into())
            .or_default()
            .insert(locale, translation.into());
        Ok(())
    }

    /// Returns the translation for `key` in `locale`, if present.
    ///
    /// PHP equivalent: `Translations::getTranslation($key, $locale)`.
    #[must_use]
    pub fn get_translation(&self, key: &str, locale: &str) -> Option<&str> {
        self.entries
            .get(key)
            .and_then(|map| map.get(locale))
            .map(String::as_str)
    }

    /// Returns all translations for `key`, if any exist.
    ///
    /// PHP equivalent: `Translations::getTranslations($key)`.
    #[must_use]
    pub fn get_translations(&self, key: &str) -> Option<&BTreeMap<String, String>> {
        self.entries.get(key)
    }

    /// Returns all holiday keys present in this table.
    #[must_use]
    pub fn keys(&self) -> Vec<&str> {
        self.entries.keys().map(String::as_str).collect()
    }
}

/// Looks up bundled global translations directly from the static table without allocation.
pub(crate) fn static_global_translations(key: &str) -> &'static [(&'static str, &'static str)] {
    match GLOBAL_TRANSLATIONS.binary_search_by_key(&key, |&(k, _)| k) {
        Ok(idx) => GLOBAL_TRANSLATIONS[idx].1,
        Err(_) => &[],
    }
}
