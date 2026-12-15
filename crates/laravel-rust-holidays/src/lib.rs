//! Rust port of azuyalabs/yasumi: public holidays and working-day calculations for countries and sub-regions.
//!
//! Upstream: <https://github.com/azuyalabs/yasumi>
//!
//! ```
//! assert_eq!(laravel_rust_holidays::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_holidays::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
