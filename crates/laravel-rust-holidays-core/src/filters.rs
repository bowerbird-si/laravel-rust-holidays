//! Holiday list and composable filters.
//!
//! PHP equivalents: `Yasumi\Filters\AbstractFilter`, `OfficialHolidaysFilter`,
//! `ObservedHolidaysFilter`, `SeasonalHolidaysFilter`, `BankHolidaysFilter`,
//! `OtherHolidaysFilter`, `BetweenFilter`, and `OnFilter`.

use std::collections::BTreeSet;

use jiff::civil::Date;

use crate::error::HolidaysError;
use crate::holiday::{Holiday, HolidayType};

/// A filtered, chronologically ordered collection of [`Holiday`] entries.
///
/// Mirrors PHP's `Yasumi\Filters\AbstractFilter`: [`Self::count`] counts unique holidays by
/// deduplicating any [`SubstituteHoliday`](crate::SubstituteHoliday) against its substituted base
/// holiday, while [`Self::len`] returns the raw number of entries.
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct HolidayList {
    holidays: Vec<Holiday>,
}

impl HolidayList {
    /// Creates a new `HolidayList` from an ordered vector of holidays.
    #[must_use]
    pub const fn new(holidays: Vec<Holiday>) -> Self {
        Self { holidays }
    }

    /// Returns the raw number of holiday entries (counting substitute holidays separately).
    #[must_use]
    pub const fn len(&self) -> usize {
        self.holidays.len()
    }

    /// Returns `true` if there are no holidays in this list.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.holidays.is_empty()
    }

    /// Returns the number of unique holidays, deduplicating substitute holidays against their
    /// substituted holiday key.
    ///
    /// PHP equivalent: `AbstractFilter::count()`.
    #[must_use]
    pub fn count(&self) -> usize {
        let mut keys = BTreeSet::new();
        for h in &self.holidays {
            keys.insert(h.count_key());
        }
        keys.len()
    }

    /// Returns the holidays as a slice.
    #[must_use]
    pub fn as_slice(&self) -> &[Holiday] {
        &self.holidays
    }

    /// Returns an iterator over the holidays.
    pub fn iter(&self) -> std::slice::Iter<'_, Holiday> {
        self.holidays.iter()
    }

    /// Consumes the list and returns the inner `Vec<Holiday>`.
    #[must_use]
    pub fn into_vec(self) -> Vec<Holiday> {
        self.holidays
    }

    /// Keeps only official holidays (`OfficialHolidaysFilter`).
    #[must_use]
    pub fn official(&self) -> Self {
        OfficialHolidaysFilter::apply(&self.holidays)
    }

    /// Keeps only observance holidays (`ObservedHolidaysFilter`).
    #[must_use]
    pub fn observed(&self) -> Self {
        ObservedHolidaysFilter::apply(&self.holidays)
    }

    /// Keeps only seasonal holidays (`SeasonalHolidaysFilter`).
    #[must_use]
    pub fn seasonal(&self) -> Self {
        SeasonalHolidaysFilter::apply(&self.holidays)
    }

    /// Keeps only bank holidays (`BankHolidaysFilter`).
    #[must_use]
    pub fn bank(&self) -> Self {
        BankHolidaysFilter::apply(&self.holidays)
    }

    /// Keeps only `other` holidays (`OtherHolidaysFilter`).
    #[must_use]
    pub fn other(&self) -> Self {
        OtherHolidaysFilter::apply(&self.holidays)
    }

    /// Keeps holidays between `start` and `end` (`BetweenFilter`).
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidArgument`] if `start > end`.
    pub fn between(&self, start: Date, end: Date, inclusive: bool) -> Result<Self, HolidaysError> {
        BetweenFilter::apply(&self.holidays, start, end, inclusive)
    }

    /// Keeps holidays falling on `date` (`OnFilter`).
    #[must_use]
    pub fn on(&self, date: Date) -> Self {
        OnFilter::apply(&self.holidays, date)
    }
}

impl IntoIterator for HolidayList {
    type Item = Holiday;
    type IntoIter = std::vec::IntoIter<Holiday>;

    fn into_iter(self) -> Self::IntoIter {
        self.holidays.into_iter()
    }
}

impl<'a> IntoIterator for &'a HolidayList {
    type Item = &'a Holiday;
    type IntoIter = std::slice::Iter<'a, Holiday>;

    fn into_iter(self) -> Self::IntoIter {
        self.holidays.iter()
    }
}

/// Filter selecting [`HolidayType::Official`] holidays.
///
/// PHP equivalent: `Yasumi\Filters\OfficialHolidaysFilter`.
#[derive(Debug, Clone, Copy, Default)]
pub struct OfficialHolidaysFilter;

impl OfficialHolidaysFilter {
    /// Filters `holidays` to official holidays.
    #[must_use]
    pub fn apply(holidays: &[Holiday]) -> HolidayList {
        filter_by_type(holidays, HolidayType::Official)
    }
}

/// Filter selecting [`HolidayType::Observance`] holidays.
///
/// PHP equivalent: `Yasumi\Filters\ObservedHolidaysFilter`.
#[derive(Debug, Clone, Copy, Default)]
pub struct ObservedHolidaysFilter;

impl ObservedHolidaysFilter {
    /// Filters `holidays` to observance holidays.
    #[must_use]
    pub fn apply(holidays: &[Holiday]) -> HolidayList {
        filter_by_type(holidays, HolidayType::Observance)
    }
}

/// Filter selecting [`HolidayType::Season`] holidays.
///
/// PHP equivalent: `Yasumi\Filters\SeasonalHolidaysFilter`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SeasonalHolidaysFilter;

impl SeasonalHolidaysFilter {
    /// Filters `holidays` to seasonal holidays.
    #[must_use]
    pub fn apply(holidays: &[Holiday]) -> HolidayList {
        filter_by_type(holidays, HolidayType::Season)
    }
}

/// Filter selecting [`HolidayType::Bank`] holidays.
///
/// PHP equivalent: `Yasumi\Filters\BankHolidaysFilter`.
#[derive(Debug, Clone, Copy, Default)]
pub struct BankHolidaysFilter;

impl BankHolidaysFilter {
    /// Filters `holidays` to bank holidays.
    #[must_use]
    pub fn apply(holidays: &[Holiday]) -> HolidayList {
        filter_by_type(holidays, HolidayType::Bank)
    }
}

/// Filter selecting [`HolidayType::Other`] holidays.
///
/// PHP equivalent: `Yasumi\Filters\OtherHolidaysFilter`.
#[derive(Debug, Clone, Copy, Default)]
pub struct OtherHolidaysFilter;

impl OtherHolidaysFilter {
    /// Filters `holidays` to `other` holidays.
    #[must_use]
    pub fn apply(holidays: &[Holiday]) -> HolidayList {
        filter_by_type(holidays, HolidayType::Other)
    }
}

/// Filter selecting holidays falling within a civil date range.
///
/// PHP equivalent: `Yasumi\Filters\BetweenFilter`.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct BetweenFilter {
    start: Date,
    end: Date,
    inclusive: bool,
}

impl BetweenFilter {
    /// Constructs a new `BetweenFilter`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidArgument`] if `start > end`.
    pub fn new(start: Date, end: Date, inclusive: bool) -> Result<Self, HolidaysError> {
        if start > end {
            return Err(HolidaysError::InvalidArgument {
                message: "Start date must be a date before the end date.".to_string(),
            });
        }
        Ok(Self {
            start,
            end,
            inclusive,
        })
    }

    /// Applies this filter to `holidays`.
    #[must_use]
    pub fn filter(&self, holidays: &[Holiday]) -> HolidayList {
        let matched = holidays
            .iter()
            .filter(|h| {
                let d = h.date();
                if self.inclusive {
                    d >= self.start && d <= self.end
                } else {
                    d > self.start && d < self.end
                }
            })
            .cloned()
            .collect();
        HolidayList::new(matched)
    }

    /// Validates `[start, end]` and filters `holidays`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidArgument`] if `start > end`.
    pub fn apply(
        holidays: &[Holiday],
        start: Date,
        end: Date,
        inclusive: bool,
    ) -> Result<HolidayList, HolidaysError> {
        Ok(Self::new(start, end, inclusive)?.filter(holidays))
    }
}

/// Filter selecting holidays falling on a specific civil date.
///
/// PHP equivalent: `Yasumi\Filters\OnFilter`.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct OnFilter {
    date: Date,
}

impl OnFilter {
    /// Creates an `OnFilter` matching `date`.
    #[must_use]
    pub const fn new(date: Date) -> Self {
        Self { date }
    }

    /// Applies this filter to `holidays`.
    #[must_use]
    pub fn filter(&self, holidays: &[Holiday]) -> HolidayList {
        let matched = holidays
            .iter()
            .filter(|h| h.date() == self.date)
            .cloned()
            .collect();
        HolidayList::new(matched)
    }

    /// Filters `holidays` to those occurring on `date`.
    #[must_use]
    pub fn apply(holidays: &[Holiday], date: Date) -> HolidayList {
        Self::new(date).filter(holidays)
    }
}

fn filter_by_type(holidays: &[Holiday], ty: HolidayType) -> HolidayList {
    let matched = holidays
        .iter()
        .filter(|h| h.holiday_type() == ty)
        .cloned()
        .collect();
    HolidayList::new(matched)
}
