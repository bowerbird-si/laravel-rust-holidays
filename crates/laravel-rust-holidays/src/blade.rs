//! Oxblade template helper registration (`is_holiday`, `is_working_day`, `holiday_name`).

use std::sync::Arc;

use jiff::civil::Date;
use oxblade::engine::EnvironmentBuilder;
use oxblade::error::{Error, ErrorKind, Result};
use oxblade::loader::Loader;
use oxblade::value::Value;

use crate::service::Holidays;

/// Registers the `is_holiday`, `is_working_day`, and `holiday_name` helpers on an Oxblade
/// environment builder, backed by a configured [`Holidays`] service.
///
/// Helper signatures inside Blade templates:
/// - `is_holiday('2026-07-21')` or `is_holiday('2026-07-21', 'BE')` -> `bool`
/// - `is_working_day('2026-07-21')` or `is_working_day('2026-07-21', 'BE')` -> `bool`
/// - `holiday_name('2026-07-21')`, `holiday_name('2026-07-21', 'BE')`, or
///   `holiday_name('2026-07-21', 'BE', 'fr_BE')` -> `string | null`
///
/// ```
/// use laravel_rust_holidays::{Holidays, blade};
/// use oxblade::{engine::Environment, loader::MemoryLoader};
///
/// let holidays = Holidays::new("BE", "nl_BE").expect("valid Belgium config");
/// let env = blade::register(Environment::builder(MemoryLoader::new()), holidays).build();
/// let rendered = env.render_str("{{ holiday_name('2026-07-21') }}", Default::default())?;
/// assert_eq!(rendered, "Nationale feestdag");
/// # Ok::<(), oxblade::error::Error>(())
/// ```
pub fn register<L: Loader>(builder: EnvironmentBuilder<L>, holidays: Holidays) -> EnvironmentBuilder<L> {
    let h_is_holiday = holidays.clone();
    let h_is_working = holidays.clone();
    let h_name = holidays;

    builder
        .helper(
            "is_holiday",
            Arc::new(move |args| eval_is_holiday(&h_is_holiday, args).map(Value::Bool)),
        )
        .helper(
            "is_working_day",
            Arc::new(move |args| eval_is_working_day(&h_is_working, args).map(Value::Bool)),
        )
        .helper(
            "holiday_name",
            Arc::new(move |args| match eval_holiday_name(&h_name, args)? {
                Some(name) => Ok(Value::string(name)),
                None => Ok(Value::Null),
            }),
        )
}

fn eval_is_holiday(holidays: &Holidays, args: &[Value<'_>]) -> Result<bool> {
    let (date, provider) = parse_date_and_optional_provider("is_holiday", args)?;
    match provider {
        Some(p) => holidays.is_holiday_in(p, date).map_err(render_error),
        None => holidays.is_holiday(date).map_err(render_error),
    }
}

fn eval_is_working_day(holidays: &Holidays, args: &[Value<'_>]) -> Result<bool> {
    let (date, provider) = parse_date_and_optional_provider("is_working_day", args)?;
    match provider {
        Some(p) => holidays.is_working_day_in(p, date).map_err(render_error),
        None => holidays.is_working_day(date).map_err(render_error),
    }
}

fn eval_holiday_name(holidays: &Holidays, args: &[Value<'_>]) -> Result<Option<String>> {
    let [date_val, rest @ ..] = args else {
        return Err(render_error("holiday_name expects a YYYY-MM-DD date string"));
    };
    let date = parse_date_arg("holiday_name", date_val)?;
    let (provider, locale) = match rest {
        [] => (None, None),
        [p] => (opt_str("holiday_name", p)?, None),
        [p, l] => (opt_str("holiday_name", p)?, opt_str("holiday_name", l)?),
        _ => {
            return Err(render_error(
                "holiday_name accepts at most 3 arguments (date, provider, locale)",
            ));
        }
    };

    let cal = match provider {
        Some(p) => holidays
            .calendar_for(p, i32::from(date.year()), locale)
            .map_err(render_error)?,
        None => holidays
            .calendar_for(holidays.default_provider(), i32::from(date.year()), locale)
            .map_err(render_error)?,
    };

    Ok(cal.on(date).as_slice().first().map(|h| h.name()))
}

fn parse_date_and_optional_provider<'s, 'v>(
    name: &str,
    args: &'s [Value<'v>],
) -> Result<(Date, Option<&'s str>)> {
    let [date_val, rest @ ..] = args else {
        return Err(render_error(format!("{name} expects a YYYY-MM-DD date string")));
    };
    let date = parse_date_arg(name, date_val)?;
    let provider = match rest {
        [] => None,
        [p] => opt_str(name, p)?,
        _ => {
            return Err(render_error(format!(
                "{name} accepts at most 2 arguments (date, provider)"
            )));
        }
    };
    Ok((date, provider))
}

fn parse_date_arg(name: &str, value: &Value<'_>) -> Result<Date> {
    let raw = text(value).ok_or_else(|| render_error(format!("{name} expects a YYYY-MM-DD date string")))?;
    raw.trim()
        .parse::<Date>()
        .map_err(|err| render_error(format!("{name} received invalid date '{raw}': {err}")))
}

fn opt_str<'s, 'v>(name: &str, value: &'s Value<'v>) -> Result<Option<&'s str>> {
    if value.is_null() {
        return Ok(None);
    }
    text(value)
        .map(Some)
        .ok_or_else(|| render_error(format!("{name} expects string arguments")))
}

fn text<'s, 'v>(value: &'s Value<'v>) -> Option<&'s str> {
    match value {
        Value::Html(s) => Some(s),
        other => other.as_str(),
    }
}

fn render_error(error: impl std::fmt::Display) -> Error {
    Error::new(ErrorKind::Render, error.to_string(), None)
}
