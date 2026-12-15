//! Quick start example compiled and verified in CI.

use laravel_rust_holidays::jiff::civil::date;
use laravel_rust_holidays::{Holidays, HolidaysError, Yasumi};

fn main() -> Result<(), HolidaysError> {
    // Query holidays directly through the Yasumi factory
    let belgium = Yasumi::create_by_iso3166_2("BE", 2026, Some("nl_BE"))?;
    println!(
        "Belgium 2026: {} holidays ({} official)",
        belgium.count(),
        belgium.official().count()
    );

    for holiday in belgium.official().iter() {
        println!("  {} — {}", holiday, holiday.name());
    }

    // Or use the configured Holidays service
    let holidays = Holidays::new("BE", "fr_BE")?;
    let next_day = holidays.next_working_day(date(2026, 7, 20), 1)?;
    println!(
        "2026-07-21 is {:?}; next working day after July 20 is {}",
        holidays.holiday_name(date(2026, 7, 21))?,
        next_day
    );
    Ok(())
}
