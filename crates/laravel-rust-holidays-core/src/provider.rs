//! Holiday calendar instance and internal provider builder.
//!
//! PHP equivalents: `Yasumi\ProviderInterface` and `Yasumi\Provider\AbstractProvider`.

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;

use crate::calendar::{
    SUNDAY, add_days, calculate_easter, calculate_orthodox_easter, civil_date, last_weekday_of_month,
    nth_weekday_of_month, weekday_sun0,
};
use crate::data::providers::{PROVIDER_SOURCES, WEEKEND_DATA};
use crate::error::HolidaysError;
use crate::filters::{
    BankHolidaysFilter, BetweenFilter, HolidayList, ObservedHolidaysFilter, OfficialHolidaysFilter, OnFilter,
    OtherHolidaysFilter, SeasonalHolidaysFilter,
};
use crate::holiday::{Holiday, HolidayType};
use crate::yasumi::Yasumi;

/// Default weekend weekday indices (Sunday = 0, Saturday = 6).
pub(crate) const DEFAULT_WEEKEND: &[u8] = &[0, 6];

/// Returns the weekend weekday indices (`0 = Sunday` .. `6 = Saturday`) for an ISO 3166-2 code.
///
/// PHP equivalent: `AbstractProvider::WEEKEND_DATA[$id] ?? [0, 6]`.
#[must_use]
pub fn weekend_days_for_iso(iso_code: &str) -> &'static [u8] {
    match WEEKEND_DATA.binary_search_by_key(&iso_code, |&(code, _)| code) {
        Ok(idx) => WEEKEND_DATA[idx].1,
        Err(_) => DEFAULT_WEEKEND,
    }
}

/// Returns the reference source URLs for a canonical provider name.
pub(crate) fn sources_for_provider(provider_name: &str) -> &'static [&'static str] {
    match PROVIDER_SOURCES.binary_search_by_key(&provider_name, |&(name, _)| name) {
        Ok(idx) => PROVIDER_SOURCES[idx].1,
        Err(_) => &[],
    }
}

/// Instantiated holiday calendar for a specific country/sub-region provider, year, and locale.
///
/// PHP equivalent: `Yasumi\ProviderInterface` / `Yasumi\Provider\AbstractProvider`.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct HolidayCalendar {
    provider_name: String,
    iso_code: String,
    year: i32,
    locale: String,
    sources: &'static [&'static str],
    holidays: Vec<Holiday>,
}

impl HolidayCalendar {
    pub(crate) fn from_builder(builder: ProviderBuilder) -> Self {
        let mut holidays = builder.holidays;
        // PHP 8+ uasort is stable: equal dates preserve insertion order.
        holidays.sort_by_key(Holiday::date);
        Self {
            provider_name: builder.provider_name,
            iso_code: builder.iso_code,
            year: builder.year,
            locale: builder.locale,
            sources: builder.sources,
            holidays,
        }
    }

    /// Returns the canonical provider name (for example `"Belgium"` or `"Germany/Bavaria"`).
    #[must_use]
    pub fn provider_name(&self) -> &str {
        &self.provider_name
    }

    /// Returns the ISO 3166-2 identifier of this provider (for example `"BE"` or `"DE-BY"`).
    #[must_use]
    pub fn iso_code(&self) -> &str {
        &self.iso_code
    }

    /// Returns the calendar year.
    ///
    /// PHP equivalent: `ProviderInterface::getYear()`.
    #[must_use]
    pub const fn year(&self) -> i32 {
        self.year
    }

    /// Returns the display locale configured on this calendar.
    #[must_use]
    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// Returns reference source URLs used to define this provider's holidays.
    ///
    /// PHP equivalent: `ProviderInterface::getSources()`.
    #[must_use]
    pub const fn sources(&self) -> &'static [&'static str] {
        self.sources
    }

    /// Returns all holidays sorted chronologically (preserving insertion order for ties).
    ///
    /// PHP equivalent: `ProviderInterface::getHolidays()`.
    #[must_use]
    pub fn holidays(&self) -> &[Holiday] {
        &self.holidays
    }

    /// Returns an iterator over all holidays in chronological order.
    ///
    /// PHP equivalent: `ProviderInterface::getIterator()`.
    pub fn iter(&self) -> std::slice::Iter<'_, Holiday> {
        self.holidays.iter()
    }

    /// Retrieves a holiday by its key (for example `"newYearsDay"` or `"nationalDay"`).
    ///
    /// PHP equivalent: `ProviderInterface::getHoliday($key)`.
    #[must_use]
    pub fn holiday(&self, key: &str) -> Option<&Holiday> {
        self.holidays.iter().find(|h| h.key() == key)
    }

    /// Returns the keys of all holidays in chronological order.
    ///
    /// PHP equivalent: `ProviderInterface::getHolidayNames()`.
    #[must_use]
    pub fn holiday_names(&self) -> Vec<&str> {
        self.holidays.iter().map(Holiday::key).collect()
    }

    /// Returns `(key, date)` pairs for all holidays in chronological order.
    ///
    /// PHP equivalent: `ProviderInterface::getHolidayDates()`.
    #[must_use]
    pub fn holiday_dates(&self) -> Vec<(&str, Date)> {
        self.holidays.iter().map(|h| (h.key(), h.date())).collect()
    }

    /// Returns the number of unique holidays in this calendar, deduplicating substitute holidays
    /// against their substituted holiday key.
    ///
    /// PHP equivalent: `AbstractProvider::count()`.
    #[must_use]
    pub fn count(&self) -> usize {
        let mut keys = BTreeSet::new();
        for h in &self.holidays {
            keys.insert(h.count_key());
        }
        keys.len()
    }

    /// Returns the raw number of holiday entries (including substitute holidays separately).
    #[must_use]
    pub const fn len(&self) -> usize {
        self.holidays.len()
    }

    /// Returns `true` if the calendar contains no holidays.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.holidays.is_empty()
    }

    /// Returns `true` if `date` falls on a holiday defined by this calendar.
    ///
    /// PHP equivalent: `ProviderInterface::isHoliday($date)`.
    #[must_use]
    pub fn is_holiday(&self, date: Date) -> bool {
        self.holidays.iter().any(|h| h.date() == date)
    }

    /// Returns `true` if `date` falls on a weekend day for this provider's country/region.
    ///
    /// PHP equivalent: `ProviderInterface::isWeekendDay($date)`.
    #[must_use]
    pub fn is_weekend_day(&self, date: Date) -> bool {
        let wd = weekday_sun0(date);
        weekend_days_for_iso(&self.iso_code).contains(&wd)
    }

    /// Returns `true` if `date` is neither a holiday nor a weekend day.
    ///
    /// PHP equivalent: `ProviderInterface::isWorkingDay($date)`.
    #[must_use]
    pub fn is_working_day(&self, date: Date) -> bool {
        !self.is_holiday(date) && !self.is_weekend_day(date)
    }

    /// Returns the civil date on which `key` occurs.
    ///
    /// PHP equivalent: `ProviderInterface::whenIs($key)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidArgument`] if `key` is empty, or
    /// [`HolidaysError::HolidayNotFound`] if `key` is not defined for this year.
    pub fn when_is(&self, key: &str) -> Result<Date, HolidaysError> {
        Ok(self.holiday_or_fail(key)?.date())
    }

    /// Returns the weekday index (`0 = Sunday` .. `6 = Saturday`) on which `key` occurs.
    ///
    /// PHP equivalent: `ProviderInterface::whatWeekDayIs($key)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidArgument`] if `key` is empty, or
    /// [`HolidaysError::HolidayNotFound`] if `key` is not defined for this year.
    pub fn what_weekday_is(&self, key: &str) -> Result<u8, HolidaysError> {
        Ok(weekday_sun0(self.holiday_or_fail(key)?.date()))
    }

    /// Returns the next year's occurrence of `key` (`year + 1`), if defined.
    ///
    /// PHP equivalent: `ProviderInterface::next($key)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidArgument`] if `key` is blank, or
    /// [`HolidaysError::InvalidYear`] if `year + 1` exceeds [`crate::YEAR_UPPER_BOUND`].
    pub fn next(&self, key: &str) -> Result<Option<Holiday>, HolidaysError> {
        ensure_non_empty_key(key)?;
        let next_cal = Yasumi::create(&self.provider_name, self.year + 1, Some(&self.locale))?;
        Ok(next_cal.holiday(key).cloned())
    }

    /// Returns the previous year's occurrence of `key` (`year - 1`), if defined.
    ///
    /// PHP equivalent: `ProviderInterface::previous($key)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidArgument`] if `key` is blank, or
    /// [`HolidaysError::InvalidYear`] if `year - 1` is below [`crate::YEAR_LOWER_BOUND`].
    pub fn previous(&self, key: &str) -> Result<Option<Holiday>, HolidaysError> {
        ensure_non_empty_key(key)?;
        let prev_cal = Yasumi::create(&self.provider_name, self.year - 1, Some(&self.locale))?;
        Ok(prev_cal.holiday(key).cloned())
    }

    /// Adds (or replaces by key) a holiday, merging bundled global translations and re-sorting
    /// chronologically.
    ///
    /// PHP equivalent: `ProviderInterface::addHoliday($holiday)`.
    pub fn add_holiday(&mut self, mut holiday: Holiday) {
        holiday.merge_bundled_translations();
        if let Some(pos) = self.holidays.iter().position(|h| h.key() == holiday.key()) {
            self.holidays[pos] = holiday;
        } else {
            self.holidays.push(holiday);
        }
        self.holidays.sort_by_key(Holiday::date);
    }

    /// Removes the holiday with `key`, if present.
    ///
    /// PHP equivalent: `ProviderInterface::removeHoliday($key)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidArgument`] if `key` is blank.
    pub fn remove_holiday(&mut self, key: &str) -> Result<(), HolidaysError> {
        ensure_non_empty_key(key)?;
        self.holidays.retain(|h| h.key() != key);
        Ok(())
    }

    /// Returns all holidays falling between `start` and `end`.
    ///
    /// PHP equivalent: `ProviderInterface::between($startDate, $endDate, $equals = true)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidArgument`] if `start > end`.
    pub fn between(&self, start: Date, end: Date, inclusive: bool) -> Result<HolidayList, HolidaysError> {
        BetweenFilter::apply(&self.holidays, start, end, inclusive)
    }

    /// Returns all holidays falling on `date`.
    ///
    /// PHP equivalent: `ProviderInterface::on($date)`.
    #[must_use]
    pub fn on(&self, date: Date) -> HolidayList {
        OnFilter::apply(&self.holidays, date)
    }

    /// Returns all official holidays (`OfficialHolidaysFilter`).
    #[must_use]
    pub fn official(&self) -> HolidayList {
        OfficialHolidaysFilter::apply(&self.holidays)
    }

    /// Returns all observance holidays (`ObservedHolidaysFilter`).
    #[must_use]
    pub fn observed(&self) -> HolidayList {
        ObservedHolidaysFilter::apply(&self.holidays)
    }

    /// Returns all seasonal holidays (`SeasonalHolidaysFilter`).
    #[must_use]
    pub fn seasonal(&self) -> HolidayList {
        SeasonalHolidaysFilter::apply(&self.holidays)
    }

    /// Returns all bank holidays (`BankHolidaysFilter`).
    #[must_use]
    pub fn bank(&self) -> HolidayList {
        BankHolidaysFilter::apply(&self.holidays)
    }

    /// Returns all `other` holidays (`OtherHolidaysFilter`).
    #[must_use]
    pub fn other(&self) -> HolidayList {
        OtherHolidaysFilter::apply(&self.holidays)
    }

    fn holiday_or_fail(&self, key: &str) -> Result<&Holiday, HolidaysError> {
        ensure_non_empty_key(key)?;
        self.holiday(key).ok_or_else(|| HolidaysError::HolidayNotFound {
            key: key.to_string(),
            year: self.year,
        })
    }
}

impl<'a> IntoIterator for &'a HolidayCalendar {
    type Item = &'a Holiday;
    type IntoIter = std::slice::Iter<'a, Holiday>;

    fn into_iter(self) -> Self::IntoIter {
        self.holidays.iter()
    }
}

fn ensure_non_empty_key(key: &str) -> Result<(), HolidaysError> {
    if key.is_empty() {
        Err(HolidaysError::InvalidArgument {
            message: "Holiday key can not be blank.".to_string(),
        })
    } else {
        Ok(())
    }
}

/// Internal builder used by provider implementations to assemble holidays concisely.
pub(crate) struct ProviderBuilder {
    pub(crate) provider_name: String,
    pub(crate) iso_code: String,
    pub(crate) year: i32,
    pub(crate) locale: String,
    pub(crate) sources: &'static [&'static str],
    pub(crate) holidays: Vec<Holiday>,
    easter_cache: Option<Date>,
    orthodox_easter_cache: Option<Date>,
}

#[allow(dead_code)]
impl ProviderBuilder {
    pub(crate) fn new(provider_name: &str, iso_code: &str, year: i32, locale: &str) -> Self {
        Self {
            provider_name: provider_name.to_string(),
            iso_code: iso_code.to_string(),
            year,
            locale: locale.to_string(),
            sources: sources_for_provider(provider_name),
            holidays: Vec::with_capacity(20),
            easter_cache: None,
            orthodox_easter_cache: None,
        }
    }

    pub(crate) const fn year(&self) -> i32 {
        self.year
    }

    pub(crate) fn easter_date(&mut self) -> Result<Date, HolidaysError> {
        if let Some(d) = self.easter_cache {
            return Ok(d);
        }
        let d = calculate_easter(self.year)?;
        self.easter_cache = Some(d);
        Ok(d)
    }

    pub(crate) fn orthodox_easter_date(&mut self) -> Result<Date, HolidaysError> {
        if let Some(d) = self.orthodox_easter_cache {
            return Ok(d);
        }
        let d = calculate_orthodox_easter(self.year)?;
        self.orthodox_easter_cache = Some(d);
        Ok(d)
    }

    pub(crate) fn add_holiday(&mut self, mut holiday: Holiday) {
        holiday.merge_bundled_translations();
        if let Some(pos) = self.holidays.iter().position(|h| h.key() == holiday.key()) {
            self.holidays[pos] = holiday;
        } else {
            self.holidays.push(holiday);
        }
    }

    pub(crate) fn remove_holiday(&mut self, key: &str) {
        self.holidays.retain(|h| h.key() != key);
    }

    pub(crate) fn get_holiday(&self, key: &str) -> Option<&Holiday> {
        self.holidays.iter().find(|h| h.key() == key)
    }

    pub(crate) fn is_holiday(&self, date: Date) -> bool {
        self.holidays.iter().any(|h| h.date() == date)
    }

    pub(crate) fn sorted_holidays_clone(&self) -> Vec<Holiday> {
        let mut v = self.holidays.clone();
        v.sort_by_key(Holiday::date);
        v
    }

    pub(crate) fn add_custom(&mut self, key: &str, names: &[(&str, &str)], date: Date, ty: HolidayType) {
        let mut map = BTreeMap::new();
        for &(loc, text) in names {
            map.insert(loc.to_string(), text.to_string());
        }
        let h = Holiday::new_validated(key.to_string(), map, date, self.locale.clone(), ty);
        self.add_holiday(h);
    }

    pub(crate) fn add_custom_map(
        &mut self,
        key: &str,
        names: BTreeMap<String, String>,
        date: Date,
        ty: HolidayType,
    ) {
        let h = Holiday::new_validated(key.to_string(), names, date, self.locale.clone(), ty);
        self.add_holiday(h);
    }

    pub(crate) fn add_fixed(
        &mut self,
        key: &str,
        month: u8,
        day: u8,
        names: &[(&str, &str)],
        ty: HolidayType,
    ) -> Result<(), HolidaysError> {
        let d = civil_date(self.year, month, day)?;
        self.add_custom(key, names, d, ty);
        Ok(())
    }

    pub(crate) fn add_substitute(
        &mut self,
        base: Holiday,
        names: &[(&str, &str)],
        date: Date,
        ty: HolidayType,
    ) -> Result<(), HolidaysError> {
        let mut map = BTreeMap::new();
        for &(loc, text) in names {
            map.insert(loc.to_string(), text.to_string());
        }
        let sub = Holiday::substitute_validated(base, map, date, self.locale.clone(), ty)?;
        self.add_holiday(sub);
        Ok(())
    }

    pub(crate) fn add_nth_weekday(
        &mut self,
        key: &str,
        month: u8,
        weekday: u8,
        nth: u8,
        names: &[(&str, &str)],
        ty: HolidayType,
    ) -> Result<(), HolidaysError> {
        let d = nth_weekday_of_month(self.year, month, weekday, nth)?;
        self.add_custom(key, names, d, ty);
        Ok(())
    }

    pub(crate) fn add_last_weekday(
        &mut self,
        key: &str,
        month: u8,
        weekday: u8,
        names: &[(&str, &str)],
        ty: HolidayType,
    ) -> Result<(), HolidaysError> {
        let d = last_weekday_of_month(self.year, month, weekday)?;
        self.add_custom(key, names, d, ty);
        Ok(())
    }

    // --- CommonHolidays shortcuts ---

    pub(crate) fn new_years_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("newYearsDay", 1, 1, &[], ty)
    }

    pub(crate) fn international_workers_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("internationalWorkersDay", 5, 1, &[], ty)
    }

    pub(crate) fn st_martins_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("stMartinsDay", 11, 11, &[], ty)
    }

    pub(crate) fn international_womens_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("internationalWomensDay", 3, 8, &[], ty)
    }

    pub(crate) fn new_years_eve(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("newYearsEve", 12, 31, &[], ty)
    }

    pub(crate) fn valentines_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("valentinesDay", 2, 14, &[], ty)
    }

    pub(crate) fn world_animal_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("worldAnimalDay", 10, 4, &[], ty)
    }

    pub(crate) fn fathers_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_nth_weekday("fathersDay", 6, SUNDAY, 3, &[], ty)
    }

    pub(crate) fn mothers_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_nth_weekday("mothersDay", 5, SUNDAY, 2, &[], ty)
    }

    pub(crate) fn victory_in_europe_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("victoryInEuropeDay", 5, 8, &[], ty)
    }

    pub(crate) fn armistice_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("armisticeDay", 11, 11, &[], ty)
    }

    // --- ChristianHolidays shortcuts ---

    pub(crate) fn epiphany(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("epiphany", 1, 6, &[], ty)
    }

    pub(crate) fn st_josephs_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("stJosephsDay", 3, 19, &[], ty)
    }

    pub(crate) fn annunciation(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("annunciation", 3, 25, &[], ty)
    }

    pub(crate) fn st_georges_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("stGeorgesDay", 4, 23, &[], ty)
    }

    pub(crate) fn st_johns_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("stJohnsDay", 6, 24, &[], ty)
    }

    pub(crate) fn assumption_of_mary(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("assumptionOfMary", 8, 15, &[], ty)
    }

    pub(crate) fn reformation_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("reformationDay", 10, 31, &[], ty)
    }

    pub(crate) fn all_saints_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("allSaintsDay", 11, 1, &[], ty)
    }

    pub(crate) fn immaculate_conception(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("immaculateConception", 12, 8, &[], ty)
    }

    pub(crate) fn christmas_eve(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("christmasEve", 12, 24, &[], ty)
    }

    pub(crate) fn christmas_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("christmasDay", 12, 25, &[], ty)
    }

    pub(crate) fn second_christmas_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("secondChristmasDay", 12, 26, &[], ty)
    }

    pub(crate) fn st_stephens_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        self.add_fixed("stStephensDay", 12, 26, &[], ty)
    }

    pub(crate) fn ash_wednesday(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        let d = add_days(self.easter_date()?, -46)?;
        self.add_custom("ashWednesday", &[], d, ty);
        Ok(())
    }

    pub(crate) fn maundy_thursday(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        let d = add_days(self.easter_date()?, -3)?;
        self.add_custom("maundyThursday", &[], d, ty);
        Ok(())
    }

    pub(crate) fn good_friday(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        let d = add_days(self.easter_date()?, -2)?;
        self.add_custom("goodFriday", &[], d, ty);
        Ok(())
    }

    pub(crate) fn easter(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        let d = self.easter_date()?;
        self.add_custom("easter", &[], d, ty);
        Ok(())
    }

    pub(crate) fn easter_monday(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        let d = add_days(self.easter_date()?, 1)?;
        self.add_custom("easterMonday", &[], d, ty);
        Ok(())
    }

    pub(crate) fn ascension_day(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        let d = add_days(self.easter_date()?, 39)?;
        self.add_custom("ascensionDay", &[], d, ty);
        Ok(())
    }

    pub(crate) fn pentecost(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        let d = add_days(self.easter_date()?, 49)?;
        self.add_custom("pentecost", &[], d, ty);
        Ok(())
    }

    pub(crate) fn pentecost_monday(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        let d = add_days(self.easter_date()?, 50)?;
        self.add_custom("pentecostMonday", &[], d, ty);
        Ok(())
    }

    pub(crate) fn corpus_christi(&mut self, ty: HolidayType) -> Result<(), HolidaysError> {
        let d = add_days(self.easter_date()?, 60)?;
        self.add_custom("corpusChristi", &[], d, ty);
        Ok(())
    }
}
