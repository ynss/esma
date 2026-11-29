# esma

Unofficial Rust tools for EU market reference data. Not affiliated with ESMA (European Securities and Markets Authority), the FCA, GLEIF or Bloomberg.

This crate gathers the crates of the `esma` workspace, so that one dependency is enough:

| Feature | Crate | Content |
|---|---|---|
| always | `esma-core` | ISIN, LEI, MIC, SIREN and FIGI identifiers, dates |
| `firds` (default) | `firds` | FIRDS, the register of instruments traded in the EU |
| `lineage` (default) | `esma-lineage` | ISIN lineage (old ISIN to new ISIN) |
| `fitrs` | `esma-fitrs` | FITRS, liquidity and volumes |
| `esap` | `esma-esap` | European Single Access Point |
| `full` | all of the above | |

```rust
use esma::{Date, Isin};

let isin = Isin::parse("FR001400NLM4").unwrap();
assert_eq!(isin.country(), "FR");

let file = esma::firds::FileName::parse("DLTINS_20261126_01of04.zip").unwrap();
assert_eq!(file.date, Date::new(2026, 11, 26).unwrap());
```

Version 0.0.1: early versions of each crate; see their own pages. Repository: <https://github.com/ynss/esma>. License: MIT or Apache-2.0, at your option.
