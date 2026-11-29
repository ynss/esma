# esma-lineage

Unofficial ISIN lineage built from ESMA FIRDS data. Not affiliated with ESMA.

When a share goes through a reverse split, a split or some mergers, it usually gets a new ISIN. Version 0.0.1 classifies the gap between the end of the old ISIN and the start of the new one.

Version 0.0.1 contains the date rule at the core of the detection: how the last trading day of the old ISIN relates to the first trading day of the new one.

```rust
use esma_core::Date;
use esma_lineage::{classify_gap, Gap};

// Orpea -> Emeis: old ISIN ended Thursday 21 March 2024, new ISIN started Friday 22 March.
let gap = classify_gap(Date::parse_iso("2024-03-21").unwrap(), Date::parse_iso("2024-03-22").unwrap());
assert_eq!(gap, Gap::NextBusinessDay);
```

In the 125 successions detected on French shares between 2017 and 2026, 117 follow this "next business day" pattern. The tests check all 125.


Part of the `esma` workspace: <https://github.com/ynss/esma>. License: MIT or Apache-2.0, at your option.
