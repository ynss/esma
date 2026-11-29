//! Unofficial ISIN lineage built from ESMA FIRDS data. Not affiliated with ESMA.
//!
//! Version 0.0.1 contains the date rule at the core of succession detection: how the
//! last trading day of an old ISIN relates to the first trading day of the new one.

use esma_core::{Date, Weekday};

/// How the start of a new ISIN relates to the end of the old one.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gap {
    /// The new ISIN starts on the next business day (weekends skipped).
    /// This is the usual pattern of a reverse split or a split.
    NextBusinessDay,
    /// The new ISIN starts on the same day the old one ends.
    SameDay,
    /// The new ISIN starts this many business days after the old one ends (2 or more).
    LaterBusinessDays(u32),
    /// The new ISIN started this many calendar days before the old one ended.
    Overlap(u32),
}

impl Gap {
    /// `true` for the two patterns typical of a succession: same day or next business day.
    pub fn is_typical_succession(self) -> bool {
        matches!(self, Gap::NextBusinessDay | Gap::SameDay)
    }
}

/// Classifies the gap between the last trading day of an old ISIN and the first trading
/// day of a new one.
///
/// Only weekends are skipped: public holidays are not taken into account yet.
///
/// A new ISIN dated on a weekend counts as `NextBusinessDay` when no business day lies
/// between the two dates (Friday to Saturday, Friday to Sunday): FIRDS dates can fall on
/// a weekend, and this is the same pattern as Friday to Monday.
pub fn classify_gap(old_end: Date, new_start: Date) -> Gap {
    let days = old_end.days_until(new_start);
    if days < 0 {
        return Gap::Overlap(u32::try_from(-days).unwrap_or(u32::MAX));
    }
    if days == 0 {
        return Gap::SameDay;
    }
    let business_days = business_days_after(old_end.to_days(), days);
    match business_days {
        0 | 1 => Gap::NextBusinessDay,
        n => Gap::LaterBusinessDays(u32::try_from(n).unwrap_or(u32::MAX)),
    }
}

/// Number of weekdays among the `days` days that follow day number `start`.
/// Full weeks hold 5 each; only the remaining days (at most 6) are checked one by one.
fn business_days_after(start: i64, days: i64) -> i64 {
    let weeks = days / 7;
    let rest_start = start + weeks * 7;
    let rest = (1..=days % 7)
        .filter(|k| !Weekday::from_days(rest_start + k).is_weekend())
        .count();
    weeks * 5 + i64::try_from(rest).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Date {
        Date::parse_iso(s).unwrap()
    }

    #[test]
    fn named_cases() {
        // Orpea -> Emeis, Thursday to Friday.
        assert_eq!(
            classify_gap(d("2024-03-21"), d("2024-03-22")),
            Gap::NextBusinessDay
        );
        // PSA -> Stellantis, Friday to Monday.
        assert_eq!(
            classify_gap(d("2021-01-15"), d("2021-01-18")),
            Gap::NextBusinessDay
        );
        // Umanis, 2017: both dates on the same day.
        assert_eq!(classify_gap(d("2017-07-13"), d("2017-07-13")), Gap::SameDay);
        // A new line reported six days before the old one ended.
        assert_eq!(
            classify_gap(d("2018-06-11"), d("2018-06-05")),
            Gap::Overlap(6)
        );
        assert_eq!(
            classify_gap(d("2024-03-21"), d("2024-03-26")),
            Gap::LaterBusinessDays(3)
        );
        assert!(!Gap::Overlap(1).is_typical_succession());
    }

    #[test]
    fn weekend_start_is_next_business_day() {
        // Friday to Saturday and Friday to Sunday: no business day in between.
        assert_eq!(
            classify_gap(d("2021-01-15"), d("2021-01-16")),
            Gap::NextBusinessDay
        );
        assert_eq!(
            classify_gap(d("2021-01-15"), d("2021-01-17")),
            Gap::NextBusinessDay
        );
        // Saturday to Monday: one business day.
        assert_eq!(
            classify_gap(d("2021-01-16"), d("2021-01-18")),
            Gap::NextBusinessDay
        );
        // Saturday to Tuesday: two business days.
        assert_eq!(
            classify_gap(d("2021-01-16"), d("2021-01-19")),
            Gap::LaterBusinessDays(2)
        );
    }

    #[test]
    fn business_day_count_matches_day_by_day_count() {
        let start = d("2020-01-01").to_days();
        for offset in 0..30 {
            for days in 0..400 {
                let slow = (1..=days)
                    .filter(|k| !Weekday::from_days(start + offset + k).is_weekend())
                    .count() as i64;
                assert_eq!(business_days_after(start + offset, days), slow);
            }
        }
    }

    #[test]
    fn far_dates_are_fast() {
        assert_eq!(
            classify_gap(d("0001-01-01"), d("9999-12-31")),
            Gap::LaterBusinessDays(2_608_614)
        );
    }

    #[test]
    fn all_detected_french_successions() {
        let csv = include_str!("../tests/data/successions_fr.csv");
        let (mut next, mut same, mut later, mut overlap) = (0, 0, 0, 0);
        for line in csv.lines().skip(1) {
            let (old_end, new_start) = line.split_once(',').expect("two columns");
            match classify_gap(d(old_end), d(new_start)) {
                Gap::NextBusinessDay => next += 1,
                Gap::SameDay => same += 1,
                Gap::LaterBusinessDays(_) => later += 1,
                Gap::Overlap(_) => overlap += 1,
            }
        }
        assert_eq!((next, same, later, overlap), (117, 2, 1, 5));
    }
}

/// Compiles the code examples of the README as tests.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
