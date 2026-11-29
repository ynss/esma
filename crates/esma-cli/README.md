# esma-cli

Unofficial command-line tool for data published by ESMA (European Securities and Markets Authority). It installs a binary named `esma`. Not affiliated with ESMA.

```sh
cargo install esma-cli

esma isin FR001400NLM4
esma lei 969500LHIH3NT7PK1V89
esma file FULINS_E_20261121_01of02.zip
esma gap 2024-03-21 2024-03-22
```

Version 0.0.1 checks ISINs and LEIs, reads FIRDS file names and classifies the gap between the end of an old ISIN and the start of a new one.


Part of the `esma` workspace: <https://github.com/ynss/esma>. License: MIT or Apache-2.0, at your option.
