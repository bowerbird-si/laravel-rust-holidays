//! Movable-feast, astronomical/lunar, and DST-free civil calendar helpers.
//!
//! PHP equivalents: `Yasumi\Provider\ChristianHolidays`, `Yasumi\Provider\CommonHolidays`,
//! Japanese equinox calculations, South Korean KASI lunar table, and New Zealand Matariki table.

use std::collections::BTreeMap;

use jiff::ToSpan;
use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;

use crate::data::lunar::{KOREAN_BUDDHAS_BIRTHDAY, KOREAN_CHUSEOK, KOREAN_SEOLLAL, NEW_ZEALAND_MATARIKI};
use crate::error::HolidaysError;
use crate::holiday::{Holiday, HolidayType};
use crate::yasumi::{YEAR_LOWER_BOUND, YEAR_UPPER_BOUND};

/// Sunday weekday index matching PHP's `DateTimeInterface::format('w')`.
pub const SUNDAY: u8 = 0;
/// Monday weekday index matching PHP's `DateTimeInterface::format('w')`.
pub const MONDAY: u8 = 1;
/// Tuesday weekday index matching PHP's `DateTimeInterface::format('w')`.
pub const TUESDAY: u8 = 2;
/// Wednesday weekday index matching PHP's `DateTimeInterface::format('w')`.
pub const WEDNESDAY: u8 = 3;
/// Thursday weekday index matching PHP's `DateTimeInterface::format('w')`.
pub const THURSDAY: u8 = 4;
/// Friday weekday index matching PHP's `DateTimeInterface::format('w')`.
pub const FRIDAY: u8 = 5;
/// Saturday weekday index matching PHP's `DateTimeInterface::format('w')`.
pub const SATURDAY: u8 = 6;

/// Validates that `year` falls within Yasumi's supported range (`1000..=9999`).
///
/// # Errors
///
/// Returns [`HolidaysError::InvalidYear`] if `year < 1000` or `year > 9999`.
pub const fn validate_year(year: i32) -> Result<(), HolidaysError> {
    if year < YEAR_LOWER_BOUND || year > YEAR_UPPER_BOUND {
        Err(HolidaysError::InvalidYear {
            year,
            min: YEAR_LOWER_BOUND,
            max: YEAR_UPPER_BOUND,
        })
    } else {
        Ok(())
    }
}

/// Constructs a DST-free civil [`Date`] from `(year, month, day)`.
///
/// # Errors
///
/// Returns [`HolidaysError::InvalidArgument`] if the date is invalid (for example February 29 in a
/// non-leap year).
pub fn civil_date(year: i32, month: u8, day: u8) -> Result<Date, HolidaysError> {
    let year_i16 = i16::try_from(year).map_err(|_| HolidaysError::InvalidArgument {
        message: format!("Year {year} out of civil date range."),
    })?;
    let month_i8 = i8::try_from(month).map_err(|_| HolidaysError::InvalidArgument {
        message: format!("Month {month} out of range."),
    })?;
    let day_i8 = i8::try_from(day).map_err(|_| HolidaysError::InvalidArgument {
        message: format!("Day {day} out of range."),
    })?;
    Date::new(year_i16, month_i8, day_i8).map_err(|err| HolidaysError::InvalidArgument {
        message: format!("Invalid date {year:04}-{month:02}-{day:02}: {err}"),
    })
}

/// Returns the day-of-week index (`0 = Sunday`, `1 = Monday`, …, `6 = Saturday`),
/// matching PHP's `DateTimeInterface::format('w')`.
#[must_use]
pub fn weekday_sun0(date: Date) -> u8 {
    date.weekday().to_sunday_zero_offset().cast_unsigned()
}

/// Adds `days` (positive or negative) to a civil date without any DST shift.
///
/// # Errors
///
/// Returns [`HolidaysError::InvalidArgument`] if the resulting date overflows `jiff::civil::Date`.
pub fn add_days(date: Date, days: i64) -> Result<Date, HolidaysError> {
    date.checked_add(days.days())
        .map_err(|err| HolidaysError::InvalidArgument {
            message: format!("Date arithmetic overflow adding {days} days to {date}: {err}"),
        })
}

/// Returns the `nth` (1-based) occurrence of `weekday` (`0 = Sunday` .. `6 = Saturday`) in `(year, month)`.
///
/// # Errors
///
/// Returns [`HolidaysError::InvalidArgument`] if `nth == 0` or the month does not contain that occurrence.
pub fn nth_weekday_of_month(year: i32, month: u8, weekday: u8, nth: u8) -> Result<Date, HolidaysError> {
    if nth == 0 || weekday > 6 {
        return Err(HolidaysError::InvalidArgument {
            message: format!("Invalid nth weekday request: nth={nth}, weekday={weekday}"),
        });
    }
    let first = civil_date(year, month, 1)?;
    let first_wd = weekday_sun0(first);
    let offset = (weekday + 7 - first_wd) % 7;
    let day = 1u8
        .saturating_add(offset)
        .saturating_add(7u8.saturating_mul(nth - 1));
    civil_date(year, month, day)
}

/// Returns the last occurrence of `weekday` (`0 = Sunday` .. `6 = Saturday`) in `(year, month)`.
///
/// # Errors
///
/// Returns [`HolidaysError::InvalidArgument`] if `year`, `month`, or `weekday` is invalid.
pub fn last_weekday_of_month(year: i32, month: u8, weekday: u8) -> Result<Date, HolidaysError> {
    if weekday > 6 {
        return Err(HolidaysError::InvalidArgument {
            message: format!("Invalid weekday {weekday}"),
        });
    }
    let first = civil_date(year, month, 1)?;
    let last_day = first.days_in_month().cast_unsigned();
    let last = civil_date(year, month, last_day)?;
    let last_wd = weekday_sun0(last);
    let back = (last_wd + 7 - weekday) % 7;
    add_days(last, -i64::from(back))
}

/// Returns the last day of `(year, month)`.
///
/// # Errors
///
/// Returns [`HolidaysError::InvalidArgument`] if `year` or `month` is invalid.
pub fn last_day_of_month(year: i32, month: u8) -> Result<Date, HolidaysError> {
    let first = civil_date(year, month, 1)?;
    let last_day = first.days_in_month().cast_unsigned();
    civil_date(year, month, last_day)
}

/// Returns the next occurrence of `weekday` strictly after `date`, matching PHP's `next <weekday>`.
///
/// # Errors
///
/// Returns [`HolidaysError::InvalidArgument`] if `weekday > 6` or the result overflows.
pub fn next_weekday_after(date: Date, weekday: u8) -> Result<Date, HolidaysError> {
    if weekday > 6 {
        return Err(HolidaysError::InvalidArgument {
            message: format!("Invalid weekday {weekday}"),
        });
    }
    let cur = weekday_sun0(date);
    let diff = (weekday + 7 - cur) % 7;
    let step = if diff == 0 { 7 } else { diff };
    add_days(date, i64::from(step))
}

/// Returns the previous occurrence of `weekday` strictly before `date`, matching PHP's `previous <weekday>`.
///
/// # Errors
///
/// Returns [`HolidaysError::InvalidArgument`] if `weekday > 6` or the result overflows.
pub fn previous_weekday_before(date: Date, weekday: u8) -> Result<Date, HolidaysError> {
    if weekday > 6 {
        return Err(HolidaysError::InvalidArgument {
            message: format!("Invalid weekday {weekday}"),
        });
    }
    let cur = weekday_sun0(date);
    let diff = (cur + 7 - weekday) % 7;
    let step = if diff == 0 { 7 } else { diff };
    add_days(date, -i64::from(step))
}

/// Returns the nearest occurrence of `weekday` on or after `date`, matching PHP's `this <weekday>`.
///
/// # Errors
///
/// Returns [`HolidaysError::InvalidArgument`] if `weekday > 6` or the result overflows.
pub fn on_or_after_weekday(date: Date, weekday: u8) -> Result<Date, HolidaysError> {
    if weekday > 6 {
        return Err(HolidaysError::InvalidArgument {
            message: format!("Invalid weekday {weekday}"),
        });
    }
    let cur = weekday_sun0(date);
    let diff = (weekday + 7 - cur) % 7;
    add_days(date, i64::from(diff))
}

/// Calculates the date of Western Christian Easter Sunday for `year`.
///
/// Matches Yasumi's `ChristianHolidays::calculateEaster()` and PHP's `easter_days()` across
/// `1000..=9999`: uses the Julian Easter algorithm for `year <= 1752` and the Gregorian Easter
/// computus for `year >= 1753`.
///
/// # Errors
///
/// Returns [`HolidaysError::InvalidYear`] if `year` is outside `1000..=9999`.
pub fn calculate_easter(year: i32) -> Result<Date, HolidaysError> {
    validate_year(year)?;

    let golden = (year % 19) + 1;
    let (dom, mut pfm) = if year <= 1752 {
        let dom = (year + year / 4 + 5).rem_euclid(7);
        let pfm = (3 - (11 * golden) - 7).rem_euclid(30);
        (dom, pfm)
    } else {
        let dom = (year + year / 4 - year / 100 + year / 400).rem_euclid(7);
        let solar = (year - 1600) / 100 - (year - 1600) / 400;
        let lunar = (((year - 1400) / 100) * 8) / 25;
        let pfm = (3 - (11 * golden) + solar - lunar).rem_euclid(30);
        (dom, pfm)
    };

    if pfm == 29 || (pfm == 28 && golden > 11) {
        pfm -= 1;
    }

    let tmp = (4 - pfm - dom).rem_euclid(7);
    let easter_days = i64::from(pfm + tmp + 1);
    let march_21 = civil_date(year, 3, 21)?;
    add_days(march_21, easter_days)
}

/// Calculates the date of Eastern Orthodox Easter Sunday for `year` on the Gregorian calendar.
///
/// Uses Meeus's Julian Easter algorithm followed by the Julian-to-Gregorian century shift
/// (`year / 100 - year / 400 - 2`), matching Yasumi's `ChristianHolidays::calculateOrthodoxEaster()`.
///
/// Accuracy: exact match against Yasumi across `1000..=9999` (13-day shift for `1900..=2099`,
/// 14-day shift from `2100`).
///
/// # Errors
///
/// Returns [`HolidaysError::InvalidYear`] if `year` is outside `1000..=9999`.
pub fn calculate_orthodox_easter(year: i32) -> Result<Date, HolidaysError> {
    validate_year(year)?;

    let a = year % 4;
    let b = year % 7;
    let c = year % 19;
    let d = (19 * c + 15) % 30;
    let e = (2 * a + 4 * b - d + 34) % 7;
    let sum = d + e + 114;
    let month = u8::try_from(sum / 31).map_err(|_| HolidaysError::InvalidArgument {
        message: format!("Invalid Orthodox Easter month for year {year}"),
    })?;
    let day = u8::try_from((sum % 31) + 1).map_err(|_| HolidaysError::InvalidArgument {
        message: format!("Invalid Orthodox Easter day for year {year}"),
    })?;

    let julian_to_gregorian = i64::from(year / 100 - year / 400 - 2);
    let julian_date = civil_date(year, month, day)?;
    add_days(julian_date, julian_to_gregorian)
}

/// Calculates Japan's Vernal Equinox Day date using the linear approximation used by Yasumi
/// and the National Astronomical Observatory of Japan (`1900..=2150`).
///
/// Accuracy range: `1900..=2150` (returns `None` outside this range).
/// Note that Japan's Vernal Equinox Day public holiday was legally established in 1948.
#[must_use]
pub fn japan_vernal_equinox(year: i32) -> Option<Date> {
    const GRADIENT: f64 = 0.242_194;
    let (base, leap_ref) = match year {
        1900..=1979 => (20.8357, 1983),
        1980..=2099 => (20.8431, 1980),
        2100..=2150 => (21.8510, 1980),
        _ => return None,
    };
    let offset = f64::from(year - 1980);
    let leap_term = (f64::from(year - leap_ref) / 4.0).floor();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let day = (base + GRADIENT * offset - leap_term).floor() as u8;
    civil_date(year, 3, day).ok()
}

/// Calculates Japan's Autumnal Equinox Day date using the linear approximation used by Yasumi
/// and the National Astronomical Observatory of Japan (`1900..=2150`).
///
/// Accuracy range: `1900..=2150` (returns `None` outside this range).
/// Note that Japan's Autumnal Equinox Day public holiday was legally established in 1948.
#[must_use]
pub fn japan_autumnal_equinox(year: i32) -> Option<Date> {
    const GRADIENT: f64 = 0.242_194;
    let (base, leap_ref) = match year {
        1900..=1979 => (23.2588, 1983),
        1980..=2099 => (23.2488, 1980),
        2100..=2150 => (24.2488, 1980),
        _ => return None,
    };
    let offset = f64::from(year - 1980);
    let leap_term = (f64::from(year - leap_ref) / 4.0).floor();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let day = (base + GRADIENT * offset - leap_term).floor() as u8;
    civil_date(year, 9, day).ok()
}

/// Looks up a South Korean lunisolar holiday date from the KASI (Korea Astronomy and Space
/// Science Institute) precomputed table bundled in Yasumi.
///
/// Supported keys and year ranges:
/// - `"seollal"`: `1985..=2050`
/// - `"buddhasBirthday"`: `1975..=2050`
/// - `"chuseok"`: `1949..=2050`
#[must_use]
pub fn korean_lunar_holiday(key: &str, year: i32) -> Option<Date> {
    let table: &[(i32, u8, u8)] = match key {
        "seollal" => KOREAN_SEOLLAL,
        "buddhasBirthday" => KOREAN_BUDDHAS_BIRTHDAY,
        "chuseok" => KOREAN_CHUSEOK,
        _ => return None,
    };
    let idx = table.binary_search_by_key(&year, |&(y, _, _)| y).ok()?;
    let (y, m, d) = table[idx];
    civil_date(y, m, d).ok()
}

/// Looks up New Zealand's Matariki (Māori New Year) public holiday date from the Matariki
/// Advisory Committee schedule (`2022..=2052`).
#[must_use]
pub fn new_zealand_matariki(year: i32) -> Option<Date> {
    let idx = NEW_ZEALAND_MATARIKI
        .binary_search_by_key(&year, |&(y, _, _)| y)
        .ok()?;
    let (y, m, d) = NEW_ZEALAND_MATARIKI[idx];
    civil_date(y, m, d).ok()
}

/// Calculates the date when daylight saving time (summer time) begins in `timezone` during `year`,
/// or `None` if the timezone does not transition to DST that year.
///
/// PHP equivalent: `CommonHolidays::summerTime($year, $timezone, $locale, $type)`.
///
/// # Errors
///
/// Returns [`HolidaysError::InvalidYear`] if `year` is outside `1000..=9999`, or
/// [`HolidaysError::InvalidArgument`] if `timezone` is unknown.
pub fn summer_time_date(year: i32, timezone: &str) -> Result<Option<Date>, HolidaysError> {
    dst_transition_date(year, timezone, true)
}

/// Calculates the date when standard time (winter time) resumes in `timezone` during `year`,
/// or `None` if the timezone does not transition out of DST that year.
///
/// PHP equivalent: `CommonHolidays::winterTime($year, $timezone, $locale, $type)`.
///
/// # Errors
///
/// Returns [`HolidaysError::InvalidYear`] if `year` is outside `1000..=9999`, or
/// [`HolidaysError::InvalidArgument`] if `timezone` is unknown.
pub fn winter_time_date(year: i32, timezone: &str) -> Result<Option<Date>, HolidaysError> {
    dst_transition_date(year, timezone, false)
}

fn dst_transition_date(year: i32, timezone: &str, summer: bool) -> Result<Option<Date>, HolidaysError> {
    validate_year(year)?;
    let tz = TimeZone::get(timezone).map_err(|err| HolidaysError::InvalidArgument {
        message: format!("Unknown timezone \"{timezone}\": {err}"),
    })?;

    // Match PHP's calculateSummerWinterTime(): query transitions within UTC [year-01-01 00:00:00, year-12-31 23:59:59].
    let start_dt = civil_date(year, 1, 1)?.to_datetime(Time::midnight());
    let end_dt = civil_date(year, 12, 31)?.to_datetime(Time::constant(23, 59, 59, 0));
    let start_ts = TimeZone::UTC
        .to_timestamp(start_dt)
        .map_err(|err| HolidaysError::InvalidArgument {
            message: format!("Failed to construct start timestamp for {year}: {err}"),
        })?;
    let end_ts = TimeZone::UTC
        .to_timestamp(end_dt)
        .map_err(|err| HolidaysError::InvalidArgument {
            message: format!("Failed to construct end timestamp for {year}: {err}"),
        })?;

    let mut cur_dst = tz.to_offset_info(start_ts).dst().is_dst();
    for transition in tz.following(start_ts) {
        let ts = transition.timestamp();
        if ts > end_ts {
            break;
        }
        let next_dst = transition.dst().is_dst();
        if next_dst != cur_dst && next_dst == summer {
            // PHP formats transition['time'] in UTC (`substr($transition['time'], 0, 10)`).
            let utc_date = TimeZone::UTC.to_datetime(ts).date();
            return Ok(Some(utc_date));
        }
        cur_dst = next_dst;
    }

    Ok(None)
}

/// Builds a `Holiday` for the start of summer time (`summerTime`), if a DST transition occurs.
///
/// PHP equivalent: `CommonHolidays::summerTime()`.
///
/// # Errors
///
/// Returns an error if `year`, `timezone`, or `locale` is invalid.
pub fn summer_time(
    year: i32,
    timezone: &str,
    locale: &str,
    holiday_type: Option<HolidayType>,
) -> Result<Option<Holiday>, HolidaysError> {
    let Some(date) = summer_time_date(year, timezone)? else {
        return Ok(None);
    };
    let mut h = Holiday::new(
        "summerTime",
        BTreeMap::new(),
        date,
        locale,
        holiday_type.unwrap_or(HolidayType::Season),
    )?;
    h.merge_bundled_translations();
    Ok(Some(h))
}

/// Builds a `Holiday` for the start of winter time (`winterTime`), if a DST transition occurs.
///
/// PHP equivalent: `CommonHolidays::winterTime()`.
///
/// # Errors
///
/// Returns an error if `year`, `timezone`, or `locale` is invalid.
pub fn winter_time(
    year: i32,
    timezone: &str,
    locale: &str,
    holiday_type: Option<HolidayType>,
) -> Result<Option<Holiday>, HolidaysError> {
    let Some(date) = winter_time_date(year, timezone)? else {
        return Ok(None);
    };
    let mut h = Holiday::new(
        "winterTime",
        BTreeMap::new(),
        date,
        locale,
        holiday_type.unwrap_or(HolidayType::Season),
    )?;
    h.merge_bundled_translations();
    Ok(Some(h))
}

/// Helper constructor for building a standard Christian or common holiday with global translations merged.
fn built_in_holiday(
    key: &str,
    date: Date,
    locale: &str,
    holiday_type: HolidayType,
) -> Result<Holiday, HolidaysError> {
    let mut h = Holiday::new(key, BTreeMap::new(), date, locale, holiday_type)?;
    h.merge_bundled_translations();
    Ok(h)
}

/// Western Christian holiday helpers mirroring `Yasumi\Provider\ChristianHolidays`.
pub mod christian {
    use super::*;

    /// Easter Sunday (`easter`). Default type: [`HolidayType::Official`].
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn easter(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        built_in_holiday("easter", calculate_easter(year)?, locale, ty)
    }

    /// Easter Monday (`easterMonday`, Easter + 1 day).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn easter_monday(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        let d = add_days(calculate_easter(year)?, 1)?;
        built_in_holiday("easterMonday", d, locale, ty)
    }

    /// Good Friday (`goodFriday`, Easter - 2 days).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn good_friday(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        let d = add_days(calculate_easter(year)?, -2)?;
        built_in_holiday("goodFriday", d, locale, ty)
    }

    /// Maundy Thursday (`maundyThursday`, Easter - 3 days).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn maundy_thursday(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        let d = add_days(calculate_easter(year)?, -3)?;
        built_in_holiday("maundyThursday", d, locale, ty)
    }

    /// Ash Wednesday (`ashWednesday`, Easter - 46 days).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn ash_wednesday(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        let d = add_days(calculate_easter(year)?, -46)?;
        built_in_holiday("ashWednesday", d, locale, ty)
    }

    /// Ascension Day (`ascensionDay`, Easter + 39 days).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn ascension_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        let d = add_days(calculate_easter(year)?, 39)?;
        built_in_holiday("ascensionDay", d, locale, ty)
    }

    /// Pentecost / Whitsunday (`pentecost`, Easter + 49 days).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn pentecost(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        let d = add_days(calculate_easter(year)?, 49)?;
        built_in_holiday("pentecost", d, locale, ty)
    }

    /// Pentecost Monday / Whit Monday (`pentecostMonday`, Easter + 50 days).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn pentecost_monday(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        let d = add_days(calculate_easter(year)?, 50)?;
        built_in_holiday("pentecostMonday", d, locale, ty)
    }

    /// Corpus Christi (`corpusChristi`, Easter + 60 days).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn corpus_christi(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        let d = add_days(calculate_easter(year)?, 60)?;
        built_in_holiday("corpusChristi", d, locale, ty)
    }

    /// Epiphany (`epiphany`, January 6).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn epiphany(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("epiphany", civil_date(year, 1, 6)?, locale, ty)
    }

    /// St. Joseph's Day (`stJosephsDay`, March 19).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn st_josephs_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("stJosephsDay", civil_date(year, 3, 19)?, locale, ty)
    }

    /// Annunciation (`annunciation`, March 25).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn annunciation(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("annunciation", civil_date(year, 3, 25)?, locale, ty)
    }

    /// St. George's Day (`stGeorgesDay`, April 23).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn st_georges_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("stGeorgesDay", civil_date(year, 4, 23)?, locale, ty)
    }

    /// St. John's Day (`stJohnsDay`, June 24).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn st_johns_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("stJohnsDay", civil_date(year, 6, 24)?, locale, ty)
    }

    /// Assumption of Mary (`assumptionOfMary`, August 15).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn assumption_of_mary(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("assumptionOfMary", civil_date(year, 8, 15)?, locale, ty)
    }

    /// Reformation Day (`reformationDay`, October 31).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn reformation_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("reformationDay", civil_date(year, 10, 31)?, locale, ty)
    }

    /// All Saints' Day (`allSaintsDay`, November 1).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn all_saints_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("allSaintsDay", civil_date(year, 11, 1)?, locale, ty)
    }

    /// Immaculate Conception (`immaculateConception`, December 8).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn immaculate_conception(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("immaculateConception", civil_date(year, 12, 8)?, locale, ty)
    }

    /// Christmas Eve (`christmasEve`, December 24).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn christmas_eve(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("christmasEve", civil_date(year, 12, 24)?, locale, ty)
    }

    /// Christmas Day (`christmasDay`, December 25).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn christmas_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("christmasDay", civil_date(year, 12, 25)?, locale, ty)
    }

    /// Second Christmas Day / Boxing Day (`secondChristmasDay`, December 26).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn second_christmas_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("secondChristmasDay", civil_date(year, 12, 26)?, locale, ty)
    }

    /// St. Stephen's Day (`stStephensDay`, December 26).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn st_stephens_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("stStephensDay", civil_date(year, 12, 26)?, locale, ty)
    }
}

/// Common secular/international holiday helpers mirroring `Yasumi\Provider\CommonHolidays`.
pub mod common {
    use super::*;

    /// New Year's Day (`newYearsDay`, January 1).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn new_years_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("newYearsDay", civil_date(year, 1, 1)?, locale, ty)
    }

    /// Valentine's Day (`valentinesDay`, February 14).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn valentines_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("valentinesDay", civil_date(year, 2, 14)?, locale, ty)
    }

    /// International Women's Day (`internationalWomensDay`, March 8).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn international_womens_day(
        year: i32,
        locale: &str,
        ty: HolidayType,
    ) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("internationalWomensDay", civil_date(year, 3, 8)?, locale, ty)
    }

    /// International Workers' Day (`internationalWorkersDay`, May 1).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn international_workers_day(
        year: i32,
        locale: &str,
        ty: HolidayType,
    ) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("internationalWorkersDay", civil_date(year, 5, 1)?, locale, ty)
    }

    /// Victory in Europe Day (`victoryInEuropeDay`, May 8).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn victory_in_europe_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("victoryInEuropeDay", civil_date(year, 5, 8)?, locale, ty)
    }

    /// Mother's Day (`mothersDay`, second Sunday of May).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn mothers_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday(
            "mothersDay",
            nth_weekday_of_month(year, 5, SUNDAY, 2)?,
            locale,
            ty,
        )
    }

    /// Father's Day (`fathersDay`, third Sunday of June).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn fathers_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday(
            "fathersDay",
            nth_weekday_of_month(year, 6, SUNDAY, 3)?,
            locale,
            ty,
        )
    }

    /// World Animal Day (`worldAnimalDay`, October 4).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn world_animal_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("worldAnimalDay", civil_date(year, 10, 4)?, locale, ty)
    }

    /// St. Martin's Day (`stMartinsDay`, November 11).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn st_martins_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("stMartinsDay", civil_date(year, 11, 11)?, locale, ty)
    }

    /// Armistice Day (`armisticeDay`, November 11).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn armistice_day(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("armisticeDay", civil_date(year, 11, 11)?, locale, ty)
    }

    /// New Year's Eve (`newYearsEve`, December 31).
    ///
    /// # Errors
    ///
    /// Returns an error if `year` or `locale` is invalid.
    pub fn new_years_eve(year: i32, locale: &str, ty: HolidayType) -> Result<Holiday, HolidaysError> {
        validate_year(year)?;
        built_in_holiday("newYearsEve", civil_date(year, 12, 31)?, locale, ty)
    }
}
