//! What the Recordings and Starred tabs show: search (names, descriptions and words in transcripts, with the line
//! that matched), the tab, the sort (S7), the groups by day (S1: Today, Yesterday, Earlier this week, then months),
//! each card's line ("9:30 am · 42:18 · M4A"), and the footer ("4 recordings · 3 saved to your server").

use jiff::civil::{Date, Weekday};
use jiff::{tz::TimeZone, Timestamp};

use crate::recording::{duration, Recording};
use crate::transcript::{self, Line};
use crate::words;

/// How the list is sorted (S7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    /// Newest first (the default; grouped by day).
    Newest,
    /// Oldest first (grouped by day).
    Oldest,
    /// Longest first (one plain list).
    Longest,
    /// Name, A to Z (one plain list).
    Name,
}

impl Sort {
    /// From settings (`sort`): anything unknown is newest.
    pub fn of(id: &str) -> Sort {
        match id {
            "oldest" => Sort::Oldest,
            "longest" => Sort::Longest,
            "name" => Sort::Name,
            _ => Sort::Newest,
        }
    }

    /// Whether the list is grouped by day.
    pub fn grouped(self) -> bool {
        matches!(self, Sort::Newest | Sort::Oldest)
    }
}

/// One card in the list.
#[derive(Debug, Clone, PartialEq)]
pub struct Card<'a> {
    /// The recording.
    pub recording: &'a Recording,
    /// While searching, the transcript line that matched (when the name and description didn't).
    pub matched: Option<&'a Line>,
}

/// The recordings a tab shows for a search, sorted. Search finds the words in the name, the description, or a line
/// of the transcript (any case).
pub fn filtered<'a>(
    all: &[&'a Recording],
    starred_only: bool,
    query: &str,
    sort: Sort,
) -> Vec<Card<'a>> {
    let q = query.trim().to_lowercase();
    let mut out: Vec<Card<'a>> = all
        .iter()
        .filter(|r| !starred_only || r.starred)
        .filter_map(|r| {
            if q.is_empty() {
                return Some(Card {
                    recording: r,
                    matched: None,
                });
            }
            if r.name.to_lowercase().contains(&q) || r.note.to_lowercase().contains(&q) {
                return Some(Card {
                    recording: r,
                    matched: None,
                });
            }
            transcript::find(&r.transcript, &q).map(|l| Card {
                recording: r,
                matched: Some(l),
            })
        })
        .collect();
    match sort {
        Sort::Newest => out.sort_by_key(|c| std::cmp::Reverse(c.recording.made)),
        Sort::Oldest => out.sort_by_key(|c| c.recording.made),
        Sort::Longest => out.sort_by(|a, b| {
            b.recording
                .seconds
                .cmp(&a.recording.seconds)
                .then(b.recording.made.cmp(&a.recording.made))
        }),
        Sort::Name => out.sort_by(|a, b| {
            a.recording
                .name
                .to_lowercase()
                .cmp(&b.recording.name.to_lowercase())
                .then(b.recording.made.cmp(&a.recording.made))
        }),
    }
    out
}

fn day_of(ms: i64, tz: &TimeZone) -> Date {
    Timestamp::from_millisecond(ms)
        .unwrap_or(Timestamp::UNIX_EPOCH)
        .to_zoned(tz.clone())
        .date()
}

fn week_start(d: Date, first: Weekday) -> Date {
    let back = (d.weekday().to_monday_zero_offset() - first.to_monday_zero_offset()).rem_euclid(7);
    d.checked_sub(jiff::Span::new().days(i64::from(back)))
        .unwrap_or(d)
}

const MONTHS: [&str; 12] = [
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
const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// The group label a recording falls under (S1): Today, Yesterday, Earlier this week (from Format's first day of the
/// week), then "November 2026".
pub fn group(made: i64, now: i64, tz: &TimeZone, first_day: Weekday) -> String {
    let d = day_of(made, tz);
    let today = day_of(now, tz);
    if d == today {
        return words::w("rec_group_today");
    }
    if today.yesterday().ok() == Some(d) {
        return words::w("rec_group_yesterday");
    }
    if d < today && d >= week_start(today, first_day) {
        return words::w("rec_group_this_week");
    }
    let m = MONTHS
        .get(usize::from(d.month().unsigned_abs()) - 1)
        .copied()
        .unwrap_or("");
    format!("{m} {}", d.year())
}

/// The list in groups: each label with its cards, in order (one unlabelled group when the sort isn't by time).
pub fn grouped<'a>(
    cards: Vec<Card<'a>>,
    sort: Sort,
    now: i64,
    tz: &TimeZone,
    first_day: Weekday,
) -> Vec<(String, Vec<Card<'a>>)> {
    if !sort.grouped() {
        return vec![(String::new(), cards)];
    }
    let mut out: Vec<(String, Vec<Card<'a>>)> = Vec::new();
    for c in cards {
        let g = group(c.recording.made, now, tz, first_day);
        match out.last_mut() {
            Some((label, list)) if *label == g => list.push(c),
            _ => out.push((g, vec![c])),
        }
    }
    out
}

/// When it was made, for its card: the time today ("9:30 am" or "09:30"), else "Thursday 10 December", with the year
/// when it isn't this year.
pub fn when(made: i64, now: i64, tz: &TimeZone, clock24: bool) -> String {
    let z = Timestamp::from_millisecond(made)
        .unwrap_or(Timestamp::UNIX_EPOCH)
        .to_zoned(tz.clone());
    let today = day_of(now, tz);
    if z.date() == today {
        let (h, m) = (z.hour(), z.minute());
        return if clock24 {
            format!("{h:02}:{m:02}")
        } else {
            let h12 = if h % 12 == 0 { 12 } else { h % 12 };
            format!("{h12}:{m:02} {}", if h < 12 { "am" } else { "pm" })
        };
    }
    let d = z.date();
    let day = DAYS
        .get(usize::from(
            d.weekday().to_monday_zero_offset().unsigned_abs(),
        ))
        .copied()
        .unwrap_or("");
    let month = MONTHS
        .get(usize::from(d.month().unsigned_abs()) - 1)
        .copied()
        .unwrap_or("");
    if d.year() == today.year() {
        format!("{day} {} {month}", d.day())
    } else {
        format!("{day} {} {month} {}", d.day(), d.year())
    }
}

/// A card's second line: "9:30 am · 42:18 · M4A".
pub fn card_line(r: &Recording, now: i64, tz: &TimeZone, clock24: bool) -> String {
    let kind = r
        .kind()
        .map(|f| f.label().to_string())
        .unwrap_or_else(|| r.ext.to_uppercase());
    format!(
        "{} · {} · {kind}",
        when(r.made, now, tz, clock24),
        duration(r.seconds)
    )
}

/// The footer: "4 recordings · 3 saved to your server" (the second part only when joined).
pub fn footer(all: &[&Recording], joined: bool) -> String {
    let count = words::count("rec_count", all.len() as i64);
    if !joined {
        return count;
    }
    let saved = all
        .iter()
        .filter(|r| !r.hash.is_empty() && !r.dirty)
        .count();
    words::fill("rec_count_saved", &[&count, &saved.to_string()])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tz() -> TimeZone {
        TimeZone::fixed(jiff::tz::offset(10))
    }

    // Tuesday 15 December 2026, 10:00 in Brisbane
    const NOW: i64 = 1_797_292_800_000;

    fn r(id: &str, name: &str, made: i64, seconds: i64) -> Recording {
        Recording::new(id, name, "", "m4a", seconds, made, 1)
    }

    #[test]
    fn days_and_groups() {
        let h = 3_600_000;
        assert_eq!(when(NOW, NOW, &tz(), false), "10:00 am");
        assert_eq!(when(NOW + 3 * h, NOW, &tz(), false), "1:00 pm");
        assert_eq!(when(NOW - 10 * h, NOW, &tz(), true), "00:00");
        assert_eq!(when(NOW - 24 * h, NOW, &tz(), false), "Monday 14 December");
        assert_eq!(
            when(NOW - 400 * 24 * h, NOW, &tz(), false),
            "Monday 10 November 2025"
        );
        assert_eq!(group(NOW - h, NOW, &tz(), Weekday::Monday), "Today");
        assert_eq!(
            group(NOW - 24 * h, NOW, &tz(), Weekday::Monday),
            "Yesterday"
        );
        // Sunday the 13th: last week when weeks start on Monday, this week when they start on Sunday
        assert_eq!(
            group(NOW - 48 * h, NOW, &tz(), Weekday::Monday),
            "December 2026"
        );
        assert_eq!(
            group(NOW - 48 * h, NOW, &tz(), Weekday::Sunday),
            "Earlier this week"
        );
        assert_eq!(
            group(NOW - 40 * 24 * h, NOW, &tz(), Weekday::Monday),
            "November 2026"
        );
    }

    #[test]
    fn search_tabs_and_sorts() {
        let h = 3_600_000;
        let mut a = r("a", "Team meeting", NOW - h, 60);
        a.starred = true;
        let mut b = r("b", "Lecture", NOW - 30 * h, 3600);
        b.transcript = vec![Line::new(0, 1, "the budget is due")];
        let mut c = r("c", "Shopping", NOW - 60 * 24 * h, 5);
        c.note = "BUDGET items".into();
        let all = vec![&a, &b, &c];
        let ids = |v: &[Card]| v.iter().map(|c| c.recording.id.clone()).collect::<Vec<_>>();
        assert_eq!(
            ids(&filtered(&all, false, "", Sort::Newest)),
            ["a", "b", "c"]
        );
        assert_eq!(ids(&filtered(&all, true, "", Sort::Newest)), ["a"]);
        let found = filtered(&all, false, "budget", Sort::Newest);
        assert_eq!(ids(&found), ["b", "c"]);
        assert_eq!(
            found[0].matched.map(|l| l.text.as_str()),
            Some("the budget is due")
        );
        assert!(found[1].matched.is_none());
        assert_eq!(
            ids(&filtered(&all, false, "", Sort::Oldest)),
            ["c", "b", "a"]
        );
        assert_eq!(
            ids(&filtered(&all, false, "", Sort::Longest)),
            ["b", "a", "c"]
        );
        assert_eq!(ids(&filtered(&all, false, "", Sort::Name)), ["b", "c", "a"]);
        assert_eq!(Sort::of("odd"), Sort::Newest);

        let g = grouped(
            filtered(&all, false, "", Sort::Newest),
            Sort::Newest,
            NOW,
            &tz(),
            Weekday::Monday,
        );
        let labels: Vec<&str> = g.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["Today", "Yesterday", "October 2026"]);
        let plain = grouped(
            filtered(&all, false, "", Sort::Name),
            Sort::Name,
            NOW,
            &tz(),
            Weekday::Monday,
        );
        assert_eq!(plain.len(), 1);
        assert_eq!(plain[0].0, "");
    }

    #[test]
    fn card_lines_and_the_footer() {
        let mut a = r("a", "Team meeting", NOW - 1_800_000, 2538);
        assert_eq!(card_line(&a, NOW, &tz(), false), "9:30 am · 42:18 · M4A");
        a.hash = "H".repeat(43);
        a.dirty = false;
        let b = r("b", "x", NOW, 1);
        assert_eq!(footer(&[&a, &b], false), "2 recordings");
        assert_eq!(
            footer(&[&a, &b], true),
            "2 recordings · 1 saved to your server"
        );
    }
}
