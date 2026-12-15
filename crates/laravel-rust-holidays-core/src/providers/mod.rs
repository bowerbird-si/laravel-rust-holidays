//! Holiday provider implementations ported from `azuyalabs/yasumi` 2.13.0.
//!
//! All 160 providers (51 countries, 108 sub-regions, plus the `Czechia` alias) are organized into
//! six regional modules.

mod americas;
mod asia_pacific_africa;
mod dach;
mod europe_east;
mod europe_west;
mod spain;

use crate::error::HolidaysError;
use crate::provider::ProviderBuilder;

pub(crate) fn populate_provider(name: &str, b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    if europe_west::populate(name, b)? {
        return Ok(());
    }
    if dach::populate(name, b)? {
        return Ok(());
    }
    if europe_east::populate(name, b)? {
        return Ok(());
    }
    if spain::populate(name, b)? {
        return Ok(());
    }
    if americas::populate(name, b)? {
        return Ok(());
    }
    if asia_pacific_africa::populate(name, b)? {
        return Ok(());
    }
    Err(HolidaysError::ProviderNotFound {
        name: name.to_string(),
    })
}
