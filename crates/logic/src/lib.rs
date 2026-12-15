//! Plenty Voice Recorder's logic (part 1: as far as it got): what's kept in Plenty Core's store ([`kept`]), the
//! takeover of 0.20.3's folder into it ([`takeover`]), doing the sound files' moves the engine asks for ([`files`]),
//! and the recording session ([`session`]: the spec, the writer, marks, pauses, the waveform, transcription's pieces,
//! saving with "Recording 4" and `named: false`, discarding). Everything the phone does goes through [`Phone`], so it
//! all runs on the computer with a fake.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod bin;
pub mod files;
pub mod kept;
pub mod models;
pub mod player;
pub mod session;
pub mod state;
pub mod takeover;
pub mod transcribe;

use std::path::Path;

use plenty_audio::SoundWriter;
use recorder::format::Format;

/// What the logic needs from the phone.
pub trait Phone: Send + Sync {
    /// Now, ms since 1970.
    fn now_ms(&self) -> i64;
    /// A new id for a recording (a UUID on the phone).
    fn new_id(&self) -> String;
    /// The phone's own encoder for M4A (AAC) or 3GP (AMR-WB) into `path` (Plenty Core's `codec::PlatformWriter`).
    fn platform_writer(
        &self,
        path: &Path,
        format: Format,
        rate: u32,
        channels: u16,
        bitrate: u32,
    ) -> Result<Box<dyn SoundWriter>, String>;
    /// This phone's model name, for a recording's "Recorded on".
    fn model(&self) -> String;
}
