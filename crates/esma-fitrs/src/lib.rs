//! Unofficial reader for FITRS, the Financial Instruments Transparency System of ESMA.
//! Not affiliated with ESMA.
//!
//! Version 0.0.1 parses FITRS file names, as listed in the ESMA register:
//! - `FULECR_<YYYYMMDD>_<category>_<N>of<N>.zip` and `FULNCR_…`: full results by CFI category;
//! - `FULNCR_<YYYYMMDD>_<group>_<sub-class>_<N>of<N>.zip`: full non-equity results by sub-class;
//! - `DLTECR_<YYYYMMDD>_<N>of<N>.zip` and `DLTNCR_…`: daily changes.

pub use esma_core::CfiCategory;
use esma_core::Date;
use std::fmt;

/// Equity (`ECR` in file names) or non-equity (`NCR`) instruments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Instruments {
    /// `ECR`: equity and equity-like instruments.
    Equity,
    /// `NCR`: non-equity instruments.
    NonEquity,
}

/// What part of the full results a file covers.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Scope {
    /// One CFI category, for example options (`O`).
    Category(CfiCategory),
    /// One sub-class within a group, as written in the name (for example group `NYAR`,
    /// sub-class `BOND`). The meaning of the group codes is not documented here.
    SubClass {
        /// Group code, for example `NYAR` or `SISC`.
        group: String,
        /// Sub-class code, for example `BOND`, `CFD` or `IRD`.
        code: String,
    },
}

/// What a FITRS file contains.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FileKind {
    /// `FULECR` or `FULNCR`: full results.
    Full(Instruments, Scope),
    /// `DLTECR` or `DLTNCR`: daily changes.
    Delta(Instruments),
}

/// A parsed FITRS file name, for example `FULNCR_20261121_O_1of13.zip`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct FileName {
    /// Content of the file.
    pub kind: FileKind,
    /// Date written in the name.
    pub date: Date,
    /// Number of this file in its set, from 1.
    pub part: u16,
    /// Number of files in the set.
    pub parts: u16,
}

/// Why a FITRS file name could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    /// The name does not follow the FITRS pattern.
    Format,
    /// The category letter is not one used by FITRS.
    Category(char),
    /// The date in the name is invalid.
    Date,
    /// The `NofN` part is invalid.
    Part,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Format => write!(f, "not a FITRS file name"),
            ParseError::Category(c) => write!(f, "unknown category {c:?}"),
            ParseError::Date => write!(f, "invalid date"),
            ParseError::Part => write!(f, "invalid part number"),
        }
    }
}

impl std::error::Error for ParseError {}

fn code(s: &str) -> Result<String, ParseError> {
    if !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
    {
        Ok(s.to_owned())
    } else {
        Err(ParseError::Format)
    }
}

/// Reads a number written with digits only and no leading zero, as in FITRS file names
/// (`1`, `13`…).
fn number(s: &str) -> Result<u16, ParseError> {
    if s.is_empty() || s.starts_with('0') || !s.bytes().all(|c| c.is_ascii_digit()) {
        return Err(ParseError::Part);
    }
    s.parse().map_err(|_| ParseError::Part)
}

impl FileName {
    /// Parses a FITRS file name.
    pub fn parse(name: &str) -> Result<Self, ParseError> {
        let stem = name.strip_suffix(".zip").ok_or(ParseError::Format)?;
        let fields: Vec<&str> = stem.split('_').collect();
        let (prefix, date, middle, part) = match fields.as_slice() {
            [prefix, date, middle @ .., part] => (*prefix, *date, middle, *part),
            _ => return Err(ParseError::Format),
        };
        let (full, instruments) = match prefix {
            "FULECR" => (true, Instruments::Equity),
            "FULNCR" => (true, Instruments::NonEquity),
            "DLTECR" => (false, Instruments::Equity),
            "DLTNCR" => (false, Instruments::NonEquity),
            _ => return Err(ParseError::Format),
        };
        let kind = match (full, middle) {
            (false, []) => FileKind::Delta(instruments),
            (true, [cat]) => {
                let mut letters = cat.chars();
                match (letters.next(), letters.next()) {
                    (Some(c), None) => {
                        let category =
                            CfiCategory::from_letter(c).ok_or(ParseError::Category(c))?;
                        FileKind::Full(instruments, Scope::Category(category))
                    }
                    _ => return Err(ParseError::Format),
                }
            }
            (true, [group, sub]) => FileKind::Full(
                instruments,
                Scope::SubClass {
                    group: code(group)?,
                    code: code(sub)?,
                },
            ),
            _ => return Err(ParseError::Format),
        };
        let date = Date::parse_compact(date).map_err(|_| ParseError::Date)?;
        let (part, parts) = part.split_once("of").ok_or(ParseError::Part)?;
        let part = number(part)?;
        let parts = number(parts)?;
        if part == 0 || part > parts {
            return Err(ParseError::Part);
        }
        Ok(FileName {
            kind,
            date,
            part,
            parts,
        })
    }
}

impl fmt::Display for FileName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let suffix = |i: Instruments| match i {
            Instruments::Equity => "ECR",
            Instruments::NonEquity => "NCR",
        };
        let date = self.date.to_compact();
        match &self.kind {
            FileKind::Delta(i) => write!(f, "DLT{}_{date}_", suffix(*i))?,
            FileKind::Full(i, Scope::Category(c)) => {
                write!(f, "FUL{}_{date}_{}_", suffix(*i), c.letter())?
            }
            FileKind::Full(i, Scope::SubClass { group, code }) => {
                write!(f, "FUL{}_{date}_{group}_{code}_", suffix(*i))?
            }
        }
        write!(f, "{}of{}.zip", self.part, self.parts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_file_names_parse_and_round_trip() {
        let names = include_str!("../tests/data/file_names.txt");
        let (mut by_category, mut by_subclass, mut deltas) = (0, 0, 0);
        for name in names.lines() {
            let parsed = FileName::parse(name).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(parsed.to_string(), name);
            match parsed.kind {
                FileKind::Full(_, Scope::Category(_)) => by_category += 1,
                FileKind::Full(_, Scope::SubClass { .. }) => by_subclass += 1,
                FileKind::Delta(_) => deltas += 1,
            }
        }
        assert_eq!((by_category, by_subclass, deltas), (50, 50, 25));
    }

    #[test]
    fn examples() {
        let f = FileName::parse("FULNCR_20230429_NYAR_BOND_1of8.zip").unwrap();
        assert_eq!(
            f.kind,
            FileKind::Full(
                Instruments::NonEquity,
                Scope::SubClass {
                    group: "NYAR".into(),
                    code: "BOND".into()
                }
            )
        );
        assert_eq!(
            FileName::parse("DLTNCR_20261125_1of4.zip").unwrap().kind,
            FileKind::Delta(Instruments::NonEquity)
        );
        assert_eq!(
            FileName::parse("FULINS_E_20261121_01of02.zip"),
            Err(ParseError::Format)
        );
        assert_eq!(
            FileName::parse("DLTECR_20261126_2of1.zip"),
            Err(ParseError::Part)
        );
        for bad in ["+1of4", "01of4", "1of04", "1of", "of4"] {
            let name = format!("DLTECR_20261126_{bad}.zip");
            assert_eq!(FileName::parse(&name), Err(ParseError::Part), "{name}");
        }
    }
}

/// Compiles the code examples of the README as tests.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
