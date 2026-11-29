# esma

Unofficial Rust tools for EU market reference data published by ESMA. Not affiliated with ESMA, the FCA, GLEIF or Bloomberg.

| Crate | Topic | 0.0.1 contains |
|---|---|---|
| `esma` | One crate that gathers all the others behind features | Re-exports |
| `esma-core` | Shared building blocks | ISIN, LEI, MIC, SIREN and FIGI validation, calendar dates |
| `firds` | FIRDS, the register of instruments traded in the EU (same format at the FCA) | FIRDS file names |
| `esma-lineage` | ISIN lineage (old ISIN to new ISIN) | Gap classification between two ISINs |
| `esma-fitrs` | FITRS, liquidity and volumes | FITRS file names |
| `esma-esap` | European Single Access Point | Information categories, key dates |
| `esma-cli` | Command line, binary `esma` | `isin`, `lei`, `file`, `gap` |

The crates hold code only, no data. They do not access the network and do not write files.

The Python package `pyesma` is in `python/`. The crates and `pyesma` share one version number.

Every 0.0.1 function is tested on real data: 1,288 share ISINs and file names from ESMA, 918 LEIs and 852 SIRENs from GLEIF, 2,000 FIGIs from OpenFIGI, and the dates of 125 ISIN changes on French shares between 2017 and 2026. These files are used by `cargo test` only; their sources are listed in each `tests/data/SOURCES.md`.

License: MIT or Apache-2.0, at your option.
