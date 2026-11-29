# esma-core

Unofficial building blocks for working with EU market reference data such as the registers of ESMA (European Securities and Markets Authority). Not affiliated with ESMA.

Version 0.0.1 provides:

- identifiers, each validated when parsed (check digits included): `Isin` (ISO 6166), `Lei` (ISO 17442), `Mic` (ISO 10383), `Siren` (French company number) and `Figi` (Financial Instrument Global Identifier);
- `CfiCategory`, the category of an instrument (first letter of its CFI code), shared by the FIRDS and FITRS crates;
- `Date`, a small calendar date type (parsing of `YYYY-MM-DD` and `YYYYMMDD`, weekdays, day differences).

These types hold rules, not data: they tell whether a code is well formed, not whether it exists.

```rust
use esma_core::{Date, Figi, Isin, Lei, Siren, Weekday};

let isin = Isin::parse("FR001400NLM4").unwrap();
assert_eq!(isin.country(), "FR");
assert!(Isin::parse("FR001400NLM5").is_err()); // wrong check digit
assert!(Lei::parse("969500LHIH3NT7PK1V89").is_ok());
assert_eq!(Siren::parse("401 251 566").unwrap().as_str(), "401251566");
assert!(Figi::parse("BBG001SD4L34").is_ok());
assert_eq!(Date::parse_iso("2024-03-22").unwrap().weekday(), Weekday::Friday);
```

The tests check every identifier type against real data: 1,288 share ISINs from ESMA FIRDS, 918 LEIs and 852 SIRENs from GLEIF, and 2,000 FIGIs from OpenFIGI (the FIGI check-digit rule was first verified on 54,785 of them). Sources are listed in `tests/data/SOURCES.md`.

Part of the `esma` workspace: <https://github.com/ynss/esma>. License: MIT or Apache-2.0, at your option.
