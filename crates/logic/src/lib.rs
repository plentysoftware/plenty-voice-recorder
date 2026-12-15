//! Plenty Voice Recorder's logic, with no screens: everything the Slint app (`crates/app`) and the shell's hooks use,
//! tested on the computer through [`Phone`] and each module's own small traits with fakes.
//!
//! - [`kept`], [`state`]: what's kept in Plenty Core's store (0.20.3's list-file shape), open in memory, and the
//!   changes people make (rename names it, describe, star, delete to the bin with Undo, lines, markers, sharing,
//!   trim and cut, the tidy-up with recovered recordings); [`bin`]: the recycle bin (0.20.3's entries).
//! - [`takeover`]: 0.20.3's folder read once and moved in; [`files`]: the sound files' moves.
//! - [`session`]: one recording being made in any format; [`player`]: playing with skip silence and our own
//!   time-stretch, in the recording's own time; [`transcribe`]: the worker on the queue; [`models`]: FUTO's
//!   downloads, imports and the newer-phone check.
//! - [`connect`]: Plenty Connect's round with the sound in pieces; [`devices`]: other-device and folder sync;
//!   [`data`]: Your data, the folders, Space used, the settings file and the backup.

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
pub mod connect;
pub mod data;
pub mod devices;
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
