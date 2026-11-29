# Test data sources

Used only by `cargo test`, never compiled into the library. Built in November 2026.

| File | Content | Source |
|---|---|---|
| `successions_fr.csv` | 125 pairs of dates: last trading day of an old ISIN and first trading day of the ISIN that replaced it, for shares traded in France (2017 to 2026) | Computed by this project from the FIRDS register of ESMA, <https://registers.esma.europa.eu>. ESMA authorises reproduction of the information of its registers provided the source is acknowledged. |
