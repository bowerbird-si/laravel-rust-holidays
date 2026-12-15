# Calendar, Astronomical, and Lunar Calculation Methods

This design record documents every movable-feast, astronomical, and lunisolar calculation method used
in `laravel-rust-holidays-core`, its provenance against `azuyalabs/yasumi` 2.13.0 (MIT), and its
verified accuracy range.

## 1. Western Christian Easter (`calendar::calculate_easter`)

- **Method:** Matches Yasumi's `ChristianHolidays::calculateEaster()` and PHP's `easter_days()`
  (`CAL_EASTER_DEFAULT`).
  - For `year <= 1752`, uses the Julian Easter computus (matching British/PHP calendar adoption in
    1752).
  - For `year >= 1753`, uses the Gregorian Easter computus with solar and lunar century corrections.
- **Accuracy range:** `1000..=9999` (exact 0-diff parity verified against PHP 8.5 `easter_days()`
  across all 9,000 years; note that the Gregorian computus assumes no post-4099 lunar adjustment,
  matching Yasumi and PHP).

## 2. Eastern Orthodox Easter (`calendar::calculate_orthodox_easter`)

- **Method:** Meeus's Julian Easter algorithm followed by the Julian-to-Gregorian calendar offset
  `year / 100 - year / 400 - 2` days (13 days for `1900..=2099`, 14 days from `2100`).
- **Accuracy range:** `1000..=9999` (verified against Yasumi across 1900–2100 plus boundary years
  1000, 1583, 1752, 1753, 1800, 2200, 4099, 9999).

## 3. Japanese Equinoxes (`calendar::japan_vernal_equinox`, `calendar::japan_autumnal_equinox`)

- **Method:** Piecewise linear polynomial approximation from the National Astronomical Observatory of
  Japan (as implemented in `Yasumi\Provider\Japan`):
  - `1900..=1979`: `day = floor(base + 0.242194 * (year - 1980) - floor((year - 1983) / 4))`
  - `1980..=2150`: `day = floor(base + 0.242194 * (year - 1980) - floor((year - 1980) / 4))`
  - Vernal Equinox (March): `base = 20.8357` (`1900..=1979`), `20.8431` (`1980..=2099`),
    `21.8510` (`2100..=2150`).
  - Autumnal Equinox (September): `base = 23.2588` (`1900..=1979`), `23.2488` (`1980..=2099`),
    `24.2488` (`2100..=2150`).
- **Accuracy range:** `1900..=2150` inclusive. Returns `None` outside this range. The Japan provider
  adds these holidays for `1948..=2150` (when the Public Holidays Law took effect).

## 4. South Korean Lunisolar Holidays (`calendar::korean_lunar_holiday`)

- **Method:** Precomputed Gregorian lookup table sourced from the Korea Astronomy and Space Science
  Institute (KASI), generated reproducibly from `Yasumi\Provider\SouthKorea::LUNAR_HOLIDAY` via
  `scripts/generate_data.py`.
- **Accuracy ranges:**
  - `seollal` (Korean New Year): `1985..=2050`
  - `buddhasBirthday`: `1975..=2050`
  - `chuseok`: `1949..=2050`
- Outside those year bounds, no lunar holiday is emitted (matching Yasumi 2.13.0).

## 5. New Zealand Matariki (`calendar::new_zealand_matariki`)

- **Method:** Precomputed table published by the New Zealand Matariki Advisory Committee, generated
  reproducibly from `Yasumi\Provider\NewZealand` via `scripts/generate_data.py`.
- **Accuracy range:** `2022..=2052` inclusive.

## 6. Islamic Holidays

- In `azuyalabs/yasumi` 2.13.0, the `Iran`, `Kenya`, `Turkey`, and `Uzbekistan` providers do not yet
  implement lunar Hijri movable feasts (upstream notes that official observance depends on moon
  sightings / government decrees). This port matches Yasumi 2.13.0 exactly.

## 7. Daylight Saving Time Transitions (`calendar::summer_time`, `calendar::winter_time`)

- **Method:** Queries IANA tzdb transitions bundled via `jiff` (`tzdb-bundle-always`) over the UTC
  window `[YYYY-01-01T00:00:00Z, YYYY-12-31T23:59:59Z]` and records the UTC calendar date of the
  first transition into (`summer_time`) or out of (`winter_time`) DST, matching PHP's
  `CommonHolidays::calculateSummerWinterTime()` (`substr($transition['time'], 0, 10)`).
- All holiday calculations in the 160 country/sub-region providers use DST-free civil calendar
  arithmetic (`jiff::civil::Date`), avoiding midnight DST gap shifts (such as `America/Fortaleza`
  on `1985-11-02`).
