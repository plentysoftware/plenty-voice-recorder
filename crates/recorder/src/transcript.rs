//! What was said in a recording: lines of text, each with when it starts and ends (ms into the recording), in time
//! order, at most [`MAX_CHARS`] letters. 0.20.3's rules: cleaning what transcription gives back, plain and timed
//! text, SubRip and WebVTT subtitles, finding words (with "2 of 5" for S3), and moving lines and markers when a part
//! is trimmed or cut.

use serde_json::{json, Value};

use crate::json;

/// The most a transcript keeps (about ten hours of talking).
pub const MAX_CHARS: usize = 400_000;
/// The longest one line may be.
pub const MAX_LINE: usize = 4000;

/// One line of a transcript.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Where it starts, ms.
    pub start: i64,
    /// Where it ends, ms.
    pub end: i64,
    /// What was said.
    pub text: String,
}

impl Line {
    /// A line.
    pub fn new(start: i64, end: i64, text: &str) -> Line {
        Line {
            start,
            end,
            text: text.to_string(),
        }
    }
}

fn chars(s: &str) -> usize {
    s.chars().count()
}

/// `[[start, end, "text"], …]`.
pub fn to_json(lines: &[Line]) -> Value {
    Value::Array(
        lines
            .iter()
            .map(|l| json!([l.start, l.end, l.text]))
            .collect(),
    )
}

/// A transcript from JSON (0.20.3's `lines`): each `[start, end, "text"]`, control characters but new lines as
/// spaces, a line at most [`MAX_LINE`], stopping at [`MAX_CHARS`], sorted by start. Anything odd is left out.
pub fn from_json(v: Option<&Value>) -> Vec<Line> {
    let Some(Value::Array(a)) = v else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut total = 0usize;
    for item in a {
        let Value::Array(l) = item else { continue };
        let num = |i: usize| {
            l.get(i)
                .and_then(json::number_of)
                .map(|f| f.trunc() as i64)
                .unwrap_or(0)
                .max(0)
        };
        let raw = match l.get(2) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Null) | None => String::new(),
            Some(Value::Number(n)) => n.to_string(),
            Some(other) => other.to_string(),
        };
        let cleaned: String = raw
            .chars()
            .map(|c| if c.is_control() && c != '\n' { ' ' } else { c })
            .collect();
        let text = json::take(&cleaned, MAX_LINE);
        let n = chars(&text);
        if total + n > MAX_CHARS {
            break;
        }
        total += n;
        out.push(Line {
            start: num(0),
            end: num(1),
            text,
        });
    }
    out.sort_by_key(|l| l.start);
    out
}

/// All of it as one piece of text, a paragraph a line.
pub fn text(lines: &[Line]) -> String {
    lines
        .iter()
        .map(|l| l.text.trim())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// Plain text with each line's time first: "[0:12] So the plan is…".
pub fn timed_text(lines: &[Line]) -> String {
    lines
        .iter()
        .map(|l| format!("[{}] {}", clock(l.start, false), l.text.trim()))
        .collect::<Vec<_>>()
        .join("\n")
}

fn subtitle_end(l: &Line) -> i64 {
    l.end.max(l.start + 500)
}

/// SubRip subtitles (.srt).
pub fn srt(lines: &[Line]) -> String {
    lines
        .iter()
        .filter(|l| !l.text.trim().is_empty())
        .enumerate()
        .map(|(i, l)| {
            format!(
                "{}\n{} --> {}\n{}\n",
                i + 1,
                stamp(l.start, ','),
                stamp(subtitle_end(l), ','),
                l.text.trim()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// WebVTT subtitles (.vtt).
pub fn vtt(lines: &[Line]) -> String {
    let body = lines
        .iter()
        .filter(|l| !l.text.trim().is_empty())
        .map(|l| {
            format!(
                "{} --> {}\n{}\n",
                stamp(l.start, '.'),
                stamp(subtitle_end(l), '.'),
                l.text.trim()
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("WEBVTT\n\n{body}")
}

/// 00:01:02,345
pub fn stamp(ms: i64, sep: char) -> String {
    let t = ms.max(0);
    format!(
        "{:02}:{:02}:{:02}{sep}{:03}",
        t / 3_600_000,
        (t / 60_000) % 60,
        (t / 1000) % 60,
        t % 1000
    )
}

/// 1:02 or 1:02:03 (with tenths when asked: 0:05.4).
pub fn clock(ms: i64, tenths: bool) -> String {
    let t = ms.max(0);
    let (h, m, s) = (t / 3_600_000, (t / 60_000) % 60, (t / 1000) % 60);
    let base = if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    };
    if tenths {
        format!("{base}.{}", (t / 100) % 10)
    } else {
        base
    }
}

const NOTES: [&str; 9] = [
    "music",
    "silence",
    "blank_audio",
    "blank audio",
    "inaudible",
    "no speech",
    "applause",
    "laughter",
    "noise",
];

/// Tidies what transcription gives back: no "[BLANK_AUDIO]" (any bracketed note up to 40 letters) or "(music)" style
/// notes, no runs of spaces, and nothing at all when no letter or digit is left.
pub fn clean(text: &str) -> String {
    let mut s = String::with_capacity(text.len());
    let cs: Vec<char> = text.chars().collect();
    let mut i = 0;
    while let Some(&c) = cs.get(i) {
        if c == '[' {
            // up to 40 characters, none of them "]", then "]"
            let mut j = i + 1;
            while j < cs.len() && j - i - 1 <= 40 && cs.get(j) != Some(&']') {
                j += 1;
            }
            if cs.get(j) == Some(&']') && j - i - 1 <= 40 {
                s.push(' ');
                i = j + 1;
                continue;
            }
        }
        if c == '(' {
            if let Some(close) = cs.iter().skip(i + 1).position(|&x| x == ')') {
                let inner: String = cs
                    .get(i + 1..i + 1 + close)
                    .map(|x| x.iter().collect())
                    .unwrap_or_default();
                if NOTES.contains(&inner.to_lowercase().as_str()) {
                    s.push(' ');
                    i += close + 2;
                    continue;
                }
            }
        }
        s.push(c);
        i += 1;
    }
    let t = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().any(char::is_alphanumeric) {
        t
    } else {
        String::new()
    }
}

/// Adds new lines (cleaned, blank ones dropped) after the ones there, within [`MAX_CHARS`], sorted by start.
pub fn append(lines: &[Line], more: &[Line]) -> Vec<Line> {
    let mut total: usize = lines.iter().map(|l| chars(&l.text)).sum();
    let mut out = lines.to_vec();
    for l in more {
        let t = clean(&l.text);
        if t.is_empty() {
            continue;
        }
        let n = chars(&t);
        if total + n > MAX_CHARS {
            break;
        }
        total += n;
        out.push(Line {
            text: t,
            ..l.clone()
        });
    }
    out.sort_by_key(|l| l.start);
    out
}

/// The first line with `query` in it (any case), or None for a blank query.
pub fn find<'a>(lines: &'a [Line], query: &str) -> Option<&'a Line> {
    find_all(lines, query).first().and_then(|i| lines.get(*i))
}

/// The positions of every line with `query` in it, any case (S3's "2 of 5"); none for a blank query.
pub fn find_all(lines: &[Line], query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.text.to_lowercase().contains(&q))
        .map(|(i, _)| i)
        .collect()
}

/// Where a moment ends up after cutting `from..to` out (or, with `keep`, keeping only it), or None when it was in
/// the part taken away.
pub fn moved(t: i64, from: i64, to: i64, keep: bool) -> Option<i64> {
    if keep {
        if t < from || t > to {
            None
        } else {
            Some(t - from)
        }
    } else if t < from {
        Some(t)
    } else if t >= to {
        Some(t - (to - from))
    } else {
        None
    }
}

/// The transcript after a trim (`keep`) or cut: lines in the part removed go, lines across its edge are shortened.
pub fn edited(lines: &[Line], from: i64, to: i64, keep: bool) -> Vec<Line> {
    lines
        .iter()
        .filter_map(|l| {
            if keep {
                if l.end <= from || l.start >= to {
                    None
                } else {
                    Some(Line {
                        start: l.start.max(from) - from,
                        end: l.end.min(to) - from,
                        text: l.text.clone(),
                    })
                }
            } else if l.end <= from {
                Some(l.clone())
            } else if l.start >= to {
                Some(Line {
                    start: l.start - (to - from),
                    end: l.end - (to - from),
                    text: l.text.clone(),
                })
            } else if l.start >= from && l.end <= to {
                None
            } else {
                let s = moved(l.start, from, to, false).unwrap_or(from);
                let e = moved(l.end, from, to, false).unwrap_or(from);
                Some(Line {
                    start: s,
                    end: s.max(e),
                    text: l.text.clone(),
                })
            }
        })
        .collect()
}

/// Markers after a trim or cut (ones in the part removed go).
pub fn edited_markers(marks: &[i64], from: i64, to: i64, keep: bool) -> Vec<i64> {
    let mut out: Vec<i64> = marks
        .iter()
        .filter_map(|m| moved(*m, from, to, keep))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // 0.20.3's TranscriptTest, the same inputs and answers
    fn lines() -> Vec<Line> {
        append(
            &[],
            &[
                Line::new(0, 2000, " Hello there."),
                Line::new(2000, 5500, "[BLANK_AUDIO]"),
                Line::new(5500, 9000, " This is   a test. "),
                Line::new(65_000, 3_725_123, "Long one"),
            ],
        )
    }

    #[test]
    fn made_up_notes_and_blank_lines_go() {
        let t: Vec<String> = lines().into_iter().map(|l| l.text).collect();
        assert_eq!(t, ["Hello there.", "This is a test.", "Long one"]);
        assert_eq!(clean(" (music) [Music] ... "), "");
        assert_eq!(clean(" Okay (laughter) so"), "Okay so");
        assert_eq!(clean("(Applause) Right"), "Right");
        assert_eq!(clean("We said (twice) it"), "We said (twice) it");
    }

    #[test]
    fn plain_and_timed_text() {
        assert_eq!(text(&lines()), "Hello there.\nThis is a test.\nLong one");
        assert_eq!(
            timed_text(&lines()),
            "[0:00] Hello there.\n[0:05] This is a test.\n[1:05] Long one"
        );
    }

    #[test]
    fn subtitles() {
        let s = srt(&lines());
        assert!(s.starts_with("1\n00:00:00,000 --> 00:00:02,000\nHello there.\n"));
        assert!(s.contains("3\n00:01:05,000 --> 01:02:05,123\nLong one\n"));
        assert!(
            vtt(&lines()).starts_with("WEBVTT\n\n00:00:00.000 --> 00:00:02.000\nHello there.\n")
        );
        // a line shorter than half a second shows for half a second
        assert!(srt(&[Line::new(1000, 1000, "Hi")]).contains("00:00:01,500"));
    }

    #[test]
    fn clocks() {
        assert_eq!(clock(0, false), "0:00");
        assert_eq!(clock(3_723_000, false), "1:02:03");
        assert_eq!(clock(5_400, true), "0:05.4");
        assert_eq!(stamp(1005, ','), "00:00:01,005");
    }

    #[test]
    fn cutting_moves_the_transcript_and_markers() {
        let cut = edited(&lines(), 1000, 6000, false);
        assert_eq!(
            cut,
            [
                Line::new(0, 1000, "Hello there."),
                Line::new(1000, 4000, "This is a test."),
                Line::new(60_000, 3_720_123, "Long one")
            ]
        );
        assert_eq!(
            edited_markers(&[500, 1500, 7000], 1000, 6000, false),
            [500, 2000]
        );
    }

    #[test]
    fn trimming_keeps_only_the_part() {
        let trim = edited(&lines(), 1000, 6000, true);
        assert_eq!(
            trim,
            [
                Line::new(0, 1000, "Hello there."),
                Line::new(4500, 5000, "This is a test.")
            ]
        );
        assert_eq!(edited_markers(&[500, 1500, 7000], 1000, 6000, true), [500]);
        assert_eq!(moved(7000, 1000, 6000, true), None);
    }

    #[test]
    fn search_finds_what_was_said() {
        assert_eq!(
            find(&lines(), "TEST").map(|l| l.text.as_str()),
            Some("This is a test.")
        );
        assert_eq!(find(&lines(), "missing"), None);
        assert_eq!(find(&lines(), " "), None);
        assert_eq!(find_all(&lines(), "e"), [0, 1, 2]);
    }

    #[test]
    fn transcripts_stay_within_their_size() {
        let big: Vec<Line> = (0..2000)
            .map(|i| Line::new(i * 1000, i * 1000 + 900, &"x".repeat(300)))
            .collect();
        let kept = append(&[], &big);
        assert!(kept.iter().map(|l| l.text.len()).sum::<usize>() <= MAX_CHARS);
    }

    #[test]
    fn json_both_ways_and_odd_input() {
        let v = serde_json::json!([
            [5000, 6000, "b"],
            [0, 900, "a\u{0007}\nz"],
            "junk",
            [-5, "7", 3]
        ]);
        let l = from_json(Some(&v));
        assert_eq!(
            l,
            [
                Line::new(0, 900, "a \nz"),
                Line::new(0, 7, "3"),
                Line::new(5000, 6000, "b")
            ]
        );
        assert_eq!(
            to_json(&[Line::new(0, 1000, "hi")]).to_string(),
            r#"[[0,1000,"hi"]]"#
        );
        assert!(from_json(None).is_empty());
    }
}
