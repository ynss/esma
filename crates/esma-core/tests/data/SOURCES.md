# Test data sources

Real identifiers used only by `cargo test`. They are never compiled into the library. Collected in November 2026.

| File | Content | Source |
|---|---|---|
| `isins.txt` | 1,288 ISINs of shares traded in France (1,286 `FR`, 2 `NL`) | FIRDS register of ESMA, <https://registers.esma.europa.eu>. ESMA authorises reproduction of the information of its registers provided the source is acknowledged. |
| `leis.txt` | 918 LEIs of issuers of these shares | FIRDS (ESMA) and GLEIF records, <https://www.gleif.org>. GLEIF provides LEI data under CC0 1.0. |
| `sirens.txt` | 852 SIRENs, as written in the `registeredAs` field of GLEIF records (some with spaces) | GLEIF API, <https://api.gleif.org>. CC0 1.0. |
| `figis.txt` | 2,000 FIGIs returned by the OpenFIGI mapping API | OpenFIGI, <https://www.openfigi.com>. Bloomberg's terms of service let anyone use, reproduce and redistribute FIGIs. |
