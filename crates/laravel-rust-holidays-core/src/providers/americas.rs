//! North and South American holiday providers ported from `azuyalabs/yasumi` 2.13.0 (MIT).

use jiff::civil::Date;

use crate::calendar::{
    FRIDAY, MONDAY, SATURDAY, SUNDAY, THURSDAY, TUESDAY, WEDNESDAY, add_days, civil_date,
    last_weekday_of_month, next_weekday_after, nth_weekday_of_month, on_or_after_weekday,
    previous_weekday_before, weekday_sun0,
};
use crate::error::HolidaysError;
use crate::holiday::{
    Holiday,
    HolidayType::{Bank, Observance, Official},
};
use crate::provider::ProviderBuilder;

pub(crate) fn populate(name: &str, b: &mut ProviderBuilder) -> Result<bool, HolidaysError> {
    match name {
        "USA" => usa(b, false)?,
        "USA/NYSE" => usa(b, true)?,
        "Canada" => canada(b)?,
        "Canada/Alberta"
        | "Canada/BritishColumbia"
        | "Canada/Manitoba"
        | "Canada/NewBrunswick"
        | "Canada/NewfoundlandAndLabrador"
        | "Canada/NorthwestTerritories"
        | "Canada/NovaScotia"
        | "Canada/Nunavut"
        | "Canada/Ontario"
        | "Canada/PrinceEdwardIsland"
        | "Canada/Quebec"
        | "Canada/Saskatchewan"
        | "Canada/Yukon" => {
            canada(b)?;
            canada_region(name, b)?;
        }
        "Mexico" => mexico(b)?,
        "Brazil" => brazil(b)?,
        "Argentina" => argentina(b)?,
        "Colombia" => colombia(b)?,
        "Ecuador" => ecuador(b)?,
        "Venezuela" => venezuela(b)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn usa(b: &mut ProviderBuilder, nyse: bool) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    if !nyse {
        b.christmas_day(Official)?;
    }
    if year >= 1986 {
        b.add_nth_weekday(
            "martinLutherKingDay",
            1,
            MONDAY,
            3,
            &[("en", "Dr. Martin Luther King Jr’s Birthday")],
            Official,
        )?;
    }
    if year >= 1879 {
        let date = if year >= 1968 {
            nth_weekday_of_month(year, 2, MONDAY, 3)?
        } else {
            civil_date(year, 2, 22)?
        };
        b.add_custom(
            "washingtonsBirthday",
            &[("en", "Washington’s Birthday")],
            date,
            Official,
        );
    }
    if nyse {
        b.good_friday(Official)?;
    }
    if year >= 1865 {
        let date = if year >= 1968 {
            last_weekday_of_month(year, 5, MONDAY)?
        } else {
            civil_date(year, 5, 30)?
        };
        b.add_custom("memorialDay", &[("en", "Memorial Day")], date, Official);
    }
    if year >= if nyse { 2022 } else { 2021 } {
        b.add_fixed("juneteenth", 6, 19, &[("en", "Juneteenth")], Official)?;
    }
    if year >= 1776 {
        b.add_fixed("independenceDay", 7, 4, &[("en", "Independence Day")], Official)?;
    }
    if year >= 1887 {
        b.add_nth_weekday("labourDay", 9, MONDAY, 1, &[("en", "Labour Day")], Official)?;
    }
    if !nyse {
        if year >= 1937 {
            let date = if year >= 1970 {
                nth_weekday_of_month(year, 10, MONDAY, 2)?
            } else {
                civil_date(year, 10, 12)?
            };
            b.add_custom("columbusDay", &[("en", "Columbus Day")], date, Official);
        }
        if year >= 1919 {
            let title = if year < 1954 {
                "Armistice Day"
            } else {
                "Veterans Day"
            };
            b.add_fixed("veteransDay", 11, 11, &[("en", title)], Official)?;
        }
    }
    if year >= 1863 {
        b.add_nth_weekday(
            "thanksgivingDay",
            11,
            THURSDAY,
            4,
            &[("en", "Thanksgiving Day")],
            Official,
        )?;
    }
    if nyse {
        b.christmas_day(Official)?;
    }

    // Yasumi observes January 1 on December 31 of the previous year when it is a Saturday.
    // The substitute belongs to the provider year of the original holiday.
    for holiday in b.sorted_holidays_clone() {
        let offset = match weekday_sun0(holiday.date()) {
            SUNDAY => 1,
            SATURDAY => -1,
            _ => continue,
        };
        let date = add_days(holiday.date(), offset)?;
        b.add_substitute(holiday, &[], date, Official)?;
    }
    if nyse {
        nyse_closures(b)?;
    }
    Ok(())
}

fn nyse_closures(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let closures: &[(&str, u8, u8)] = match b.year() {
        2012 => &[("hurricaneSandy1", 10, 29), ("hurricaneSandy2", 10, 30)],
        2001 => &[
            ("groundZero1", 9, 11),
            ("groundZero2", 9, 12),
            ("groundZero3", 9, 13),
            ("groundZero4", 9, 14),
        ],
        2004 => &[("ReaganMourning", 6, 11)],
        2007 => &[("GRFordMourning", 1, 2)],
        2018 => &[("HWBushMourning", 12, 5)],
        2025 => &[("CarterMourning", 1, 9)],
        _ => &[],
    };
    for &(key, month, day) in closures {
        // The PHP constructors for exceptional closures omit the display locale.
        b.add_holiday(Holiday::new_validated(
            key.to_owned(),
            Default::default(),
            civil_date(b.year(), month, day)?,
            "en_US".to_owned(),
            Official,
        ));
    }
    Ok(())
}

fn canada(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.christmas_day(Official)?;
    b.good_friday(Official)?;
    b.easter_monday(Official)?;
    if year >= 1879 {
        b.add_fixed(
            "boxingDay",
            12,
            26,
            &[("en", "Boxing Day"), ("fr", "Lendemain de Noël")],
            Official,
        )?;
        let july_first = civil_date(year, 7, 1)?;
        let day = if year >= 1983 && weekday_sun0(july_first) == SUNDAY {
            2
        } else {
            1
        };
        b.add_fixed("canadaDay", 7, day, &[], Official)?;
    }
    victoria_day(b)?;
    if year >= 1894 {
        b.add_nth_weekday("labourDay", 9, MONDAY, 1, &[], Official)?;
    }
    if year >= 1957 {
        b.add_nth_weekday("thanksgivingDay", 10, MONDAY, 2, &[], Official)?;
    }
    if year >= 1919 {
        b.add_fixed("remembranceDay", 11, 11, &[], Official)?;
    }
    if year >= 2021 {
        b.add_fixed("truthAndReconciliationDay", 9, 30, &[], Official)?;
    }
    Ok(())
}

fn victoria_day(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    if b.year() >= 1845 {
        let date = previous_weekday_before(civil_date(b.year(), 5, 25)?, MONDAY)?;
        b.add_custom("victoriaDay", &[], date, Official);
    }
    Ok(())
}

fn canada_region(name: &str, b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    if year >= 1879 {
        let august_key = match name {
            "Canada/Alberta" => Some("heritageDay"),
            "Canada/BritishColumbia"
            | "Canada/NewBrunswick"
            | "Canada/NorthwestTerritories"
            | "Canada/Nunavut"
            | "Canada/Ontario" => Some("civicHoliday"),
            "Canada/Manitoba" => Some("terryFoxDay"),
            "Canada/NovaScotia" => Some("natalHoliday"),
            "Canada/Saskatchewan" => Some("saskatchewanDay"),
            _ => None,
        };
        if let Some(key) = august_key {
            b.add_nth_weekday(key, 8, MONDAY, 1, &[], Official)?;
        }
    }
    let february_key = match name {
        "Canada/Alberta"
        | "Canada/BritishColumbia"
        | "Canada/NewBrunswick"
        | "Canada/Ontario"
        | "Canada/Saskatchewan"
            if year >= 2009 =>
        {
            Some("familyDay")
        }
        "Canada/Manitoba" if year >= 2008 => Some("louisRielDay"),
        "Canada/NovaScotia" if year >= 2015 => Some("novaScotiaHeritageDay"),
        "Canada/PrinceEdwardIsland" if year >= 2009 => Some("islanderDay"),
        _ => None,
    };
    if let Some(key) = february_key {
        b.add_nth_weekday(key, 2, MONDAY, 3, &[], Official)?;
    }
    match name {
        "Canada/NewfoundlandAndLabrador" => {
            if year >= 1971 {
                newfoundland_bank_day(b, "stPatricksDay", 3, 17, &[("en", "St. Patrick’s Day")])?;
            }
            if year >= 1926 {
                newfoundland_bank_day(b, "orangemensDay", 7, 12, &[])?;
            }
            let st_georges_day = civil_date(year, 4, 23)?;
            let federal_tie = b.holidays.iter().position(|h| h.date() == st_georges_day);
            b.st_georges_day(Official)?;
            if let Some(position) = federal_tie {
                // St. John's midnight precedes Toronto's on the same civil date.
                b.holidays[position..].rotate_right(1);
            }
        }
        "Canada/NorthwestTerritories" => {
            if year >= 1996 {
                b.add_fixed("nationalIndigenousPeoplesDay", 6, 21, &[], Official)?;
            }
            victoria_day(b)?;
        }
        "Canada/Nunavut" => {
            victoria_day(b)?;
            if year >= 1999 {
                b.add_fixed("nunavutDay", 7, 9, &[("en", "Nunavut Day")], Observance)?;
            }
        }
        "Canada/PrinceEdwardIsland" => {
            if year >= 1962 {
                b.add_nth_weekday("goldCupParadeDay", 8, FRIDAY, 3, &[], Official)?;
            }
            victoria_day(b)?;
        }
        "Canada/Quebec" => {
            b.add_fixed("saintJeanBaptisteDay", 6, 24, &[], Official)?;
            if year >= 2003 {
                let date = previous_weekday_before(civil_date(year, 5, 25)?, MONDAY)?;
                b.add_custom("nationalPatriotsDay", &[], date, Official);
            }
        }
        "Canada/Yukon" => {
            if year >= 1897 {
                b.add_nth_weekday("discoveryDay", 8, MONDAY, 3, &[], Official)?;
            }
            if year >= 2009 {
                b.add_nth_weekday("yukonHeritageDay", 8, MONDAY, 1, &[], Official)?;
            }
            if year >= 1996 {
                b.add_fixed("nationalIndigenousPeoplesDay", 6, 21, &[], Official)?;
            }
            victoria_day(b)?;
        }
        _ => victoria_day(b)?,
    }
    Ok(())
}

fn newfoundland_bank_day(
    b: &mut ProviderBuilder,
    key: &str,
    month: u8,
    day: u8,
    names: &[(&str, &str)],
) -> Result<(), HolidaysError> {
    let date = civil_date(b.year(), month, day)?;
    b.add_custom(key, names, date, Bank);
    if matches!(weekday_sun0(date), SATURDAY | SUNDAY)
        && let Some(base) = b.get_holiday(key).cloned()
    {
        b.add_substitute(base, &[], next_weekday_after(date, MONDAY)?, Bank)?;
    }
    Ok(())
}

fn mexico(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.christmas_day(Official)?;
    b.easter_monday(Observance)?;
    b.epiphany(Observance)?;
    b.good_friday(Observance)?;
    b.easter(Observance)?;
    b.assumption_of_mary(Observance)?;
    b.all_saints_day(Observance)?;
    b.immaculate_conception(Observance)?;
    if year >= 1917 {
        b.add_nth_weekday(
            "constitutionDay",
            2,
            MONDAY,
            1,
            &[("en", "Constitution Day"), ("es", "Día de la Constitución")],
            Official,
        )?;
    }
    if year >= 1806 {
        let date = if year >= 2010 {
            nth_weekday_of_month(year, 3, MONDAY, 3)?
        } else {
            civil_date(year, 3, 21)?
        };
        b.add_custom(
            "benitoJuarezBirthday",
            &[
                ("en", "Benito Juárez’s birthday"),
                ("es", "Natalicio de Benito Juárez"),
            ],
            date,
            Official,
        );
    }
    if year >= 1910 {
        b.add_nth_weekday(
            "revolutionDay",
            11,
            MONDAY,
            3,
            &[("en", "Revolution Day"), ("es", "Día de la Revolución")],
            Official,
        )?;
    }
    if year >= 1492 {
        b.add_nth_weekday(
            "discoveryOfAmerica",
            10,
            MONDAY,
            2,
            &[("en", "Discovery of America"), ("es", "Día de la Raza")],
            Observance,
        )?;
    }
    if year >= 1810 {
        b.add_fixed(
            "independenceDay",
            9,
            16,
            &[("en", "Independence Day"), ("es", "Día de la Independencia")],
            Official,
        )?;
    }
    if year >= 1934 && year % 6 == 2 {
        b.add_fixed(
            "transmissionOfFederalPowerDay",
            if year < 2024 { 12 } else { 10 },
            1,
            &[
                ("en", "Transmission of Federal Executive Power"),
                ("es", "Transmisión de Poder Ejecutivo Federal"),
            ],
            Official,
        )?;
    }
    if year >= 1800 {
        b.add_fixed(
            "dayOfTheDeaths",
            11,
            2,
            &[("en", "Day of the Deaths"), ("es", "Día de los Muertos")],
            Observance,
        )?;
    }
    b.add_fixed(
        "christmasEve",
        12,
        24,
        &[("en", "Christmas Eve"), ("es", "Nochebuena")],
        Observance,
    )?;
    b.add_fixed(
        "newYearsEve",
        12,
        31,
        &[("en", "New Year’s Eve"), ("es", "Nochevieja")],
        Observance,
    )?;
    if year >= 1531 {
        b.add_fixed(
            "virginOfGuadalupe",
            12,
            12,
            &[("es", "Día de la Virgen de Guadalupe")],
            Observance,
        )?;
    }
    Ok(())
}

fn brazil(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.international_workers_day(Official)?;
    b.new_years_day(Official)?;
    b.ash_wednesday(Observance)?;
    b.christmas_day(Official)?;
    b.corpus_christi(Observance)?;
    b.easter(Observance)?;
    b.good_friday(Observance)?;
    if year >= 1300 {
        b.add_fixed("allSoulsDay", 11, 2, &[], Official)?;
    }
    if year >= 1700 {
        let easter = b.easter_date()?;
        b.add_custom(
            "carnavalMonday",
            &[("pt", "Segunda-feira de Carnaval")],
            add_days(easter, -48)?,
            Observance,
        );
        b.add_custom(
            "carnavalTuesday",
            &[("pt", "Terça-feira de Carnaval")],
            add_days(easter, -47)?,
            Observance,
        );
    }
    for (since, key, month, day, title) in [
        (1822, "independenceDay", 9, 7, "Dia da Independência do Brasil"),
        (
            1980,
            "ourLadyOfAparecidaDay",
            10,
            12,
            "Dia de Nossa Senhora Aparecida",
        ),
        (
            1889,
            "proclamationOfRepublicDay",
            11,
            15,
            "Dia da Proclamação da República",
        ),
        (1792, "tiradentesDay", 4, 21, "Dia de Tiradentes"),
    ] {
        if year >= since {
            b.add_fixed(key, month, day, &[("pt", title)], Official)?;
        }
    }
    if year >= 2011 {
        b.add_fixed(
            "blackConsciousnessDay",
            11,
            20,
            &[("pt", "Dia Nacional de Zumbi e da Consciência Negra")],
            if year <= 2023 { Observance } else { Official },
        )?;
    }
    Ok(())
}

fn carnival_es_en(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let easter = b.easter_date()?;
    b.add_custom(
        "carnavalMonday",
        &[("es", "Lunes de Carnaval"), ("en", "Carnival Monday")],
        add_days(easter, -48)?,
        Official,
    );
    b.add_custom(
        "carnavalTuesday",
        &[("es", "Martes de Carnaval"), ("en", "Carnival Tuesday")],
        add_days(easter, -47)?,
        Official,
    );
    Ok(())
}

fn argentina(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.christmas_day(Official)?;
    b.good_friday(Official)?;
    if year >= 1700 {
        carnival_es_en(b)?;
    }

    for (since, key, month, day, english, spanish) in [
        (
            2006,
            "remembranceDay",
            3,
            24,
            "Day of Remembrance for Truth and Justice",
            "Día Nacional de la Memoria por la Verdad y la Justicia",
        ),
        (
            1982,
            "malvinasDay",
            4,
            2,
            "Malvinas Day",
            "Día del Veterano y de los Caídos en la Guerra de Malvinas",
        ),
        (
            1810,
            "mayRevolution",
            5,
            25,
            "May Revolution",
            "Día de la Revolución de Mayo",
        ),
        (
            1938,
            "flagDay",
            6,
            20,
            "General Manuel Belgrano Memorial Day",
            "Paso a la Inmortalidad del General Manuel Belgrano",
        ),
        (
            1816,
            "independenceDay",
            7,
            9,
            "Independence Day",
            "Día de la Independencia",
        ),
        (
            1900,
            "immaculateConceptionDay",
            12,
            8,
            "Immaculate Conception Day",
            "Día de la Inmaculada Concepción de María",
        ),
    ] {
        if year >= since {
            b.add_fixed(key, month, day, &[("en", english), ("es", spanish)], Official)?;
        }
    }
    for (since, key, month, day, english, spanish) in [
        (
            1821,
            "generalMartinMigueldeGuemesDay",
            6,
            17,
            "Anniversary of the Passing of General Martín Miguel de Güemes",
            "Paso a la Inmortalidad del General Martín Miguel de Güemes",
        ),
        (
            1850,
            "generalJoseSanMartinDay",
            8,
            17,
            "General José de San Martín Memorial Day",
            "Paso a la Inmortalidad del General José de San Martín",
        ),
        (
            1492,
            "raceDay",
            10,
            12,
            "Day of Respect for Cultural Diversity",
            "Día del Respeto a la Diversidad Cultural",
        ),
        (
            2010,
            "nationalSovereigntyDay",
            11,
            20,
            "National Sovereignty Day",
            "Día de la Soberanía Nacional",
        ),
    ] {
        if year >= since {
            let date = argentina_movable(b, civil_date(year, month, day)?)?;
            b.add_custom(key, &[("en", english), ("es", spanish)], date, Official);
        }
    }
    b.easter(Observance)
}

fn argentina_movable(b: &ProviderBuilder, date: Date) -> Result<Date, HolidaysError> {
    if b.year() < 2017 {
        return Ok(date);
    }
    let offset = match weekday_sun0(date) {
        TUESDAY => -1,
        WEDNESDAY => -2,
        THURSDAY => 4,
        FRIDAY => 3,
        _ => return Ok(date),
    };
    let moved = add_days(date, offset)?;
    Ok(if b.is_holiday(moved) { date } else { moved })
}

fn colombia(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.maundy_thursday(Official)?;
    b.good_friday(Official)?;
    b.international_workers_day(Official)?;
    b.immaculate_conception(Official)?;
    b.christmas_day(Official)?;
    if year >= 1810 {
        b.add_fixed(
            "independenceDay",
            7,
            20,
            &[("es", "Día de la Independencia"), ("en", "Independence Day")],
            Official,
        )?;
    }
    if year >= 1819 {
        b.add_fixed(
            "battleOfBoyacaDay",
            8,
            7,
            &[("es", "Batalla de Boyacá"), ("en", "Battle of Boyacá Day")],
            Official,
        )?;
    }

    let easter = b.easter_date()?;
    type HolidayNames = &'static [(&'static str, &'static str)];
    let shifted: [(&str, Date, HolidayNames); 10] = [
        (
            "epiphany",
            civil_date(year, 1, 6)?,
            &[("es", "Día de los Reyes Magos"), ("en", "Epiphany")],
        ),
        (
            "stJosephsDay",
            civil_date(year, 3, 19)?,
            &[("es", "Día de San José")],
        ),
        (
            "ascensionDay",
            add_days(easter, 39)?,
            &[("es", "Ascensión del Señor"), ("en", "Ascension Day")],
        ),
        (
            "corpusChristi",
            add_days(easter, 60)?,
            &[("es", "Corpus Christi"), ("en", "Corpus Christi")],
        ),
        (
            "sacredHeartDay",
            add_days(easter, 68)?,
            &[
                ("es", "Sagrado Corazón de Jesús"),
                ("en", "Sacred Heart of Jesus"),
            ],
        ),
        (
            "saintsPeterAndPaulDay",
            civil_date(year, 6, 29)?,
            &[
                ("es", "San Pedro y San Pablo"),
                ("en", "Saints Peter and Paul Day"),
            ],
        ),
        (
            "assumptionOfMary",
            civil_date(year, 8, 15)?,
            &[("es", "Asunción de la Virgen"), ("en", "Assumption of Mary")],
        ),
        (
            "columbusDay",
            civil_date(year, 10, 12)?,
            &[("es", "Día de la Raza"), ("en", "Columbus Day")],
        ),
        (
            "allSaintsDay",
            civil_date(year, 11, 1)?,
            &[("es", "Día de Todos los Santos")],
        ),
        (
            "independenceOfCartagenaDay",
            civil_date(year, 11, 11)?,
            &[
                ("es", "Independencia de Cartagena"),
                ("en", "Independence of Cartagena"),
            ],
        ),
    ];
    for (key, date, titles) in shifted {
        b.add_custom(key, titles, on_or_after_weekday(date, MONDAY)?, Official);
    }
    if year >= 2026 {
        b.add_custom(
            "rosaryOfChiquinquiraDay",
            &[
                ("es", "Día de la Virgen de Chiquinquirá"),
                ("en", "Day of Our Lady of the Rosary of Chiquinquirá"),
            ],
            on_or_after_weekday(civil_date(year, 7, 9)?, MONDAY)?,
            Official,
        );
    }
    Ok(())
}

fn ecuador(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.christmas_day(Official)?;
    b.good_friday(Official)?;
    carnival_es_en(b)?;
    b.add_custom(
        "internationalWorkersDay",
        &[],
        ecuador_transfer(civil_date(year, 5, 1)?)?,
        Official,
    );
    for (since, key, month, day, spanish, english) in [
        (
            1822,
            "battleOfPichinchaDay",
            5,
            24,
            "Batalla del Pichincha",
            "Battle of Pichincha",
        ),
        (
            1809,
            "firstCryOfIndependenceDay",
            8,
            10,
            "Primer Grito de Independencia",
            "First Cry of Independence",
        ),
        (
            1820,
            "independenceOfGuayaquilDay",
            10,
            9,
            "Independencia de Guayaquil",
            "Independence of Guayaquil",
        ),
        (1000, "dayOfTheDead", 11, 2, "Día de Difuntos", "Day of the Dead"),
        (
            1820,
            "independenceOfCuencaDay",
            11,
            3,
            "Independencia de Cuenca",
            "Independence of Cuenca",
        ),
    ] {
        if year >= since {
            let date = ecuador_transfer(civil_date(year, month, day)?)?;
            b.add_custom(key, &[("es", spanish), ("en", english)], date, Official);
        }
    }
    Ok(())
}

fn ecuador_transfer(date: Date) -> Result<Date, HolidaysError> {
    let offset = match weekday_sun0(date) {
        TUESDAY | SATURDAY => -1,
        WEDNESDAY => 2,
        THURSDAY | SUNDAY => 1,
        _ => 0,
    };
    add_days(date, offset)
}

fn venezuela(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.christmas_day(Official)?;
    b.maundy_thursday(Official)?;
    b.good_friday(Official)?;
    if year >= 1700 {
        carnival_es_en(b)?;
    }
    for (since, key, month, day, spanish, english) in [
        (
            1810,
            "declarationOfIndependence",
            4,
            19,
            "Declaración de la Independencia",
            "Declaration of Independence",
        ),
        (
            1821,
            "battleOfCarabobo",
            6,
            24,
            "Batalla de Carabobo",
            "Battle of Carabobo",
        ),
        (
            1811,
            "independenceDay",
            7,
            5,
            "Día de la Independencia",
            "Independence Day",
        ),
        (
            1783,
            "simonBolivarBirthday",
            7,
            24,
            "Natalicio del Libertador",
            "Simon Bolivar’s Birthday",
        ),
        (
            1921,
            "dayOfIndigenousResistance",
            10,
            12,
            "Día de la Resistencia Indígena",
            "Day of Indigenous Resistance",
        ),
        (1000, "christmasEve", 12, 24, "Nochebuena", "Christmas Eve"),
        (1000, "newYearsEve", 12, 31, "Nochevieja", "New Year’s Eve"),
    ] {
        if year >= since {
            b.add_fixed(key, month, day, &[("es", spanish), ("en", english)], Official)?;
        }
    }
    Ok(())
}
