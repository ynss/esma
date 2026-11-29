# esma-esap

Unofficial helpers for ESAP, the European Single Access Point: the EU portal that will gather the information published by companies (regulated information, insider dealings, short positions…). Not affiliated with ESMA.

Version 0.0.1 contains:

- `Category`: four kinds of information useful to follow listed issuers, with their legal basis (inside information, managers' transactions, major holdings, net short positions);
- the key dates, checked in November 2026: collection from 10 July 2026 for a first phase (Transparency Directive, Prospectus and Short Selling regulations; MAR comes in a later phase), and public access by 10 July 2027 at the latest.

```rust
use esma_core::Date;
use esma_esap::{is_publicly_accessible, Category};

assert_eq!(Category::ManagersTransactions.legal_basis(), "MAR, Article 19");
assert!(!is_publicly_accessible(Date::new(2027, 7, 9).unwrap()));
```


Part of the `esma` workspace: <https://github.com/ynss/esma>. License: MIT or Apache-2.0, at your option.
