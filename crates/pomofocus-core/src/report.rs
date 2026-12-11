//! Last-seven-days report and CSV export.

use crate::timer::{Mode, Record};

/// Days since 1970-01-01 for a `YYYY-MM-DD` string.
fn parse_day(date: &str) -> Option<i64> {
    let mut it = date.split('-');
    let y: i64 = it.next()?.parse().ok()?;
    let m: i64 = it.next()?.parse().ok()?;
    let d: i64 = it.next()?.parse().ok()?;
    if it.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

fn format_day(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

fn weekday_initials(days: i64) -> &'static str {
    // 1970-01-01 was a Thursday.
    ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"][(days + 3).rem_euclid(7) as usize]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayBar {
    pub date: String,
    /// First two letters of the weekday.
    pub label: &'static str,
    pub minutes: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    /// Oldest day first, today last.
    pub days: Vec<DayBar>,
    /// Focus time over the seven days, for example `1.5h`.
    pub focus_hours: String,
    /// Number of focus records in the range.
    pub pomodoros: u32,
}

impl Report {
    /// `today` is the local calendar day as `YYYY-MM-DD`. Returns `None` if it is not a valid date.
    pub fn build(records: &[Record], today: &str) -> Option<Self> {
        let end = parse_day(today)?;
        let mut days: Vec<DayBar> = (end - 6..=end)
            .map(|d| DayBar {
                date: format_day(d),
                label: weekday_initials(d),
                minutes: 0,
            })
            .collect();
        let mut pomodoros = 0;
        for r in records.iter().filter(|r| r.mode == Mode::Focus) {
            if let Some(bar) = days.iter_mut().find(|b| b.date == r.date) {
                bar.minutes += r.mins;
                pomodoros += 1;
            }
        }
        let total: u32 = days.iter().map(|b| b.minutes).sum();
        let tenths = (f64::from(total) / 60.0 * 10.0).round() as u32;
        Some(Self {
            days,
            focus_hours: format!("{}.{}h", tenths / 10, tenths % 10),
            pomodoros,
        })
    }

    /// Bar height as a percentage of the chart, at least 2.
    pub fn bar_percent(&self, minutes: u32) -> f32 {
        let max = self
            .days
            .iter()
            .map(|b| b.minutes)
            .max()
            .unwrap_or(0)
            .max(1);
        (minutes as f32 / max as f32 * 78.0).max(2.0)
    }
}

/// Label above a bar, for example `0.5h`. Empty when there is no time.
pub fn bar_label(minutes: u32) -> String {
    if minutes == 0 {
        return String::new();
    }
    let tenths = (f64::from(minutes) / 60.0 * 10.0).round() as u32;
    format!("{}.{}h", tenths / 10, tenths % 10)
}

/// Q8: a cell that starts with `=`, `+`, `-`, `@`, tab or carriage return could run as a formula in a
/// spreadsheet, so it gets a leading `'`.
fn csv_cell(value: &str) -> String {
    let risky = value.starts_with(['=', '+', '-', '@', '\t', '\r']);
    let value = if risky {
        format!("'{value}")
    } else {
        value.to_string()
    };
    format!("\"{}\"", value.replace('"', "\"\""))
}

pub fn to_csv(records: &[Record]) -> String {
    let mut out = String::from("date,type,minutes,task\n");
    for r in records {
        let mins = r.mins.to_string();
        let row = [
            csv_cell(&r.date),
            csv_cell(r.mode.id()),
            csv_cell(&mins),
            csv_cell(&r.task),
        ];
        out.push_str(&row.join(","));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(date: &str, mode: Mode, mins: u32, task: &str) -> Record {
        Record {
            date: date.into(),
            mode,
            mins,
            task: task.into(),
        }
    }

    #[test]
    fn day_arithmetic_round_trips_and_crosses_month_and_leap_year() {
        assert_eq!(parse_day("1970-01-01"), Some(0));
        for d in ["2024-02-29", "2026-12-11", "2000-03-01", "1999-12-31"] {
            assert_eq!(format_day(parse_day(d).unwrap()), d);
        }
        assert_eq!(
            format_day(parse_day("2024-03-01").unwrap() - 1),
            "2024-02-29"
        );
        assert_eq!(parse_day("2026-13-01"), None);
        assert_eq!(parse_day("nope"), None);
    }

    #[test]
    fn weekday_labels_match_the_calendar() {
        // 2026-12-11 is a Friday.
        let r = Report::build(&[], "2026-12-11").unwrap();
        assert_eq!(r.days.last().unwrap().label, "Fr");
        assert_eq!(r.days[0].date, "2026-12-05");
        assert_eq!(r.days[0].label, "Sa");
        assert_eq!(r.days.len(), 7);
    }

    #[test]
    fn totals_count_only_focus_records_inside_the_range() {
        let records = [
            rec("2026-12-11", Mode::Focus, 25, "a"),
            rec("2026-12-11", Mode::Focus, 25, "b"),
            rec("2026-12-10", Mode::Short, 5, ""),
            rec("2026-12-04", Mode::Focus, 25, "old"),
            rec("2026-12-05", Mode::Focus, 10, "edge"),
        ];
        let r = Report::build(&records, "2026-12-11").unwrap();
        assert_eq!(r.pomodoros, 3);
        assert_eq!(r.days[6].minutes, 50);
        assert_eq!(r.days[0].minutes, 10);
        // 60 minutes in total.
        assert_eq!(r.focus_hours, "1.0h");
    }

    #[test]
    fn hours_round_to_one_decimal() {
        assert_eq!(bar_label(0), "");
        assert_eq!(bar_label(25), "0.4h");
        assert_eq!(bar_label(90), "1.5h");
        let r = Report::build(&[rec("2026-12-11", Mode::Focus, 25, "")], "2026-12-11").unwrap();
        assert_eq!(r.focus_hours, "0.4h");
    }

    #[test]
    fn bars_have_a_minimum_and_scale_to_the_longest_day() {
        let r = Report::build(&[rec("2026-12-11", Mode::Focus, 50, "")], "2026-12-11").unwrap();
        assert!((r.bar_percent(50) - 78.0).abs() < 0.01);
        assert!((r.bar_percent(0) - 2.0).abs() < 0.01);
        let empty = Report::build(&[], "2026-12-11").unwrap();
        assert!((empty.bar_percent(0) - 2.0).abs() < 0.01);
    }

    #[test]
    fn csv_quotes_every_field_and_doubles_quotes() {
        let csv = to_csv(&[rec("2026-12-11", Mode::Focus, 25, "say \"hi\", ok")]);
        assert_eq!(
            csv,
            "date,type,minutes,task\n\"2026-12-11\",\"focus\",\"25\",\"say \"\"hi\"\", ok\"\n"
        );
    }

    #[test]
    fn csv_neutralises_formula_cells() {
        for bad in ["=1+1", "+1", "-1", "@SUM(A1)", "\tx", "\rx"] {
            let csv = to_csv(&[rec("2026-12-11", Mode::Focus, 25, bad)]);
            let task = csv.lines().nth(1).unwrap_or_default();
            assert!(
                task.contains(&format!("\"'{}", &bad[..1])),
                "{bad:?} -> {csv:?}"
            );
        }
        let csv = to_csv(&[rec("2026-12-11", Mode::Focus, 25, "plain")]);
        assert!(csv.contains(",\"plain\"\n"));
    }

    #[test]
    fn empty_history_gives_only_the_header() {
        assert_eq!(to_csv(&[]), "date,type,minutes,task\n");
    }
}
