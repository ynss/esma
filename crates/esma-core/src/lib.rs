//! Unofficial building blocks for working with data published by ESMA
//! (European Securities and Markets Authority). Not affiliated with ESMA.
//!
//! Version 0.0.1 provides:
//! - identifiers validated when parsed: [`Isin`] (ISO 6166), [`Lei`] (ISO 17442),
//!   [`Mic`] (ISO 10383), [`Siren`] (French company number) and [`Figi`] (OMG standard);
//! - [`Date`], a small calendar date type shared by the other crates of the workspace.
//!
//! These types hold rules, not data: they check that a code is well formed, but they do not
//! know whether it exists. A value of type [`Isin`] can only be built through
//! [`Isin::parse`], so any `Isin` in a program is known to be well formed, check digit included.

use std::fmt;
use std::str::FromStr;

/// Why an identifier or a date could not be parsed.
///
/// New variants may be added in later versions, so a `match` on it needs a `_` arm.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The input does not have the expected number of characters.
    Length {
        /// Expected number of characters.
        expected: usize,
        /// Number of characters found.
        found: usize,
    },
    /// A character is not allowed at this position.
    Character {
        /// Position of the character (0-based).
        position: usize,
        /// The character found.
        found: char,
    },
    /// The code starts with a prefix that this kind of identifier never uses
    /// (for example `GB` for a FIGI).
    Prefix,
    /// The check digit (or check digits) does not match the rest of the code.
    CheckDigit,
    /// The date is not well formed or does not exist in the calendar.
    InvalidDate,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Length { expected, found } => {
                write!(f, "expected {expected} characters, found {found}")
            }
            Error::Character { position, found } => {
                write!(f, "character {found:?} not allowed at position {position}")
            }
            Error::Prefix => write!(f, "prefix never used by this identifier"),
            Error::CheckDigit => write!(f, "check digit does not match"),
            Error::InvalidDate => write!(f, "invalid date"),
        }
    }
}

impl std::error::Error for Error {}

/// Returns the bytes of `s` if it is pure ASCII.
fn ascii(s: &str) -> Result<&[u8], Error> {
    match s.char_indices().find(|(_, c)| !c.is_ascii()) {
        Some((position, found)) => Err(Error::Character { position, found }),
        None => Ok(s.as_bytes()),
    }
}

fn expect_len(b: &[u8], expected: usize) -> Result<(), Error> {
    if b.len() == expected {
        Ok(())
    } else {
        Err(Error::Length {
            expected,
            found: b.len(),
        })
    }
}

fn upper_or_digit(c: u8) -> bool {
    c.is_ascii_uppercase() || c.is_ascii_digit()
}

/// Value of a character in ISO check-digit schemes: `0`-`9` keep their value, `A`-`Z` become 10-35.
fn value(c: u8) -> u32 {
    if c.is_ascii_digit() {
        u32::from(c - b'0')
    } else {
        u32::from(c - b'A') + 10
    }
}

// ---------------------------------------------------------------- ISIN

/// An ISIN (ISO 6166): a two-letter country prefix, nine letters or digits and one check digit.
///
/// Example: `FR0000184798`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Isin(String);

impl Isin {
    /// Parses an ISIN and verifies its check digit.
    pub fn parse(s: &str) -> Result<Self, Error> {
        let b = ascii(s)?;
        expect_len(b, 12)?;
        for (position, &c) in b.iter().enumerate() {
            let ok = match position {
                0 | 1 => c.is_ascii_uppercase(),
                11 => c.is_ascii_digit(),
                _ => upper_or_digit(c),
            };
            if !ok {
                return Err(Error::Character {
                    position,
                    found: char::from(c),
                });
            }
        }
        if isin_check_digit(&b[..11]) != u32::from(b[11] - b'0') {
            return Err(Error::CheckDigit);
        }
        Ok(Isin(s.to_owned()))
    }

    /// The ISIN as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The two-letter country prefix, for example `FR`.
    pub fn country(&self) -> &str {
        &self.0[..2]
    }
}

/// Luhn check digit over the digits obtained by writing each letter as its two-digit value.
fn isin_check_digit(body: &[u8]) -> u32 {
    let mut digits = Vec::with_capacity(22);
    for &c in body {
        let v = value(c);
        if v >= 10 {
            digits.push(v / 10);
        }
        digits.push(v % 10);
    }
    let mut sum = 0;
    for (i, &d) in digits.iter().rev().enumerate() {
        let mut x = d;
        if i % 2 == 0 {
            x *= 2;
            if x > 9 {
                x -= 9;
            }
        }
        sum += x;
    }
    (10 - sum % 10) % 10
}

// ---------------------------------------------------------------- LEI

/// A LEI, Legal Entity Identifier (ISO 17442): 18 letters or digits and two check digits
/// (ISO 7064, MOD 97-10). It identifies a company, not a security.
///
/// Example: `969500LHIH3NT7PK1V89`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Lei(String);

impl Lei {
    /// Parses a LEI and verifies its two check digits.
    pub fn parse(s: &str) -> Result<Self, Error> {
        let b = ascii(s)?;
        expect_len(b, 20)?;
        for (position, &c) in b.iter().enumerate() {
            let ok = if position >= 18 {
                c.is_ascii_digit()
            } else {
                upper_or_digit(c)
            };
            if !ok {
                return Err(Error::Character {
                    position,
                    found: char::from(c),
                });
            }
        }
        let mut rem = 0;
        for &c in b {
            let v = value(c);
            rem = if v < 10 {
                (rem * 10 + v) % 97
            } else {
                (rem * 100 + v) % 97
            };
        }
        if rem != 1 {
            return Err(Error::CheckDigit);
        }
        Ok(Lei(s.to_owned()))
    }

    /// The LEI as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// ---------------------------------------------------------------- MIC

/// A MIC, Market Identifier Code (ISO 10383): four letters or digits naming a trading venue.
///
/// Example: `XPAR` (Euronext Paris).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Mic(String);

impl Mic {
    /// Parses a MIC. There is no check digit: only the format is verified.
    pub fn parse(s: &str) -> Result<Self, Error> {
        let b = ascii(s)?;
        expect_len(b, 4)?;
        if let Some((position, &c)) = b.iter().enumerate().find(|(_, c)| !upper_or_digit(**c)) {
            return Err(Error::Character {
                position,
                found: char::from(c),
            });
        }
        Ok(Mic(s.to_owned()))
    }

    /// The MIC as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// ---------------------------------------------------------------- SIREN

/// A SIREN: the 9-digit number of a French company in the INSEE register (SIRENE), whose
/// last digit is a Luhn check digit.
///
/// Spaces are ignored, since the number is often written in groups of three: `401 251 566`
/// and `401251566` give the same SIREN.
///
/// Example: `401251566`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Siren(String);

impl Siren {
    /// Parses a SIREN and verifies its check digit. Spaces are ignored; in an
    /// [`Error::Length`], `found` counts the digits only.
    pub fn parse(s: &str) -> Result<Self, Error> {
        let b = ascii(s)?;
        let mut digits = String::with_capacity(9);
        for (position, &c) in b.iter().enumerate() {
            match c {
                b' ' => {}
                b'0'..=b'9' => digits.push(char::from(c)),
                _ => {
                    return Err(Error::Character {
                        position,
                        found: char::from(c),
                    });
                }
            }
        }
        if digits.len() != 9 {
            return Err(Error::Length {
                expected: 9,
                found: digits.len(),
            });
        }
        if !luhn_valid(digits.as_bytes()) {
            return Err(Error::CheckDigit);
        }
        Ok(Siren(digits))
    }

    /// The SIREN as 9 digits, without spaces.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Luhn check over ASCII digits: from the right, every second digit is doubled (minus 9
/// when above 9), and the total must be a multiple of 10.
fn luhn_valid(digits: &[u8]) -> bool {
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &c)| {
            let d = u32::from(c - b'0');
            if i % 2 == 1 {
                let x = d * 2;
                if x > 9 { x - 9 } else { x }
            } else {
                d
            }
        })
        .sum();
    sum % 10 == 0
}

// ---------------------------------------------------------------- FIGI

/// Two-letter prefixes that a FIGI never uses.
const FIGI_FORBIDDEN_PREFIXES: [&str; 7] = ["BS", "BM", "GG", "GB", "GH", "KY", "VG"];

/// A FIGI, Financial Instrument Global Identifier (standard of the Object Management Group):
/// 12 characters, digits and consonants only, `G` in third position, and a check digit.
///
/// Example: `BBG001SD4L34`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Figi(String);

impl Figi {
    /// Parses a FIGI and verifies its check digit.
    pub fn parse(s: &str) -> Result<Self, Error> {
        let b = ascii(s)?;
        expect_len(b, 12)?;
        for (position, &c) in b.iter().enumerate() {
            let ok = match position {
                2 => c == b'G',
                11 => c.is_ascii_digit(),
                _ => c.is_ascii_digit() || (c.is_ascii_uppercase() && !b"AEIOU".contains(&c)),
            };
            if !ok {
                return Err(Error::Character {
                    position,
                    found: char::from(c),
                });
            }
        }
        if FIGI_FORBIDDEN_PREFIXES.contains(&&s[..2]) {
            return Err(Error::Prefix);
        }
        if figi_check_digit(&b[..11]) != u32::from(b[11] - b'0') {
            return Err(Error::CheckDigit);
        }
        Ok(Figi(s.to_owned()))
    }

    /// The FIGI as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// FIGI check digit: each character takes its value (`0`-`9`, then `A` = 10 … `Z` = 35),
/// the value of every second character (2nd, 4th…) is doubled, and the digits of all the
/// values are added up.
fn figi_check_digit(body: &[u8]) -> u32 {
    let mut sum = 0;
    for (i, &c) in body.iter().enumerate() {
        let mut v = value(c);
        if i % 2 == 1 {
            v *= 2;
        }
        sum += v / 10 + v % 10;
    }
    (10 - sum % 10) % 10
}

// ---------------------------------------------------------------- CFI category

/// Category of an instrument: the first letter of its CFI code (ISO 10962).
///
/// Only the ten categories used by ESMA's FIRDS and FITRS files are listed; FIRDS weekly
/// full files and FITRS results are split by this letter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CfiCategory {
    /// `C`: collective investment vehicles (funds).
    CollectiveInvestment,
    /// `D`: debt instruments (bonds…).
    Debt,
    /// `E`: equities (shares…).
    Equity,
    /// `F`: futures.
    Futures,
    /// `H`: non-listed and complex listed options.
    NonListedOptions,
    /// `I`: spot.
    Spot,
    /// `J`: forwards.
    Forwards,
    /// `O`: listed options.
    Options,
    /// `R`: entitlements (rights, warrants…).
    Entitlements,
    /// `S`: swaps.
    Swaps,
}

impl CfiCategory {
    /// The ten categories used by FIRDS and FITRS.
    pub const ALL: [CfiCategory; 10] = [
        CfiCategory::CollectiveInvestment,
        CfiCategory::Debt,
        CfiCategory::Equity,
        CfiCategory::Futures,
        CfiCategory::NonListedOptions,
        CfiCategory::Spot,
        CfiCategory::Forwards,
        CfiCategory::Options,
        CfiCategory::Entitlements,
        CfiCategory::Swaps,
    ];

    /// The CFI letter of this category.
    pub fn letter(self) -> char {
        match self {
            CfiCategory::CollectiveInvestment => 'C',
            CfiCategory::Debt => 'D',
            CfiCategory::Equity => 'E',
            CfiCategory::Futures => 'F',
            CfiCategory::NonListedOptions => 'H',
            CfiCategory::Spot => 'I',
            CfiCategory::Forwards => 'J',
            CfiCategory::Options => 'O',
            CfiCategory::Entitlements => 'R',
            CfiCategory::Swaps => 'S',
        }
    }

    /// The category for a CFI letter, if FIRDS and FITRS use it.
    pub fn from_letter(c: char) -> Option<CfiCategory> {
        CfiCategory::ALL.into_iter().find(|cat| cat.letter() == c)
    }
}

macro_rules! text_impls {
    ($($t:ident),*) => {$(
        impl fmt::Display for $t {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
        impl FromStr for $t {
            type Err = Error;
            fn from_str(s: &str) -> Result<Self, Error> {
                $t::parse(s)
            }
        }
        impl AsRef<str> for $t {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }
    )*};
}
text_impls!(Isin, Lei, Mic, Siren, Figi);

// ---------------------------------------------------------------- Date

/// A calendar date (proleptic Gregorian calendar), without time or time zone.
///
/// Dates compare chronologically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

/// A day of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weekday {
    /// Monday.
    Monday,
    /// Tuesday.
    Tuesday,
    /// Wednesday.
    Wednesday,
    /// Thursday.
    Thursday,
    /// Friday.
    Friday,
    /// Saturday.
    Saturday,
    /// Sunday.
    Sunday,
}

impl Weekday {
    /// The weekday of a day counted from 1970-01-01, which was a Thursday.
    pub fn from_days(days: i64) -> Weekday {
        match (days + 3).rem_euclid(7) {
            0 => Weekday::Monday,
            1 => Weekday::Tuesday,
            2 => Weekday::Wednesday,
            3 => Weekday::Thursday,
            4 => Weekday::Friday,
            5 => Weekday::Saturday,
            _ => Weekday::Sunday,
        }
    }

    /// Saturday or Sunday.
    pub fn is_weekend(self) -> bool {
        matches!(self, Weekday::Saturday | Weekday::Sunday)
    }
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn number(digits: &[u8]) -> Option<u32> {
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some(digits.iter().fold(0, |n, d| n * 10 + u32::from(d - b'0')))
}

impl Date {
    /// Builds a date, checking that it exists (for example, no 29 February 2023).
    ///
    /// The year must be between 0 and 9999, so that every date prints as `YYYY-MM-DD`
    /// and parses back to the same value.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, Error> {
        if !(0..=9999).contains(&year)
            || !(1..=12).contains(&month)
            || day == 0
            || day > days_in_month(year, month)
        {
            return Err(Error::InvalidDate);
        }
        Ok(Date { year, month, day })
    }

    /// Parses `YYYY-MM-DD`, for example `2024-03-22`.
    pub fn parse_iso(s: &str) -> Result<Self, Error> {
        let b = ascii(s)?;
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return Err(Error::InvalidDate);
        }
        Self::from_parts(&b[0..4], &b[5..7], &b[8..10])
    }

    /// Writes the date as `YYYYMMDD`, the form used in ESMA file names, for example
    /// `20261121`. [`Date::parse_compact`] reads it back.
    pub fn to_compact(self) -> String {
        format!("{:04}{:02}{:02}", self.year, self.month, self.day)
    }

    /// Parses `YYYYMMDD`, the form used in ESMA file names, for example `20261121`.
    pub fn parse_compact(s: &str) -> Result<Self, Error> {
        let b = ascii(s)?;
        if b.len() != 8 {
            return Err(Error::InvalidDate);
        }
        Self::from_parts(&b[0..4], &b[4..6], &b[6..8])
    }

    fn from_parts(y: &[u8], m: &[u8], d: &[u8]) -> Result<Self, Error> {
        match (number(y), number(m), number(d)) {
            (Some(y), Some(m), Some(d)) => Date::new(y as i32, m as u8, d as u8),
            _ => Err(Error::InvalidDate),
        }
    }

    /// The year.
    pub fn year(self) -> i32 {
        self.year
    }

    /// The month, from 1 to 12.
    pub fn month(self) -> u8 {
        self.month
    }

    /// The day of the month, from 1 to 31.
    pub fn day(self) -> u8 {
        self.day
    }

    /// Number of days since 1970-01-01 (negative before that date).
    pub fn to_days(self) -> i64 {
        // Algorithm "days_from_civil" by Howard Hinnant.
        let m = i64::from(self.month);
        let y = i64::from(self.year) - i64::from(m <= 2);
        let era = (if y >= 0 { y } else { y - 399 }) / 400;
        let yoe = y - era * 400;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The day of the week.
    pub fn weekday(self) -> Weekday {
        Weekday::from_days(self.to_days())
    }

    /// Calendar days from `self` to `other`: positive if `other` is later, negative if earlier.
    pub fn days_until(self, other: Date) -> i64 {
        other.to_days() - self.to_days()
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for Date {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Error> {
        Date::parse_iso(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_share_isin_from_firds_is_valid() {
        let isins = include_str!("../tests/data/isins.txt");
        let mut n = 0;
        for line in isins.lines() {
            Isin::parse(line).unwrap_or_else(|e| panic!("{line}: {e}"));
            n += 1;
        }
        assert_eq!(n, 1288);
    }

    #[test]
    fn isin_errors() {
        assert_eq!(Isin::parse("FR0000184797"), Err(Error::CheckDigit));
        assert_eq!(
            Isin::parse("FR000018479"),
            Err(Error::Length {
                expected: 12,
                found: 11
            })
        );
        assert_eq!(
            Isin::parse("fr0000184798"),
            Err(Error::Character {
                position: 0,
                found: 'f'
            })
        );
        assert!(Isin::parse("FR000018479É").is_err());
        assert_eq!(Isin::parse("NL00150001Q9").unwrap().country(), "NL");
    }

    #[test]
    fn every_lei_from_gleif_is_valid() {
        let leis = include_str!("../tests/data/leis.txt");
        let mut n = 0;
        for line in leis.lines() {
            Lei::parse(line).unwrap_or_else(|e| panic!("{line}: {e}"));
            n += 1;
        }
        assert_eq!(n, 918);
    }

    #[test]
    fn lei_errors() {
        assert!(Lei::parse("969500LHIH3NT7PK1V89").is_ok());
        assert_eq!(Lei::parse("969500LHIH3NT7PK1V88"), Err(Error::CheckDigit));
        assert!(Lei::parse("969500LHIH3NT7PK1VA9").is_err());
    }

    #[test]
    fn every_siren_from_gleif_is_valid() {
        // Raw `registeredAs` values of French companies in GLEIF records, some with spaces.
        let sirens = include_str!("../tests/data/sirens.txt");
        let mut n = 0;
        for line in sirens.lines() {
            Siren::parse(line).unwrap_or_else(|e| panic!("{line}: {e}"));
            n += 1;
        }
        assert_eq!(n, 852);
    }

    #[test]
    fn siren_errors() {
        assert_eq!(Siren::parse("401 251 566").unwrap().as_str(), "401251566");
        assert_eq!(Siren::parse("401251566").unwrap().to_string(), "401251566");
        assert_eq!(Siren::parse("401251567"), Err(Error::CheckDigit));
        assert_eq!(
            Siren::parse("40125156"),
            Err(Error::Length {
                expected: 9,
                found: 8
            })
        );
        assert_eq!(
            Siren::parse("40125156A"),
            Err(Error::Character {
                position: 8,
                found: 'A'
            })
        );
    }

    #[test]
    fn every_figi_from_openfigi_is_valid() {
        let figis = include_str!("../tests/data/figis.txt");
        let mut n = 0;
        for line in figis.lines() {
            Figi::parse(line).unwrap_or_else(|e| panic!("{line}: {e}"));
            n += 1;
        }
        assert_eq!(n, 2000);
    }

    #[test]
    fn figi_errors() {
        assert!(Figi::parse("BBG001SD4L34").is_ok());
        assert_eq!(Figi::parse("BBG001SD4L35"), Err(Error::CheckDigit));
        assert_eq!(
            Figi::parse("BBG001SD4L3"),
            Err(Error::Length {
                expected: 12,
                found: 11
            })
        );
        assert_eq!(
            Figi::parse("BBA001SD4L34"),
            Err(Error::Character {
                position: 2,
                found: 'A'
            })
        );
        assert_eq!(
            Figi::parse("BBG00ASD4L34"),
            Err(Error::Character {
                position: 5,
                found: 'A'
            })
        );
        assert_eq!(Figi::parse("BSG001SD4L34"), Err(Error::Prefix));
    }

    #[test]
    fn cfi_category_letters_round_trip() {
        for c in CfiCategory::ALL {
            assert_eq!(CfiCategory::from_letter(c.letter()), Some(c));
        }
        assert_eq!(CfiCategory::from_letter('Z'), None);
    }

    #[test]
    fn mic_format() {
        assert_eq!(Mic::parse("XPAR").unwrap().as_str(), "XPAR");
        assert!(Mic::parse("xpar").is_err());
        assert!(Mic::parse("XPARI").is_err());
    }

    #[test]
    fn dates() {
        assert_eq!(Date::new(1970, 1, 1).unwrap().to_days(), 0);
        assert_eq!(Date::new(1970, 1, 1).unwrap().weekday(), Weekday::Thursday);
        assert!(Date::new(2024, 2, 29).is_ok());
        assert_eq!(Date::new(2023, 2, 29), Err(Error::InvalidDate));
        let thu = Date::parse_iso("2024-03-21").unwrap();
        let fri = Date::parse_iso("2024-03-22").unwrap();
        assert_eq!(thu.weekday(), Weekday::Thursday);
        assert_eq!(thu.days_until(fri), 1);
        assert!(thu < fri);
        assert_eq!(
            Date::parse_compact("20261121").unwrap().to_string(),
            "2026-11-21"
        );
        assert_eq!(Date::parse_iso("2026-13-01"), Err(Error::InvalidDate));
        assert_eq!(Date::new(2026, 11, 21).unwrap().to_compact(), "20261121");
        assert_eq!(Date::new(7, 1, 2).unwrap().to_compact(), "00070102");
        assert!(Date::new(0, 3, 1).unwrap().to_days() < 0);
        assert_eq!(Date::new(-1, 3, 1), Err(Error::InvalidDate));
        assert_eq!(Date::new(10_000, 1, 1), Err(Error::InvalidDate));
        for (y, m, dd) in [(0, 1, 1), (9999, 12, 31), (2024, 2, 29)] {
            let date = Date::new(y, m, dd).unwrap();
            assert_eq!(Date::parse_iso(&date.to_string()), Ok(date));
        }
    }
}

/// Compiles the code examples of the README as tests.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
