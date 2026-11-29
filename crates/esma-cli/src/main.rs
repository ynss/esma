//! `esma`: unofficial command-line tool for ESMA data. Not affiliated with ESMA.

use esma_core::{Date, Isin, Lei};
use esma_lineage::{Gap, classify_gap};
use firds::{FileKind, FileName};
use std::process::ExitCode;

const USAGE: &str = "esma: unofficial tool for ESMA data (not affiliated with ESMA)

Usage:
  esma isin <ISIN>                     check an ISIN (check digit included)
  esma lei <LEI>                       check a LEI (check digits included)
  esma file <FIRDS file name>          read a FIRDS file name
  esma gap <old end> <new start>       classify the gap between two ISINs (dates YYYY-MM-DD)
  esma --version
  esma --help";

fn date(s: &str) -> Result<Date, String> {
    Date::parse_iso(s).map_err(|e| format!("{s}: {e}"))
}

/// Runs one command and returns the text to print, or an error message.
fn run(args: &[&str]) -> Result<String, String> {
    match args {
        ["isin", code] => {
            let isin = Isin::parse(code).map_err(|e| format!("{code}: invalid ISIN ({e})"))?;
            Ok(format!("{isin}: valid ISIN, country {}", isin.country()))
        }
        ["lei", code] => {
            let lei = Lei::parse(code).map_err(|e| format!("{code}: invalid LEI ({e})"))?;
            Ok(format!("{lei}: valid LEI"))
        }
        ["file", name] => {
            let f = FileName::parse(name).map_err(|e| format!("{name}: {e}"))?;
            let kind = match f.kind {
                FileKind::Full(c) => format!("full weekly file, category {}", c.letter()),
                FileKind::Delta => "daily changes".to_owned(),
                FileKind::Cancellations => "cancellations".to_owned(),
                _ => "FIRDS file of a kind this version does not describe".to_owned(),
            };
            Ok(format!(
                "{name}: {kind}, published {}, part {} of {}",
                f.date, f.part, f.parts
            ))
        }
        ["gap", old_end, new_start] => {
            let text = match classify_gap(date(old_end)?, date(new_start)?) {
                Gap::NextBusinessDay => {
                    "next business day (usual pattern of a succession)".to_owned()
                }
                Gap::SameDay => "same day".to_owned(),
                Gap::LaterBusinessDays(n) => format!("{n} business days later"),
                Gap::Overlap(n) => format!("new ISIN started {n} days before the old one ended"),
                _ => "gap of a kind this version does not describe".to_owned(),
            };
            Ok(text)
        }
        ["--version" | "-V"] => Ok(format!("esma {}", env!("CARGO_PKG_VERSION"))),
        ["--help" | "-h"] => Ok(USAGE.to_owned()),
        _ => Err(USAGE.to_owned()),
    }
}

fn main() -> ExitCode {
    let args: Result<Vec<String>, _> = std::env::args_os()
        .skip(1)
        .map(|a| a.into_string())
        .collect();
    let Ok(args) = args else {
        eprintln!("esma: arguments must be valid UTF-8");
        return ExitCode::FAILURE;
    };
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(text) => {
            eprintln!("{text}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::run;

    #[test]
    fn commands() {
        assert_eq!(
            run(&["isin", "FR001400NLM4"]).unwrap(),
            "FR001400NLM4: valid ISIN, country FR"
        );
        assert!(run(&["isin", "FR001400NLM5"]).is_err());
        assert!(run(&["lei", "969500LHIH3NT7PK1V89"]).is_ok());
        assert_eq!(
            run(&["file", "DLTINS_20261126_01of04.zip"]).unwrap(),
            "DLTINS_20261126_01of04.zip: daily changes, published 2026-11-26, part 1 of 4"
        );
        assert!(
            run(&["gap", "2021-01-15", "2021-01-18"])
                .unwrap()
                .starts_with("next business day")
        );
        assert!(run(&[]).is_err());
        assert!(
            run(&["--help"])
                .unwrap()
                .starts_with("esma: unofficial tool")
        );
        assert_eq!(run(&["-h"]), run(&["--help"]));
    }
}
