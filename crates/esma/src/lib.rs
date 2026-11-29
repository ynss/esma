//! Unofficial Rust tools for EU market reference data. Not affiliated with ESMA, the FCA,
//! GLEIF or Bloomberg.
//!
//! This crate gathers the crates of the `esma` workspace behind features, so that one
//! dependency is enough. Identifiers and dates from `esma-core` are always available at the
//! root; each other crate is a module enabled by its feature (`firds` and `lineage` by
//! default, `full` for everything).

pub use esma_core::{CfiCategory, Date, Error, Figi, Isin, Lei, Mic, Siren, Weekday};

/// FIRDS, the register of instruments traded in the EU (crate `firds`).
#[cfg(feature = "firds")]
pub use ::firds;

/// ISIN lineage, old ISIN to new ISIN (crate `esma-lineage`).
#[cfg(feature = "lineage")]
pub use esma_lineage as lineage;

/// FITRS, liquidity and volumes (crate `esma-fitrs`).
#[cfg(feature = "fitrs")]
pub use esma_fitrs as fitrs;

/// ESAP, the European Single Access Point (crate `esma-esap`).
#[cfg(feature = "esap")]
pub use esma_esap as esap;

/// Compiles the code examples of the README as tests.
#[doc = include_str!("../README.md")]
#[cfg(all(doctest, feature = "firds"))]
pub struct ReadmeDoctests;

#[cfg(test)]
mod tests {
    #[test]
    fn reexports() {
        assert_eq!(crate::Isin::parse("NL00150001Q9").unwrap().country(), "NL");
        assert!(crate::Figi::parse("BBG001SD4L34").is_ok());
        assert_eq!(
            crate::Siren::parse("401 251 566").unwrap().as_str(),
            "401251566"
        );
        #[cfg(feature = "firds")]
        assert!(crate::firds::FileName::parse("DLTINS_20261126_01of04.zip").is_ok());
        #[cfg(feature = "lineage")]
        {
            let d = |s| crate::Date::parse_iso(s).unwrap();
            assert!(
                crate::lineage::classify_gap(d("2021-01-15"), d("2021-01-18"))
                    .is_typical_succession()
            );
        }
    }
}
