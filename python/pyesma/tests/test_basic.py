"""Tests of the Python package only. Run: python -m pytest"""

import pyesma


def test_valid_isins():
    for isin in ("FR0000184798", "FR001400NLM4", "US0378331005", "DE0007164600", "GB00B03MLX29"):
        assert pyesma.isin_is_valid(isin), isin


def test_invalid_isins():
    for isin in (
        "FR001400NLM5",  # wrong check digit
        "fr001400nlm4",  # lowercase
        "FR001400NLM",  # too short
        "FR001400NLM44",  # too long
        "1R001400NLM4",  # country code must be letters
        "FR001400NL-4",  # forbidden character
        "",
    ):
        assert not pyesma.isin_is_valid(isin), isin


def test_version_is_a_string():
    assert isinstance(pyesma.__version__, str)
