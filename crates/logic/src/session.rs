//! One recording being made (0.20.3's `Recorder`, as plain rules): the sound comes in from the microphone (Plenty
//! Core's `audio::start_mic`) and goes to the format's writer; the time is counted from the frames written (so a
//! pause doesn't count); marks are moments in ms; the waveform is drawn as it comes; while transcription is on, the
//! sound is turned into 16 kHz pieces cut at pauses for the queue (and the time off is counted, so each piece knows
//! where it is). Saving names it ("Recording 4" with `named: false` unless a name was typed: handover §6.8), or
//! throws away anything under a second ("That was too short to save.").

use std::fs::File;
use std::path::PathBuf;

use plenty_audio::flac::FlacWriter;
#[cfg(feature = "mp3")]
use plenty_audio::mp3::Mp3Writer;
use plenty_audio::peaks::Peaks;
use plenty_audio::resample::Resampler;
use plenty_audio::speech::{Piece, SpeechChunker};
use plenty_audio::wav::WavWriter;
use plenty_audio::SoundWriter;
use recorder::format::{Format, Spec, MAX_FILE};
use recorder::library::Library;
use recorder::recording::{clean_name, Recording};

use crate::files::Folders;
use crate::Phone;

/// Why it's paused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paused {
    /// The person paused it.
    ByYou,
    /// A phone call.
    Call,
    /// Another app took the microphone.
    MicTaken,
}

/// A recording being made.
pub struct Session {
    /// Its id (the same on every phone once saved).
    pub id: String,
    /// What it's really made with.
    pub spec: Spec,
    file: String,
    path: PathBuf,
    writer: Option<Box<dyn SoundWriter>>,
    frames: u64,
    paused: Option<Paused>,
    marks: Vec<i64>,
    peaks: Peaks,
    transcribing: bool,
    resampler: Resampler,
    chunker: SpeechChunker,
    /// The name typed while recording ("" for none yet).
    pub name: String,
    /// Where it was made ("lat,lon"), when that's on.
    pub place: String,
    /// The microphone's name, for "Recorded on".
    pub mic: String,
}

pub(crate) fn writer(
    phone: &dyn Phone,
    path: &std::path::Path,
    spec: Spec,
) -> Result<Box<dyn SoundWriter>, String> {
    let file = || File::create(path).map_err(|e| e.to_string());
    let e = |x: plenty_audio::AudioError| x.to_string();
    Ok(match spec.format {
        Format::Wav => Box::new(WavWriter::new(file()?, spec.rate, spec.channels).map_err(e)?),
        Format::Flac => Box::new(FlacWriter::new(file()?, spec.rate, spec.channels).map_err(e)?),
        #[cfg(feature = "mp3")]
        Format::Mp3 => {
            Box::new(Mp3Writer::new(file()?, spec.rate, spec.channels, spec.bitrate()).map_err(e)?)
        }
        #[cfg(not(feature = "mp3"))]
        Format::Mp3 => return Err("MP3 isn't in this build".into()),
        Format::M4a | Format::ThreeGp => {
            phone.platform_writer(path, spec.format, spec.rate, spec.channels, spec.bitrate())?
        }
    })
}

impl Session {
    /// Starts one: `spec` as really used (Spec::effective with the microphone's most), transcribing from the start or
    /// not. Its file is `rec-<ms>.<ext>` in the recordings folder (0.20.3's name, so a recording cut short by the app
    /// closing is found and recovered).
    pub fn start(
        phone: &dyn Phone,
        folders: &Folders,
        spec: Spec,
        transcribe: bool,
    ) -> Result<Session, String> {
        let file = format!("rec-{}.{}", phone.now_ms(), spec.format.ext());
        let path = folders.recordings.join(&file);
        let w = writer(phone, &path, spec)?;
        Ok(Session {
            id: phone.new_id(),
            spec,
            file,
            path,
            writer: Some(w),
            frames: 0,
            paused: None,
            marks: Vec::new(),
            peaks: Peaks::new(spec.rate, usize::from(spec.channels)),
            transcribing: transcribe,
            resampler: Resampler::new(spec.rate, usize::from(spec.channels), 16_000),
            chunker: SpeechChunker::default(),
            name: String::new(),
            place: String::new(),
            mic: String::new(),
        })
    }

    /// The time recorded so far, ms (pauses don't count).
    pub fn elapsed_ms(&self) -> i64 {
        (self.frames * 1000 / u64::from(self.spec.rate.max(1))) as i64
    }

    /// Why it's paused, if it is.
    pub fn paused(&self) -> Option<Paused> {
        self.paused
    }

    /// Whether transcription is on.
    pub fn transcribing(&self) -> bool {
        self.transcribing
    }

    /// The waveform so far (one byte a bar, 20 a second).
    pub fn bars(&self) -> &[u8] {
        self.peaks.bars()
    }

    /// The marks so far (ms).
    pub fn marks(&self) -> &[i64] {
        &self.marks
    }

    /// The sound's file name.
    pub fn file(&self) -> &str {
        &self.file
    }

    /// Sound from the microphone. Gives back pieces ready for transcription's queue. Nothing while paused.
    pub fn push(&mut self, pcm: &[i16]) -> Result<Vec<Piece>, String> {
        if self.paused.is_some() || pcm.is_empty() {
            return Ok(Vec::new());
        }
        let Some(w) = self.writer.as_mut() else {
            return Ok(Vec::new());
        };
        w.write(pcm).map_err(|e| e.to_string())?;
        let frames = pcm.len() / usize::from(self.spec.channels.max(1));
        self.frames += frames as u64;
        self.peaks.push(pcm);
        let at16 = self.resampler.push(pcm);
        if self.transcribing {
            Ok(self.chunker.push(&at16))
        } else {
            Ok(self.chunker.skip(at16.len() as u64).into_iter().collect())
        }
    }

    /// Whether it must stop and save: the phone is nearly full (`free` bytes left), or the file is as big as a file
    /// on the server may be.
    pub fn must_stop(&self, free: u64) -> bool {
        free < self.spec.room_to_keep()
            || self.writer.as_ref().is_some_and(|w| w.bytes() >= MAX_FILE)
    }

    /// Mark: the moment now ("Marked 3:10"). The same moment twice is one mark.
    pub fn mark(&mut self) -> i64 {
        let at = self.elapsed_ms();
        if !self.marks.contains(&at) {
            self.marks.push(at);
        }
        at
    }

    /// Pauses (the person, a call, the microphone taken).
    pub fn pause(&mut self, why: Paused) {
        if self.paused.is_none() {
            self.paused = Some(why);
        }
    }

    /// Carries on.
    pub fn resume(&mut self) {
        self.paused = None;
    }

    /// Transcription on or off while recording: turning it off sends what's waiting as a piece.
    pub fn set_transcribing(&mut self, on: bool) -> Option<Piece> {
        if self.transcribing == on {
            return None;
        }
        self.transcribing = on;
        if on {
            None
        } else {
            self.chunker.skip(0)
        }
    }

    /// Stops and saves it into `lib`: the name typed, or the next "Recording N" (not yet named); the time it began;
    /// its marks and how it was made. Gives back the recording and the last piece for transcription, or None when it
    /// was under a second (its file deleted: "That was too short to save.").
    pub fn save(
        mut self,
        phone: &dyn Phone,
        lib: &mut Library,
        word: &str,
        author: &str,
    ) -> Result<Option<(Recording, Option<Piece>)>, String> {
        let last = if self.transcribing {
            self.chunker.flush()
        } else {
            None
        };
        if let Some(w) = self.writer.take() {
            w.finish().map_err(|e| e.to_string())?;
        }
        let ms = self.elapsed_ms();
        if ms < 1000 {
            let _ = std::fs::remove_file(&self.path);
            return Ok(None);
        }
        let seconds = (ms + 500) / 1000;
        let size = std::fs::metadata(&self.path)
            .map(|m| m.len() as i64)
            .unwrap_or(0);
        let typed = clean_name(&self.name);
        let (name, named) = if typed.is_empty() {
            (lib.next_name(word), Some(false))
        } else {
            (typed, None)
        };
        let mut r = Recording::new(
            &self.id,
            &name,
            &self.file,
            self.spec.format.ext(),
            seconds,
            phone.now_ms() - ms,
            size,
        );
        r.named = named;
        self.marks.sort_unstable();
        r.markers = self.marks.clone();
        r.format = self.spec.format.id().to_string();
        r.rate = i64::from(self.spec.rate);
        r.channels = i64::from(self.spec.channels);
        r.bitrate = i64::from(self.spec.kept_bitrate());
        r.author = author.to_string();
        r.device = [phone.model(), self.mic.clone()]
            .into_iter()
            .filter(|s| !s.trim().is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        r.place = recorder::recording::safe_place(&self.place);
        lib.put(r.clone());
        Ok(Some((r, last)))
    }

    /// Throws it away (Discard, after its question): the file goes.
    pub fn discard(mut self) {
        drop(self.writer.take());
        let _ = std::fs::remove_file(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use recorder::format::Quality;
    use std::sync::atomic::{AtomicI64, Ordering};

    struct Fake {
        now: AtomicI64,
    }

    impl Phone for Fake {
        fn now_ms(&self) -> i64 {
            self.now.load(Ordering::SeqCst)
        }
        fn new_id(&self) -> String {
            "id-1".into()
        }
        fn platform_writer(
            &self,
            path: &std::path::Path,
            _f: Format,
            rate: u32,
            ch: u16,
            _b: u32,
        ) -> Result<Box<dyn SoundWriter>, String> {
            // stands in for the phone's encoder: a WAV in the M4A's place
            Ok(Box::new(
                WavWriter::new(File::create(path).map_err(|e| e.to_string())?, rate, ch)
                    .map_err(|e| e.to_string())?,
            ))
        }
        fn model(&self) -> String {
            "Pixel 9a".into()
        }
    }

    fn talk(frames: usize, rate: u32) -> Vec<i16> {
        (0..frames)
            .map(|i| {
                ((i as f64 * 220.0 * 2.0 * std::f64::consts::PI / f64::from(rate)).sin() * 9000.0)
                    as i16
            })
            .collect()
    }

    fn spec(format: Format, rate: u32) -> Spec {
        Spec {
            format,
            rate,
            channels: 1,
            quality: Quality::High,
        }
    }

    #[test]
    fn record_mark_pause_save_in_each_format() {
        let mut formats = vec![Format::Wav, Format::Flac, Format::M4a];
        if cfg!(feature = "mp3") {
            formats.push(Format::Mp3);
        }
        for format in formats {
            let d = tempfile::tempdir().unwrap();
            let folders = Folders::new(d.path()).unwrap();
            let phone = Fake {
                now: AtomicI64::new(1_765_000_000_000),
            };
            let mut s = Session::start(&phone, &folders, spec(format, 16_000), false).unwrap();
            assert!(s.file().starts_with("rec-1765000000000."));
            s.push(&talk(16_000 * 2, 16_000)).unwrap();
            assert_eq!(s.mark(), 2000);
            assert_eq!(s.mark(), 2000, "the same moment once");
            s.pause(Paused::Call);
            s.push(&talk(16_000, 16_000)).unwrap();
            assert_eq!(s.elapsed_ms(), 2000, "a pause doesn't count");
            s.resume();
            s.push(&talk(16_000, 16_000)).unwrap();
            assert_eq!(s.bars().len(), 60);
            phone.now.store(1_765_000_010_000, Ordering::SeqCst);
            let mut lib = Library::new();
            let (r, _) = s
                .save(&phone, &mut lib, "Recording", "Declan")
                .unwrap()
                .unwrap();
            assert_eq!(
                (r.name.as_str(), r.named),
                ("Recording 1", Some(false)),
                "{format:?}"
            );
            assert_eq!((r.seconds, r.made), (3, 1_765_000_007_000));
            assert_eq!(r.markers, [2000]);
            assert_eq!(r.format, format.id());
            assert_eq!(r.device, "Pixel 9a");
            assert!(r.size > 0);
            assert!(folders.recordings.join(&r.file).exists());
            assert_eq!(lib.get("id-1").unwrap().name, "Recording 1");
        }
    }

    #[test]
    fn named_while_recording_too_short_and_discarded() {
        let d = tempfile::tempdir().unwrap();
        let folders = Folders::new(d.path()).unwrap();
        let phone = Fake {
            now: AtomicI64::new(5_000),
        };
        let mut s = Session::start(&phone, &folders, spec(Format::Wav, 8_000), false).unwrap();
        s.name = " Team meeting\n".into();
        s.mic = "Phone's microphone".into();
        s.place = "-27.4698,153.0251".into();
        s.push(&talk(8_000 * 2, 8_000)).unwrap();
        let mut lib = Library::new();
        let (r, _) = s.save(&phone, &mut lib, "Recording", "").unwrap().unwrap();
        assert_eq!((r.name.as_str(), r.named), ("Team meeting", None));
        assert_eq!(r.device, "Pixel 9a · Phone's microphone");
        assert_eq!(r.place, "-27.46980,153.02510");
        assert_eq!(r.bitrate, 0, "WAV keeps no bit rate");

        let mut short = Session::start(&phone, &folders, spec(Format::Wav, 8_000), false).unwrap();
        short.push(&talk(4_000, 8_000)).unwrap();
        let path = folders.recordings.join(short.file());
        assert!(short
            .save(&phone, &mut lib, "Recording", "")
            .unwrap()
            .is_none());
        assert!(!path.exists());

        let gone = Session::start(&phone, &folders, spec(Format::Flac, 8_000), false).unwrap();
        let path = folders.recordings.join(gone.file());
        gone.discard();
        assert!(!path.exists());
    }

    #[test]
    fn transcription_pieces_know_where_they_are() {
        let d = tempfile::tempdir().unwrap();
        let folders = Folders::new(d.path()).unwrap();
        let phone = Fake {
            now: AtomicI64::new(5_000),
        };
        let mut s = Session::start(&phone, &folders, spec(Format::Wav, 16_000), false).unwrap();
        s.push(&talk(16_000 * 3, 16_000)).unwrap(); // three seconds not transcribed
        assert!(s.set_transcribing(true).is_none());
        let mut pieces = Vec::new();
        for _ in 0..10 {
            pieces.extend(s.push(&talk(16_000, 16_000)).unwrap());
        }
        pieces.extend(s.set_transcribing(false));
        assert!(!pieces.is_empty());
        assert!(
            (pieces[0].start_ms as i64 - 3000).abs() < 50,
            "starts after the three seconds off: {}",
            pieces[0].start_ms
        );
        assert!(s.must_stop(1024));
        assert!(!s.must_stop(1 << 40));
        let mut lib = Library::new();
        let (_, last) = s.save(&phone, &mut lib, "Recording", "").unwrap().unwrap();
        assert!(last.is_none(), "turned off: nothing left over");
    }
}
