# pyesma

Unofficial Python tools for EU market reference data published by ESMA (European Securities and Markets Authority). Not affiliated with ESMA.

Version 0.0.1 holds one function:

```python
import pyesma

pyesma.isin_is_valid("FR001400NLM4")   # True
pyesma.isin_is_valid("FR001400NLM5")   # False (wrong check digit)
```

Repository: <https://github.com/ynss/esma>.

The package has the same version number as the Rust crates of the repository.

License: MIT or Apache-2.0, at your option.
