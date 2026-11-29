"""Unofficial Python tools for EU market reference data (ESMA registers). Not affiliated with ESMA."""

import re

__version__ = "0.0.1"
__all__ = ["isin_is_valid"]

_ISIN = re.compile(r"[A-Z]{2}[A-Z0-9]{9}[0-9]")


def isin_is_valid(code: str) -> bool:
    """True if `code` is a well-formed ISIN whose check digit matches."""
    if not _ISIN.fullmatch(code):
        return False
    digits = "".join(str(int(c, 36)) for c in code[:11])
    total = 0
    for i, ch in enumerate(reversed(digits)):
        d = int(ch) * (2 if i % 2 == 0 else 1)
        total += d // 10 + d % 10
    return (10 - total % 10) % 10 == int(code[11])
