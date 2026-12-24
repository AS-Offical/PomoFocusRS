//! Month arithmetic for the due date picker. Dates are written `YYYY-MM-DD`.

pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Column headings. Weeks start on Monday.
pub const WEEKDAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    pub year: u32,
    pub month: u32,
    pub day: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Month {
    pub year: u32,
    pub month: u32,
}

impl Date {
    /// `None` unless `text` is a real date written as `YYYY-MM-DD`.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('-');
        let (y, m, d) = (parts.next()?, parts.next()?, parts.next()?);
        let digits = |s: &str, n| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
        if parts.next().is_some() || !digits(y, 4) || !digits(m, 2) || !digits(d, 2) {
            return None;
        }
        let month = Month {
            year: y.parse().ok()?,
            month: m.parse().ok()?,
        };
        let day = d.parse().ok()?;
        (1..=month.days()).contains(&day).then_some(Self {
            year: month.year,
            month: month.month,
            day,
        })
    }

    pub fn month(self) -> Month {
        Month {
            year: self.year,
            month: self.month,
        }
    }

    pub fn short(self) -> String {
        const NAMES: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let index = (self.month.clamp(1, 12) - 1) as usize;
        format!("{} {}", NAMES[index], self.day)
    }

    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl Month {
    /// Number of days, or 0 if the month number is out of range.
    pub fn days(self) -> u32 {
        let y = self.year;
        match self.month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400)) => 29,
            2 => 28,
            _ => 0,
        }
    }

    /// Empty cells before the 1st in a week that starts on Monday.
    pub fn lead(self) -> u32 {
        const OFFSET: [u32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let y = if self.month < 3 {
            self.year.saturating_sub(1)
        } else {
            self.year
        };
        let index = (self.month.clamp(1, 12) - 1) as usize;
        // Sakamoto's method counts from Sunday.
        let sunday_based = (y + y / 4 - y / 100 + y / 400 + OFFSET[index] + 1) % 7;
        (sunday_based + 6) % 7
    }

    pub fn previous(self) -> Self {
        match self.month {
            1 => Self {
                year: self.year.saturating_sub(1),
                month: 12,
            },
            m => Self {
                month: m - 1,
                ..self
            },
        }
    }

    pub fn next(self) -> Self {
        match self.month {
            12 => Self {
                year: (self.year + 1).min(9999),
                month: 1,
            },
            m => Self {
                month: m + 1,
                ..self
            },
        }
    }

    pub fn title(self) -> String {
        let name = MONTHS.get(self.month.saturating_sub(1) as usize);
        format!("{} {}", name.copied().unwrap_or_default(), self.year)
    }

    pub fn date(self, day: u32) -> Date {
        Date {
            year: self.year,
            month: self.month,
            day,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekdays_of_known_months() {
        // 1 December 2026 is a Tuesday, 1 February 2026 a Sunday, 1 January 2024 a Monday.
        for (year, month, lead) in [(2026, 12, 1), (2026, 2, 6), (2024, 1, 0), (2000, 3, 2)] {
            assert_eq!(Month { year, month }.lead(), lead, "{year}-{month}");
        }
    }

    #[test]
    fn months_wrap_around_the_year() {
        let january = Month {
            year: 2027,
            month: 1,
        };
        assert_eq!(january.previous().title(), "December 2026");
        assert_eq!(january.previous().next(), january);
    }

    #[test]
    fn dates_parse_and_print() {
        let date = Date::parse("2028-02-29");
        assert_eq!(date.map(Date::iso).as_deref(), Some("2028-02-29"));
        assert_eq!(Date::parse("2027-02-29"), None);
        assert_eq!(Date::parse("+027-02-01"), None);
        assert_eq!(Date::parse("2027-2-01"), None);
    }

    #[test]
    fn short_date() {
        let date = Date::parse("2026-12-04").map(Date::short);
        assert_eq!(date.as_deref(), Some("Dec 4"));
    }
}
