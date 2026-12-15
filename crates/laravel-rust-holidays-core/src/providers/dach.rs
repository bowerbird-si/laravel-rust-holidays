//! Germany, Austria, and Switzerland holiday providers ported from `azuyalabs/yasumi` 2.13.0 (MIT).

use crate::calendar::{
    SUNDAY, THURSDAY, WEDNESDAY, add_days, civil_date, next_weekday_after, nth_weekday_of_month, weekday_sun0,
};
use crate::error::HolidaysError;
use crate::holiday::HolidayType::{Observance, Official, Other};
use crate::provider::ProviderBuilder;

type AddHolidays = fn(&mut ProviderBuilder) -> Result<(), HolidaysError>;

pub(crate) fn populate(name: &str, b: &mut ProviderBuilder) -> Result<bool, HolidaysError> {
    let (country, region) = match name.split_once('/') {
        Some((country, region)) => (country, Some(region)),
        None => (name, None),
    };
    let (national, regional): (AddHolidays, Option<AddHolidays>) = match country {
        "Germany" => (germany, region.and_then(german_state)),
        "Austria" => (austria, region.and_then(austrian_state)),
        "Switzerland" => (switzerland, region.and_then(swiss_canton)),
        _ => return Ok(false),
    };
    if region.is_some() && regional.is_none() {
        return Ok(false);
    }

    // Every region calls parent::initialize() before adding its own holidays.
    national(b)?;
    if let Some(add) = regional {
        add(b)?;
    }
    Ok(true)
}

fn germany(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.new_years_day(Official)?;
    b.new_years_eve(Other)?;
    b.ascension_day(Official)?;
    b.christmas_day(Official)?;
    b.easter_monday(Official)?;
    b.good_friday(Official)?;
    b.international_workers_day(Official)?;
    b.pentecost(Other)?;
    b.pentecost_monday(Official)?;
    b.second_christmas_day(Official)?;
    if b.year() >= 1990 {
        b.add_fixed(
            "germanUnityDay",
            10,
            3,
            &[("de", "Tag der Deutschen Einheit")],
            Official,
        )?;
    }
    if b.year() == 2017 {
        b.reformation_day(Official)?;
    }
    Ok(())
}

fn german_state(name: &str) -> Option<AddHolidays> {
    Some(match name {
        "BadenWurttemberg" => |b| {
            b.epiphany(Official)?;
            german_corpus_christi_and_all_saints(b)
        },
        "Bavaria" => |b| {
            b.epiphany(Official)?;
            german_corpus_christi_and_all_saints(b)?;
            b.assumption_of_mary(Other)
        },
        "Berlin" => |b| {
            if b.year() >= 2019 {
                b.international_womens_day(Official)?;
            }
            if matches!(b.year(), 2020 | 2025) {
                b.add_fixed("dayOfLiberation", 5, 8, &[], Official)?;
            }
            Ok(())
        },
        "Brandenburg" => |b| {
            b.easter(Official)?;
            // Replaces the national Pentecost entry in its original insertion slot.
            b.pentecost(Official)?;
            historic_reformation_day(b)
        },
        "Bremen" | "LowerSaxony" | "SchleswigHolstein" => |b| {
            if b.year() >= 2018 {
                b.reformation_day(Official)?;
            }
            Ok(())
        },
        "Hamburg" => |b| {
            if b.year() >= 2018 {
                b.add_fixed("dayOfReformation", 10, 31, &[], Official)?;
            }
            Ok(())
        },
        "Hesse" => |b| b.corpus_christi(Official),
        "MecklenburgWesternPomerania" => |b| {
            if b.year() >= 2023 {
                b.international_womens_day(Official)?;
            }
            historic_reformation_day(b)
        },
        "NorthRhineWestphalia" | "RhinelandPalatinate" => german_corpus_christi_and_all_saints,
        "Saarland" => |b| {
            german_corpus_christi_and_all_saints(b)?;
            b.assumption_of_mary(Official)
        },
        "Saxony" => |b| {
            historic_reformation_day(b)?;
            if b.year() >= 1995 {
                let date = next_weekday_after(civil_date(b.year(), 11, 15)?, WEDNESDAY)?;
                b.add_custom(
                    "repentanceAndPrayerDay",
                    &[("de", "Buß- und Bettag")],
                    date,
                    Official,
                );
            }
            Ok(())
        },
        "SaxonyAnhalt" => |b| {
            b.epiphany(Official)?;
            historic_reformation_day(b)
        },
        "Thuringia" => |b| {
            historic_reformation_day(b)?;
            if b.year() >= 2019 {
                b.add_fixed("worldChildrensDay", 9, 20, &[("de", "Weltkindertag")], Official)?;
            }
            Ok(())
        },
        _ => return None,
    })
}

fn german_corpus_christi_and_all_saints(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.corpus_christi(Official)?;
    b.all_saints_day(Official)
}

fn historic_reformation_day(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    if b.year() >= 1517 {
        b.reformation_day(Official)?;
    }
    Ok(())
}

fn austria(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.new_years_day(Official)?;
    b.epiphany(Official)?;
    b.assumption_of_mary(Official)?;
    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.international_workers_day(Official)?;
    b.ascension_day(Official)?;
    b.pentecost(Observance)?;
    b.pentecost_monday(Official)?;
    b.corpus_christi(Official)?;
    b.all_saints_day(Official)?;
    b.immaculate_conception(Official)?;
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;
    if b.year() >= 1955 {
        b.add_fixed("nationalDay", 10, 26, &[("de", "Nationalfeiertag")], Official)?;
    }
    Ok(())
}

fn austrian_state(name: &str) -> Option<AddHolidays> {
    Some(match name {
        "Burgenland" => |b| b.st_martins_day(Official),
        "Carinthia" => |b| {
            b.st_josephs_day(Official)?;
            if b.year() >= 1920 {
                b.add_fixed("plebisciteDay", 10, 10, &[], Official)?;
            }
            Ok(())
        },
        "LowerAustria" | "Vienna" => |b| {
            if b.year() >= 1136 {
                b.add_fixed("stLeopoldsDay", 11, 15, &[], Official)?;
            }
            Ok(())
        },
        // Yasumi's 710 and 304 thresholds precede the supported year range.
        "Salzburg" => |b| b.add_fixed("stRupertsDay", 9, 24, &[], Official),
        "UpperAustria" => |b| b.add_fixed("stFloriansDay", 5, 4, &[], Official),
        "Styria" | "Tyrol" | "Vorarlberg" => |b| b.st_josephs_day(Official),
        _ => return None,
    })
}

fn switzerland(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let ty = match b.year() {
        1994.. => Official,
        1891 | 1899..=1993 => Observance,
        _ => return Ok(()),
    };
    b.add_fixed(
        "swissNationalDay",
        8,
        1,
        &[
            ("en", "National Day"),
            ("fr", "Jour de la fête nationale"),
            ("de", "Bundesfeiertag"),
            ("it", "Giorno festivo federale"),
            ("rm", "Fiasta naziunala"),
        ],
        ty,
    )
}

fn swiss_canton(name: &str) -> Option<AddHolidays> {
    Some(match name {
        "Aargau" => |b| {
            b.good_friday(Other)?;
            swiss_new_year_christmas_ascension(b)
        },
        "AppenzellAusserrhoden" | "Grisons" => |b| {
            b.good_friday(Other)?;
            b.st_stephens_day(Other)?;
            swiss_common_holidays_and_mondays(b)
        },
        "AppenzellInnerrhoden" => |b| {
            b.good_friday(Other)?;
            swiss_catholic_holidays(b)
        },
        "BaselLandschaft" | "BaselStadt" | "Zurich" => swiss_labour_day_calendar,
        "Bern" => |b| {
            b.good_friday(Other)?;
            b.st_stephens_day(Other)?;
            swiss_common_holidays_and_mondays(b)?;
            berchtolds_tag(b)
        },
        "Fribourg" => |b| {
            b.good_friday(Other)?;
            swiss_new_year_christmas_ascension(b)?;
            swiss_corpus_christi_to_immaculate_conception(b)?;
            b.easter_monday(Other)?;
            b.pentecost_monday(Other)?;
            berchtolds_tag(b)?;
            december_26th(b)
        },
        "Geneva" => geneva,
        "Glarus" => glarus,
        "Jura" => jura,
        "Lucerne" | "Zug" => |b| {
            b.good_friday(Other)?;
            swiss_catholic_holidays(b)?;
            berchtolds_tag(b)
        },
        "Neuchatel" => neuchatel,
        "Nidwalden" => |b| {
            b.st_josephs_day(Other)?;
            b.good_friday(Other)?;
            swiss_catholic_holidays(b)
        },
        "Obwalden" => obwalden,
        "Schaffhausen" | "Thurgau" => |b| {
            swiss_labour_day_calendar(b)?;
            berchtolds_tag(b)
        },
        "Schwyz" => |b| {
            b.epiphany(Other)?;
            b.st_josephs_day(Other)?;
            b.good_friday(Other)?;
            swiss_catholic_holidays(b)
        },
        "Solothurn" => |b| {
            b.good_friday(Other)?;
            swiss_new_year_christmas_ascension(b)?;
            berchtolds_tag(b)
        },
        "StGallen" => |b| {
            b.good_friday(Other)?;
            b.all_saints_day(Other)?;
            b.st_stephens_day(Other)?;
            swiss_common_holidays_and_mondays(b)
        },
        "Ticino" => ticino,
        "Uri" => |b| {
            b.good_friday(Other)?;
            swiss_catholic_holidays(b)?;
            b.st_josephs_day(Other)?;
            b.epiphany(Other)
        },
        "Valais" => |b| {
            swiss_corpus_christi_to_immaculate_conception(b)?;
            b.st_josephs_day(Other)?;
            swiss_new_year_christmas_ascension(b)
        },
        "Vaud" => |b| {
            b.good_friday(Other)?;
            swiss_common_holidays_and_mondays(b)?;
            berchtolds_tag(b)?;
            bettags_montag(b)
        },
        _ => return None,
    })
}

// Shared sequences retain Yasumi's insertion order for same-date ties.
fn swiss_new_year_christmas_ascension(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.new_years_day(Other)?;
    b.christmas_day(Other)?;
    b.ascension_day(Other)
}

fn swiss_common_holidays_and_mondays(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    swiss_new_year_christmas_ascension(b)?;
    b.easter_monday(Other)?;
    b.pentecost_monday(Other)
}

fn swiss_corpus_christi_to_immaculate_conception(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.corpus_christi(Other)?;
    b.assumption_of_mary(Other)?;
    b.all_saints_day(Other)?;
    b.immaculate_conception(Other)
}

fn swiss_catholic_holidays(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    swiss_corpus_christi_to_immaculate_conception(b)?;
    b.st_stephens_day(Other)?;
    swiss_common_holidays_and_mondays(b)
}

fn swiss_labour_day_calendar(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.good_friday(Other)?;
    b.international_workers_day(Other)?;
    b.st_stephens_day(Other)?;
    swiss_common_holidays_and_mondays(b)
}

fn berchtolds_tag(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.add_fixed(
        "berchtoldsTag",
        1,
        2,
        &[
            ("de", "Berchtoldstag"),
            ("fr", "Jour de la Saint-Berthold"),
            ("en", "Berchtoldstag"),
        ],
        Other,
    )
}

fn bettags_montag(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    if b.year() >= 1832 {
        let sunday = nth_weekday_of_month(b.year(), 9, SUNDAY, 3)?;
        b.add_custom(
            "bettagsMontag",
            &[
                ("fr", "Jeûne fédéral"),
                ("de", "Eidgenössischer Dank-, Buss- und Bettag"),
                ("it", "Festa federale di ringraziamento, pentimento e preghiera"),
            ],
            add_days(sunday, 1)?,
            Other,
        );
    }
    Ok(())
}

fn december_26th(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.add_fixed(
        "december26th",
        12,
        26,
        &[("en", "December 26th"), ("fr", "26 décembre")],
        Other,
    )
}

fn geneva(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.good_friday(Other)?;
    swiss_common_holidays_and_mondays(b)?;
    if b.year() >= 1840 {
        let sunday = nth_weekday_of_month(b.year(), 9, SUNDAY, 1)?;
        let ty = if (1870..=1965).contains(&b.year()) {
            Observance
        } else {
            Other
        };
        b.add_custom(
            "jeuneGenevois",
            &[("fr", "Jeûne genevois")],
            add_days(sunday, 4)?,
            ty,
        );
    }
    if b.year() > 1813 {
        b.add_fixed(
            "restaurationGenevoise",
            12,
            31,
            &[("fr", "Restauration de la République")],
            Other,
        )?;
    }
    Ok(())
}

fn glarus(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.good_friday(Other)?;
    b.all_saints_day(Other)?;
    b.st_stephens_day(Other)?;
    swiss_common_holidays_and_mondays(b)?;
    berchtolds_tag(b)?;
    if b.year() >= 1389 {
        b.add_nth_weekday(
            "nafelserFahrt",
            4,
            THURSDAY,
            1,
            &[("de", "Näfelser Fahrt")],
            Other,
        )?;
    }
    Ok(())
}

fn jura(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.good_friday(Other)?;
    b.international_workers_day(Other)?;
    b.corpus_christi(Other)?;
    b.assumption_of_mary(Other)?;
    b.all_saints_day(Other)?;
    swiss_new_year_christmas_ascension(b)?;
    b.easter(Other)?;
    b.easter_monday(Other)?;
    b.pentecost(Other)?;
    b.pentecost_monday(Other)?;
    berchtolds_tag(b)?;
    if b.year() > 1974 {
        b.add_fixed(
            "plebisciteJurassien",
            6,
            23,
            &[("fr", "Commémoration du plébiscite jurassien")],
            Other,
        )?;
    }
    bettags_montag(b)
}

fn neuchatel(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.good_friday(Other)?;
    b.international_workers_day(Other)?;
    b.ascension_day(Other)?;
    b.easter_monday(Other)?;
    b.pentecost_monday(Other)?;
    bettags_montag(b)?;
    if b.year() > 1848 {
        b.add_fixed(
            "instaurationRepublique",
            3,
            1,
            &[("fr", "Instauration de la République")],
            Other,
        )?;
    }
    b.new_years_day(Other)?;
    if weekday_sun0(civil_date(b.year(), 1, 1)?) == SUNDAY {
        b.add_fixed(
            "january2nd",
            1,
            2,
            &[("en", "January 2nd"), ("fr", "2 janvier")],
            Other,
        )?;
    }
    b.christmas_day(Other)?;
    if weekday_sun0(civil_date(b.year(), 12, 25)?) == SUNDAY {
        december_26th(b)?;
    }
    Ok(())
}

fn obwalden(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.good_friday(Other)?;
    swiss_catholic_holidays(b)?;
    berchtolds_tag(b)?;
    let day = match b.year() {
        1947.. => 25,
        1649..=1946 => 21,
        _ => return Ok(()),
    };
    b.add_fixed(
        "bruderKlausenFest",
        9,
        day,
        &[("de", "Bruder-Klausen-Fest")],
        Other,
    )
}

fn ticino(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    swiss_catholic_holidays(b)?;
    b.epiphany(Other)?;
    b.st_josephs_day(Other)?;
    b.international_workers_day(Other)?;
    b.add_fixed(
        "stPeterPaul",
        6,
        29,
        &[
            ("it", "Santi Pietro e Paolo"),
            ("en", "Feast of Saints Peter and Paul"),
            ("fr", "Solennité des saints Pierre et Paul"),
            ("de", "St. Peter und Paul"),
        ],
        Other,
    )
}
