use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;

/// Short month names as written in Peru: September is "Set".
const MONTHS: [&str; 12] = [
    "Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul", "Ago", "Set", "Oct", "Nov", "Dic",
];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DateError {
    #[error("`{0}` is not a DD-MM-YYYY date")]
    NotDmy(String),
    #[error("`{0}` is not a YYYY-MM-DD date")]
    NotIso(String),
    #[error("`{0}` is not a day of the calendar")]
    NoSuchDay(String),
}

/// A calendar day, with no time zone. Displays as ISO 8601 (`2013-01-31`).
// Field order gives the derived ordering its meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

impl Date {
    /// Parses `DD-MM-YYYY`, the format of `data/experience.json`.
    pub fn from_dmy(text: &str) -> Result<Self, DateError> {
        let [day, month, year] = fields(text, [2, 2, 4]).ok_or(DateError::NotDmy(text.into()))?;
        Self::new(text, year, month, day)
    }

    /// Parses `YYYY-MM-DD`.
    pub fn from_iso(text: &str) -> Result<Self, DateError> {
        let [year, month, day] = fields(text, [4, 2, 2]).ok_or(DateError::NotIso(text.into()))?;
        Self::new(text, year, month, day)
    }

    /// Today in UTC.
    pub fn today() -> Self {
        let since_epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        Self::from_unix_days(since_epoch.as_secs() / 86_400)
    }

    pub fn year(self) -> u16 {
        self.year
    }

    fn new(text: &str, year: u16, month: u16, day: u16) -> Result<Self, DateError> {
        let (month, day) = (month as u8, day as u8); // At most two digits each.
        if (1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day) {
            Ok(Self { year, month, day })
        } else {
            Err(DateError::NoSuchDay(text.into()))
        }
    }

    fn from_unix_days(mut days: u64) -> Self {
        let (mut year, mut month) = (1970, 1);
        loop {
            let in_month = u64::from(days_in_month(year, month));
            if days < in_month {
                let day = days as u8 + 1; // Below 31.
                return Self { year, month, day };
            }
            days -= in_month;
            (year, month) = if month == 12 {
                (year + 1, 1)
            } else {
                (year, month + 1)
            };
        }
    }

    fn month_name(self) -> &'static str {
        MONTHS[usize::from(self.month) - 1]
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl TryFrom<String> for Date {
    type Error = DateError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::from_dmy(&text)
    }
}

/// The months a job lasted: "Set 2017", "Ago - Set 2023" or
/// "Nov 2022 - Ene 2023".
pub fn period(start: Date, end: Date) -> String {
    let (from, to) = (start.month_name(), end.month_name());
    if (start.year, start.month) == (end.year, end.month) {
        format!("{to} {}", end.year)
    } else if start.year == end.year {
        format!("{from} - {to} {}", end.year)
    } else {
        format!("{from} {} - {to} {}", start.year, end.year)
    }
}

/// Splits `text` on `-` into numbers of exactly these many digits.
fn fields(text: &str, widths: [usize; 3]) -> Option<[u16; 3]> {
    let mut parts = text.split('-');
    let mut numbers = [0; 3];
    for (number, width) in numbers.iter_mut().zip(widths) {
        let part = parts.next()?;
        if part.len() != width || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *number = part.parse().ok()?;
    }
    parts.next().is_none().then_some(numbers)
}

fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dmy(text: &str) -> Date {
        Date::from_dmy(text).unwrap()
    }

    #[test]
    fn dates_are_written_as_iso() {
        assert_eq!(dmy("01-01-2013").to_string(), "2013-01-01");
        assert_eq!(
            Date::from_iso("2026-11-17").unwrap().to_string(),
            "2026-11-17"
        );
    }

    #[test]
    fn periods_name_each_month_and_year_once() {
        let label = |start, end| period(dmy(start), dmy(end));
        assert_eq!(label("24-09-2017", "24-09-2017"), "Set 2017");
        assert_eq!(label("01-01-2013", "31-03-2013"), "Ene - Mar 2013");
        assert_eq!(label("01-08-2023", "30-09-2023"), "Ago - Set 2023");
        assert_eq!(label("01-11-2022", "31-01-2023"), "Nov 2022 - Ene 2023");
        assert_eq!(label("01-03-2022", "31-03-2023"), "Mar 2022 - Mar 2023");
    }

    #[test]
    fn malformed_dates_and_impossible_days_are_rejected() {
        for text in ["2023-01-01", "1-1-2023", "01-01-2023-", "+1-01-2023", ""] {
            assert_eq!(Date::from_dmy(text), Err(DateError::NotDmy(text.into())));
        }
        for text in [
            "31-02-2023",
            "29-02-2023",
            "29-02-1900",
            "00-01-2023",
            "01-13-2023",
        ] {
            assert_eq!(Date::from_dmy(text), Err(DateError::NoSuchDay(text.into())));
        }
        assert!(Date::from_dmy("29-02-2024").is_ok());
        assert!(Date::from_dmy("29-02-2000").is_ok());
    }

    #[test]
    fn unix_days_become_calendar_days() {
        let iso = |days| Date::from_unix_days(days).to_string();
        assert_eq!(iso(0), "1970-01-01");
        assert_eq!(iso(364), "1970-12-31");
        assert_eq!(iso(365), "1971-01-01");
        assert_eq!(iso(11_016), "2000-02-29");
        assert_eq!(iso(20_809), "2026-12-22");
    }
}
