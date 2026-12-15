//! Spain and autonomous community holiday providers ported from `azuyalabs/yasumi` 2.13.0 (MIT).

use crate::calendar::SUNDAY;
use crate::error::HolidaysError;
use crate::holiday::HolidayType::{Observance, Official, Other};
use crate::provider::ProviderBuilder;

pub(crate) fn populate(name: &str, b: &mut ProviderBuilder) -> Result<bool, HolidaysError> {
    let year = b.year();
    // Initialize the parent first so the final stable sort preserves PHP's same-day order.
    match name {
        "Spain" => national(b)?,
        "Spain/Andalusia" => {
            national(b)?;
            b.maundy_thursday(Observance)?;
            if year >= 1980 {
                b.add_fixed("andalusiaDay", 2, 28, &[("es", "Día de Andalucía")], Official)?;
            }
        }
        "Spain/Aragon" => {
            national(b)?;
            b.maundy_thursday(Observance)?;
            b.st_georges_day(Observance)?;
        }
        "Spain/Asturias" => {
            national(b)?;
            b.st_josephs_day(Observance)?;
            b.maundy_thursday(Observance)?;
            if year >= 1984 {
                b.add_fixed("asturiasDay", 9, 8, &[("es", "Día de Asturias")], Official)?;
            }
        }
        "Spain/BalearicIslands" => {
            national(b)?;
            b.st_josephs_day(Observance)?;
            b.maundy_thursday(Observance)?;
            b.easter_monday(Observance)?;
            b.st_stephens_day(Observance)?;
            if year >= 1983 {
                b.add_fixed(
                    "balearicIslandsDay",
                    3,
                    1,
                    &[
                        ("ca", "Diada de les Illes Balears"),
                        ("es", "Día de les Illes Balears"),
                    ],
                    Official,
                )?;
            }
        }
        "Spain/BasqueCountry" => {
            national(b)?;
            b.maundy_thursday(Observance)?;
            b.easter_monday(Observance)?;
            if (2011..=2013).contains(&year) {
                // Yasumi uses the Spanish locale key for this Basque name.
                b.add_fixed("basqueCountryDay", 10, 25, &[("es", "Euskadi Eguna")], Official)?;
            }
        }
        "Spain/CanaryIslands" => {
            national(b)?;
            b.maundy_thursday(Observance)?;
            if year >= 1984 {
                b.add_fixed(
                    "canaryIslandsDay",
                    5,
                    30,
                    &[("es", "Día de las Canarias")],
                    Official,
                )?;
            }
        }
        "Spain/Cantabria" => {
            national(b)?;
            b.maundy_thursday(Observance)?;
            if year >= 1967 {
                b.add_nth_weekday(
                    "cantabriaDay",
                    8,
                    SUNDAY,
                    2,
                    &[("es", "Día de Cantabria")],
                    Official,
                )?;
            }
        }
        "Spain/CastileAndLeon" => {
            national(b)?;
            b.maundy_thursday(Observance)?;
            if year >= 1976 {
                b.add_fixed(
                    "castileAndLeonDay",
                    4,
                    23,
                    &[("es", "Día de Castilla y León")],
                    Official,
                )?;
            }
        }
        "Spain/CastillaLaMancha" => {
            national(b)?;
            b.st_josephs_day(Observance)?;
            b.maundy_thursday(Observance)?;
            if year >= 1984 {
                b.add_fixed(
                    "castillaLaManchaDay",
                    5,
                    31,
                    &[("es", "Día de la Región Castilla-La Mancha")],
                    Official,
                )?;
            }
        }
        "Spain/Catalonia" => {
            national(b)?;
            b.easter_monday(Observance)?;
            b.st_johns_day(Observance)?;
            b.st_stephens_day(Observance)?;
            if year >= 1886 {
                b.add_fixed(
                    "nationalCataloniaDay",
                    9,
                    11,
                    &[
                        ("ca", "Diada Nacional de Catalunya"),
                        ("es", "Diada Nacional de Cataluña"),
                    ],
                    Official,
                )?;
            }
        }
        "Spain/Ceuta" => {
            national(b)?;
            b.maundy_thursday(Observance)?;
            if year >= 1416 {
                b.add_fixed("ceutaDay", 9, 2, &[("es", "Día de Ceuta")], Official)?;
            }
        }
        "Spain/CommunityOfMadrid" => {
            national(b)?;
            b.st_josephs_day(Observance)?;
            b.maundy_thursday(Observance)?;
            b.corpus_christi(Observance)?;
            b.add_fixed(
                "dosdeMayoUprisingDay",
                5,
                2,
                &[("es", "Fiesta de la Comunidad de Madrid")],
                Official,
            )?;
        }
        "Spain/Extremadura" => {
            national(b)?;
            b.maundy_thursday(Observance)?;
            if year >= 1985 {
                b.add_fixed("extremaduraDay", 9, 8, &[("es", "Día de Extremadura")], Official)?;
            }
        }
        "Spain/Galicia" => {
            national(b)?;
            b.st_josephs_day(Observance)?;
            b.maundy_thursday(Observance)?;
            if year >= 1991 {
                b.add_fixed(
                    "galicianLiteratureDay",
                    5,
                    17,
                    &[
                        ("es", "Día de las Letras Gallegas"),
                        ("gl", "Día das Letras Galegas"),
                    ],
                    Official,
                )?;
            }
            if year >= 2000 {
                b.add_fixed("stJamesDay", 7, 25, &[("es", "Santiago Apostol")], Official)?;
            }
        }
        "Spain/LaRioja" => {
            national(b)?;
            b.maundy_thursday(Observance)?;
            if year >= 1983 {
                b.add_fixed("laRiojaDay", 6, 9, &[("es", "Día de La Rioja")], Official)?;
            }
        }
        "Spain/Melilla" => {
            national(b)?;
            b.st_josephs_day(Observance)?;
            b.maundy_thursday(Observance)?;
        }
        "Spain/Navarre" => {
            national(b)?;
            b.st_josephs_day(Observance)?;
            b.maundy_thursday(Observance)?;
            b.easter_monday(Observance)?;
        }
        "Spain/RegionOfMurcia" => {
            national(b)?;
            b.st_josephs_day(Observance)?;
            b.maundy_thursday(Observance)?;
            if year >= 1983 {
                b.add_fixed(
                    "murciaDay",
                    6,
                    9,
                    &[("es", "Día de la Región de Murcia")],
                    Official,
                )?;
            }
        }
        "Spain/ValencianCommunity" => {
            national(b)?;
            b.st_josephs_day(Observance)?;
            b.easter_monday(Observance)?;
            if year >= 1239 {
                b.add_fixed(
                    "valencianCommunityDay",
                    10,
                    9,
                    &[
                        ("ca", "Diada Nacional del País Valencià"),
                        ("es", "Día de la Comunidad Valenciana"),
                    ],
                    Official,
                )?;
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn national(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.new_years_day(Official)?;
    b.valentines_day(Other)?;
    b.international_workers_day(Official)?;
    b.epiphany(Official)?;
    b.good_friday(Official)?;
    b.easter(Observance)?;
    b.assumption_of_mary(Official)?;
    b.all_saints_day(Official)?;
    b.immaculate_conception(Official)?;
    b.christmas_day(Official)?;
    if b.year() >= 1981 {
        b.add_fixed(
            "nationalDay",
            10,
            12,
            &[
                ("ca", "Festa Nacional d’Espanya"),
                ("es", "Fiesta Nacional de España"),
            ],
            Official,
        )?;
    }
    if b.year() >= 1978 {
        b.add_fixed(
            "constitutionDay",
            12,
            6,
            &[("ca", "Dia de la Constitució"), ("es", "Día de la Constitución")],
            Official,
        )?;
    }
    Ok(())
}
