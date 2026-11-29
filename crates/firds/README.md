# firds

Unofficial Rust reader for FIRDS, the Financial Instruments Reference Data System. FIRDS lists every instrument traded on EU venues: its ISIN, its issuer, the venues where it trades and from when to when. ESMA (European Securities and Markets Authority) runs it for the EU; since Brexit, the FCA runs its own FIRDS for the UK, with the same file naming. Not affiliated with ESMA or the FCA.

Version 0.0.1 parses FIRDS file names:

- `FULINS_E_20261121_01of02.zip`: weekly full file, one CFI category (here E, equities);
- `DLTINS_20261126_01of04.zip`: daily changes;
- `FULCAN_20261121_01of02.zip`: cancellations (ESMA).

```rust
use firds::{CfiCategory, FileKind, FileName};

let f = FileName::parse("FULINS_E_20261121_01of02.zip").unwrap();
assert_eq!(f.kind, FileKind::Full(CfiCategory::Equity));
assert_eq!((f.part, f.parts), (1, 2));
assert_eq!(f.to_string(), "FULINS_E_20261121_01of02.zip");
```

The tests run on 187 real file names from the ESMA register, from 2017 to 2026, and on the example names of the FCA technical specification. Sources are listed in `tests/data/SOURCES.md`.


Part of the `esma` workspace: <https://github.com/ynss/esma>. License: MIT or Apache-2.0, at your option.
