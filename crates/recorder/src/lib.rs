//! Plenty Voice Recorder's engine: the rules and the data, with no screens, no sound and no phone calls (design
//! handover §8 and §9).
//!
//! It keeps 0.20.3's facts exactly: a recording's fields and the list file's shape (`files/recordings.json`), names
//! ("Recording 4", 80 letters), descriptions (2,000), places (five places), formats, rates and bit rates, transcripts
//! (400,000 letters, cleaning, .txt, timed .txt, .srt, .vtt) and markers moving with a trim or cut, merging two
//! phones' changes detail by detail, Plenty Connect's records (`recordings`) and the other-device records, the
//! recycle bin's entries (kind `recording`), the app's own zip both ways and folder save and add, FUTO's models
//! (sizes and SHA-256s), the settings with their rules, recovering a recording cut short, and the takeover of
//! 0.20.3's files. It adds the rewrite's new rules (handover §6): `named` (name it later), sort (S7), grouping by
//! day (S1) and finding in a transcript (S3).
//!
//! ```
//! use recorder::transcript::{srt, Line};
//! assert_eq!(srt(&[Line::new(0, 2000, "Hello")]), "1\n00:00:00,000 --> 00:00:02,000\nHello\n");
//! assert_eq!(recorder::recording::duration(2538), "42:18");
//! ```

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod export;
pub mod format;
pub mod json;
pub mod library;
pub mod list;
pub mod merge;
pub mod models;
pub mod recording;
pub mod settings;
pub mod sync;
pub mod takeover;
pub mod transcript;
pub mod words;

/// The sources that ask for words, so a test can check every word they ask for is there.
#[cfg(test)]
pub(crate) const SOURCES: &[&str] = &[
    include_str!("export.rs"),
    include_str!("library.rs"),
    include_str!("list.rs"),
    include_str!("models.rs"),
    include_str!("sync.rs"),
];
