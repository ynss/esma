# esma-fitrs

Unofficial Rust reader for FITRS, the Financial Instruments Transparency System of ESMA (European Securities and Markets Authority): liquidity and volume calculations per instrument under MiFIR. Not affiliated with ESMA.

Version 0.0.1 parses FITRS file names:

- `FULECR_20180106_E_1of1.zip`, `FULNCR_20261121_O_1of13.zip`: full results, equity (ECR) or non-equity (NCR), by category;
- `FULNCR_20230429_NYAR_BOND_1of8.zip`: full non-equity results by sub-class (groups `NYAR` and `SISC` in the names);
- `DLTECR_20261126_1of1.zip`, `DLTNCR_20261125_1of4.zip`: daily changes.

```rust
use esma_fitrs::{FileKind, FileName, Instruments};

let f = FileName::parse("DLTNCR_20261125_1of4.zip").unwrap();
assert_eq!(f.kind, FileKind::Delta(Instruments::NonEquity));
```

The tests run on 125 real file names from the ESMA register.


Part of the `esma` workspace: <https://github.com/ynss/esma>. License: MIT or Apache-2.0, at your option.
