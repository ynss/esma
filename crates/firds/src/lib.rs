//! Unofficial reader for FIRDS, the Financial Instruments Reference Data System, run by ESMA
//! for the EU and, since Brexit, by the FCA for the UK with the same file naming.
//! Not affiliated with ESMA or the FCA.
//!
//! Version 0.0.1 parses FIRDS file names, as listed in the ESMA register:
//! - `FULINS_<category>_<YYYYMMDD>_<NN>of<NN>.zip`: weekly full file for one CFI category;
//! - `DLTINS_<YYYYMMDD>_<NN>of<NN>.zip`: daily changes (deltas);
//! - `FULCAN_<YYYYMMDD>_<NN>of<NN>.zip`: cancellations (ESMA).

use esma_core::Date;
use std::fmt;

pub use esma_core::CfiCategory;

/// What a FIRDS file contains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FileKind {
    /// `FULINS`: full weekly file for one category.
    Full(CfiCategory),
    /// `DLTINS`: daily changes.
    Delta,
    /// `FULCAN`: cancellations.
    Cancellations,
}

/// A parsed FIRDS file name, for example `FULINS_E_20261121_01of02.zip`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct FileName {
    /// Content of the file.
    pub kind: FileKind,
    /// Publication date written in the name.
    pub date: Date,
    /// Number of this file in its set, from 1.
    pub part: u16,
    /// Number of files in the set.
    pub parts: u16,
}

/// Why a FIRDS file name could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    /// The name does not follow the FIRDS pattern.
    Format,
    /// The category letter is not one used by FIRDS.
    Category(char),
    /// The date in the name is invalid.
    Date,
    /// The `NNofNN` part is invalid.
    Part,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Format => write!(f, "not a FIRDS file name"),
            ParseError::Category(c) => write!(f, "unknown category {c:?}"),
            ParseError::Date => write!(f, "invalid date"),
            ParseError::Part => write!(f, "invalid part number"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Reads a two-digit number, as written in FIRDS file names (`01`, `28`…).
fn two_digits(s: &str) -> Result<u16, ParseError> {
    match s.as_bytes() {
        [a @ b'0'..=b'9', b @ b'0'..=b'9'] => Ok(u16::from(a - b'0') * 10 + u16::from(b - b'0')),
        _ => Err(ParseError::Part),
    }
}

fn parse_part(s: &str) -> Result<(u16, u16), ParseError> {
    let (part, parts) = s.split_once("of").ok_or(ParseError::Part)?;
    let part = two_digits(part)?;
    let parts = two_digits(parts)?;
    if part == 0 || part > parts {
        return Err(ParseError::Part);
    }
    Ok((part, parts))
}

impl FileName {
    /// Parses a FIRDS file name.
    pub fn parse(name: &str) -> Result<Self, ParseError> {
        let stem = name.strip_suffix(".zip").ok_or(ParseError::Format)?;
        let fields: Vec<&str> = stem.split('_').collect();
        let (kind, date, part) = match fields.as_slice() {
            ["FULINS", cat, date, part] => {
                let mut letters = cat.chars();
                let (Some(c), None) = (letters.next(), letters.next()) else {
                    return Err(ParseError::Format);
                };
                let category = CfiCategory::from_letter(c).ok_or(ParseError::Category(c))?;
                (FileKind::Full(category), *date, *part)
            }
            ["DLTINS", date, part] => (FileKind::Delta, *date, *part),
            ["FULCAN", date, part] => (FileKind::Cancellations, *date, *part),
            _ => return Err(ParseError::Format),
        };
        let date = Date::parse_compact(date).map_err(|_| ParseError::Date)?;
        let (part, parts) = parse_part(part)?;
        Ok(FileName {
            kind,
            date,
            part,
            parts,
        })
    }
}

impl fmt::Display for FileName {
    /// Writes the name back in the FIRDS form, for example `DLTINS_20261126_01of04.zip`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let date = self.date.to_compact();
        match self.kind {
            FileKind::Full(c) => write!(f, "FULINS_{}_", c.letter())?,
            FileKind::Delta => write!(f, "DLTINS_")?,
            FileKind::Cancellations => write!(f, "FULCAN_")?,
        }
        write!(f, "{date}_{:02}of{:02}.zip", self.part, self.parts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_file_names_parse_and_round_trip() {
        let names = include_str!("../tests/data/file_names.txt");
        let (mut full, mut delta, mut cancellations) = (0, 0, 0);
        for name in names.lines() {
            let parsed = FileName::parse(name).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(parsed.to_string(), name);
            match parsed.kind {
                FileKind::Full(_) => full += 1,
                FileKind::Delta => delta += 1,
                FileKind::Cancellations => cancellations += 1,
            }
        }
        assert_eq!(full + delta + cancellations, 187);
        assert!(full > 0 && delta > 0 && cancellations > 0);
    }

    #[test]
    fn examples() {
        let f = FileName::parse("FULINS_E_20261121_01of02.zip").unwrap();
        assert_eq!(f.kind, FileKind::Full(CfiCategory::Equity));
        assert_eq!(f.date, Date::new(2026, 11, 21).unwrap());
        assert_eq!((f.part, f.parts), (1, 2));
        assert_eq!(
            FileName::parse("FULINS_Z_20261121_01of02.zip"),
            Err(ParseError::Category('Z'))
        );
        assert_eq!(
            FileName::parse("DLTINS_20261126_05of04.zip"),
            Err(ParseError::Part)
        );
        assert_eq!(
            FileName::parse("DLTINS_20261326_01of04.zip"),
            Err(ParseError::Date)
        );
        assert_eq!(FileName::parse("README.md"), Err(ParseError::Format));
        for bad in ["+1of04", "1of04", "01of4", "001of04", " 1of04"] {
            let name = format!("DLTINS_20261126_{bad}.zip");
            assert_eq!(FileName::parse(&name), Err(ParseError::Part), "{name}");
        }
    }

    #[test]
    fn fca_file_names_follow_the_same_convention() {
        // Examples from the FCA FIRDS technical specification (full and delta files).
        for name in [
            "FULINS_C_20170625_01of01.zip",
            "FULINS_D_20181229_02of04.zip",
            "FULINS_R_20171118_07of07.zip",
            "DLTINS_20170624_01of01.zip",
            "DLTINS_20190216_01of28.zip",
        ] {
            let parsed = FileName::parse(name).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(parsed.to_string(), name);
        }
    }
}

/// Compiles the code examples of the README as tests.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
