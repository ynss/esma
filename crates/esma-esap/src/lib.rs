//! Unofficial helpers for ESAP, the European Single Access Point. Not affiliated with ESMA.
//!
//! Version 0.0.1 lists four kinds of information that are useful to follow listed issuers,
//! with their legal basis, and the key dates of ESAP, checked in November 2026 against the
//! ESAP Regulation (EU) 2023/2859 and ESMA's announcements.

use esma_core::Date;

/// A kind of information useful to follow listed issuers through ESAP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Category {
    /// Inside information disclosed by issuers.
    InsideInformation,
    /// Transactions by persons discharging managerial responsibilities (insider dealings).
    ManagersTransactions,
    /// Notifications of major holdings (crossing of voting-rights thresholds).
    MajorHoldings,
    /// Public disclosure of significant net short positions in shares.
    NetShortPositions,
}

impl Category {
    /// The four categories.
    pub const ALL: [Category; 4] = [
        Category::InsideInformation,
        Category::ManagersTransactions,
        Category::MajorHoldings,
        Category::NetShortPositions,
    ];

    /// The EU legal text that requires this information.
    pub fn legal_basis(self) -> &'static str {
        match self {
            Category::InsideInformation => "MAR, Article 17(1)",
            Category::ManagersTransactions => "MAR, Article 19",
            Category::MajorHoldings => "Transparency Directive, Article 12",
            Category::NetShortPositions => "Short Selling Regulation, Article 6",
        }
    }
}

/// Start of the first phase of collection by ESAP: 10 July 2026. This first phase covers the
/// Transparency Directive, the Prospectus Regulation and the Short Selling Regulation; other
/// texts, such as MAR, come in later phases.
pub fn collection_start() -> Date {
    Date::new(2026, 7, 10).expect("valid date")
}

/// Date by which the ESAP Regulation requires ESAP to be open to the public: 10 July 2027.
pub fn public_access_start() -> Date {
    Date::new(2027, 7, 10).expect("valid date")
}

/// `true` from 10 July 2027, the date by which ESAP must be open to the public.
pub fn is_publicly_accessible(on: Date) -> bool {
    on >= public_access_start()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_categories() {
        assert!(collection_start() < public_access_start());
        assert!(!is_publicly_accessible(Date::new(2027, 7, 9).unwrap()));
        assert!(is_publicly_accessible(Date::new(2027, 7, 10).unwrap()));
        assert_eq!(Category::ALL.len(), 4);
        assert_eq!(
            Category::ManagersTransactions.legal_basis(),
            "MAR, Article 19"
        );
    }
}

/// Compiles the code examples of the README as tests.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
