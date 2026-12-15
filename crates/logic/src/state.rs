//! Everything kept, open in memory ([`Rec`]), and the changes people make to it: rename (which names it), describe,
//! star, delete straight to the bin with Undo (handover §4 #4), bring back and empty the bin, fix a transcript line
//! or delete it, markers, who it's shared with and this phone only, trim or cut (new or replacing, the transcript
//! and markers moved with the sound), and the tidy-up at start (a recording cut short by the app closing comes back
//! as "Recovered recording"). Each change is kept straight away.

use std::path::{Path, PathBuf};

use plenty_audio::edit::Edit;
use plenty_audio::{frames_of, ms_of};
use recorder::format::{Format, Spec};
use recorder::json::Obj;
use recorder::library::{FileJob, Library};
use recorder::recording::{clean_name, Recording, MAX_NOTE};
use recorder::transcript::{edited, edited_markers, Line};
use recorder::words::{fill, w};
use serde_json::Value;

use crate::bin::Bin;
use crate::files::Folders;
use crate::kept::Kept;
use crate::player::Source;
use crate::Phone;

/// The store's folder inside the app's `files`.
pub const STORE_DIR: &str = "plenty-store";

/// Everything kept.
pub struct Rec {
    /// The store.
    pub kept: Kept,
    /// The recordings.
    pub lib: Library,
    /// The settings (0.20.3's keys).
    pub settings: Obj,
    /// The recycle bin.
    pub bin: Bin,
    /// The sound folders.
    pub folders: Folders,
    /// The app's `files` folder.
    pub files: PathBuf,
    /// The store's folder.
    pub store_dir: PathBuf,
}

fn io(e: impl std::fmt::Display) -> String {
    e.to_string()
}

impl Rec {
    /// Opens what's kept in the app's `files` folder.
    pub fn open(files: &Path) -> Result<Rec, String> {
        let store_dir = files.join(STORE_DIR);
        std::fs::create_dir_all(&store_dir).map_err(io)?;
        let kept = Kept::open(&store_dir).map_err(io)?;
        let lib = kept.library().map_err(io)?;
        let settings = kept.settings();
        Ok(Rec {
            bin: Bin::open(&store_dir),
            folders: Folders::new(files).map_err(io)?,
            kept,
            lib,
            settings,
            files: files.to_path_buf(),
            store_dir,
        })
    }

    /// Keeps the recordings and the bin.
    pub fn save(&self, now: i64) -> Result<(), String> {
        self.kept.save(&self.lib, now).map_err(io)?;
        self.bin.save().map_err(io)
    }

    /// Keeps the settings.
    pub fn save_settings(&self) -> Result<(), String> {
        self.kept.save_settings(&self.settings).map_err(io)
    }

    /// A setting changed (by the person: protected ones can be turned on here).
    pub fn set(&mut self, key: &str, value: Value) -> Result<(), String> {
        let mut change = Obj::new();
        change.insert(key.to_string(), value);
        self.settings = recorder::settings::merged(&self.settings, &change, false);
        self.save_settings()
    }

    /// A recording's sound file, when it's on this phone.
    pub fn sound(&self, id: &str) -> Option<PathBuf> {
        let r = self.lib.get(id)?;
        self.folders.sound(&r.file).filter(|p| p.exists())
    }

    fn change(
        &mut self,
        id: &str,
        now: i64,
        f: impl FnOnce(&mut Recording),
    ) -> Result<bool, String> {
        let Some(mut r) = self.lib.get(id).cloned() else {
            return Ok(false);
        };
        f(&mut r);
        self.lib.put(r);
        self.save(now)?;
        Ok(true)
    }

    /// Renames one; it now counts as named (the Name it button goes).
    pub fn rename(&mut self, id: &str, name: &str, now: i64) -> Result<bool, String> {
        if clean_name(name).is_empty() {
            return Ok(false);
        }
        let done = self.lib.rename(id, name);
        self.save(now)?;
        Ok(done)
    }

    /// A new description (at most 2,000 letters).
    pub fn describe(&mut self, id: &str, note: &str, now: i64) -> Result<bool, String> {
        let note = recorder::json::take(note.trim(), MAX_NOTE);
        self.change(id, now, |r| r.note = note)
    }

    /// Stars or unstars some.
    pub fn star(&mut self, ids: &[String], on: bool, now: i64) -> Result<(), String> {
        for id in ids {
            if let Some(mut r) = self.lib.get(id).cloned() {
                if r.starred != on {
                    r.starred = on;
                    self.lib.put(r);
                }
            }
        }
        self.save(now)
    }

    /// Deletes some straight to the bin (their sound moved into the bin's folder): the bin ids, for Undo, and the
    /// words ("Moved to the bin", "2 moved to the bin"). Someone else's recordings are left alone.
    pub fn delete(&mut self, ids: &[String], now: i64) -> Result<(Vec<String>, String), String> {
        let mut binned = Vec::new();
        for id in ids {
            if self.lib.get(id).is_none_or(Recording::theirs) {
                continue;
            }
            if let Some((item, jobs)) = self.lib.delete(id) {
                self.folders.apply(&jobs);
                binned.push(self.bin.add(&item, now));
            }
        }
        self.save(now)?;
        let words = if binned.len() == 1 {
            w("rec_moved_to_bin")
        } else {
            fill("rec_moved_to_bin_n", &[&binned.len().to_string()])
        };
        Ok((binned, words))
    }

    /// Brings recordings back from the bin (Undo, or Bring it back): the ids back.
    pub fn restore(&mut self, bin_ids: &[String], now: i64) -> Result<Vec<String>, String> {
        let mut back = Vec::new();
        for b in bin_ids {
            if let Some((id, jobs)) = self.bin.restore(b, &mut self.lib, &self.folders.bin) {
                self.folders.apply(&jobs);
                back.push(id);
            }
        }
        self.save(now)?;
        Ok(back)
    }

    /// Deletes one from the bin for good.
    pub fn forget(&mut self, bin_id: &str, now: i64) -> Result<(), String> {
        if let Some(f) = self.bin.forget(bin_id) {
            let _ = std::fs::remove_file(self.folders.bin.join(f));
        }
        self.save(now)
    }

    /// Empties the bin (all), or what's waited 30 days.
    pub fn empty_bin(&mut self, now: i64, all: bool) -> Result<usize, String> {
        let files = self.bin.empty(now, all);
        let n = files.len();
        for f in files {
            let _ = std::fs::remove_file(self.folders.bin.join(f));
        }
        self.save(now)?;
        Ok(n)
    }

    /// Fixes a word in a transcript line (empty words delete the line).
    pub fn fix_line(
        &mut self,
        id: &str,
        index: usize,
        text: &str,
        now: i64,
    ) -> Result<bool, String> {
        let text = recorder::transcript::clean(text);
        self.change(id, now, |r| {
            if text.is_empty() {
                if index < r.transcript.len() {
                    r.transcript.remove(index);
                }
            } else if let Some(l) = r.transcript.get_mut(index) {
                l.text = text;
            }
        })
    }

    /// Clears a transcript (before Transcribe again).
    pub fn clear_transcript(&mut self, id: &str, now: i64) -> Result<bool, String> {
        self.change(id, now, |r| r.transcript.clear())
    }

    /// Adds a marker at `ms` (people who can edit).
    pub fn mark(&mut self, id: &str, ms: i64, now: i64) -> Result<bool, String> {
        self.change(id, now, |r| {
            if !r.markers.contains(&ms) && r.markers.len() < recorder::recording::MAX_MARKERS {
                r.markers.push(ms);
                r.markers.sort_unstable();
            }
        })
    }

    /// Takes the markers off.
    pub fn markers_off(&mut self, id: &str, now: i64) -> Result<bool, String> {
        self.change(id, now, |r| r.markers.clear())
    }

    /// Who it's shared with on Plenty Connect, and this phone only.
    pub fn share(&mut self, id: &str, share: &str, local: bool, now: i64) -> Result<(), String> {
        self.lib.set_place(id, share, local);
        self.save(now)
    }

    /// The tidy-up at start (not while recording): files cut short by the app closing come back as "Recovered
    /// recording" (a WAV's header mended first), and files nothing uses go. `seconds_of` reads how long a file plays.
    /// Gives back the names recovered.
    pub fn tidy(
        &mut self,
        phone: &dyn Phone,
        seconds_of: &dyn Fn(&Path) -> Option<i64>,
    ) -> Result<Vec<String>, String> {
        let now = phone.now_ms();
        let listing = self.folders.listing();
        let (recover, delete) = self.lib.tidy_plan(&listing, now);
        let mut names = Vec::new();
        for f in recover {
            let Some(path) = self.folders.sound(&f) else {
                continue;
            };
            if f.ends_with(".wav") {
                if let Ok(mut file) = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(&path)
                {
                    let _ = plenty_audio::wav::repair(&mut file);
                }
            }
            match seconds_of(&path).filter(|&s| s >= 1) {
                Some(seconds) => {
                    let (_, modified, size) = listing
                        .iter()
                        .find(|(n, _, _)| *n == f)
                        .cloned()
                        .unwrap_or_default();
                    let name = self.lib.recovered(
                        &phone.new_id(),
                        &w("rec_recovered"),
                        &f,
                        seconds,
                        modified,
                        i64::try_from(size).unwrap_or(0),
                    );
                    names.push(name);
                }
                None => {
                    let _ = std::fs::remove_file(path);
                }
            }
        }
        self.folders
            .apply(&delete.into_iter().map(FileJob::Delete).collect::<Vec<_>>());
        let strays: Vec<String> = std::fs::read_dir(&self.folders.bin)
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        for f in self.bin.strays(&strays) {
            let _ = std::fs::remove_file(self.folders.bin.join(f));
        }
        self.empty_bin(now, false)?;
        Ok(names)
    }
}

/// Trim (keep `from`..`to`) or cut (take it out).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cut {
    /// From, ms.
    pub from: i64,
    /// To, ms.
    pub to: i64,
    /// Keep the part (trim), or take it out (cut).
    pub keep: bool,
    /// Replace the recording (the original to the bin), or save as a new one.
    pub replace: bool,
}

impl Cut {
    /// How long it leaves of a recording `of` ms long.
    pub fn leaves(&self, of: i64) -> i64 {
        let part = (self.to.min(of) - self.from.max(0)).max(0);
        if self.keep {
            part
        } else {
            of - part
        }
    }
}

/// Trims or cuts a recording: the sound read from `src` and written again in its own format (`writer` makes the
/// format's writer; M4A and 3GP through the phone), its transcript and markers moved with the sound, named "Team
/// meeting (trimmed)" or "(cut)" as a new recording, or replacing it (the original to the bin). Gives back the new
/// recording's id and the words to show.
pub fn trim(
    rec: &mut Rec,
    phone: &dyn Phone,
    id: &str,
    src: &mut dyn Source,
    cut: Cut,
) -> Result<(String, String), String> {
    let r = rec
        .lib
        .get(id)
        .cloned()
        .ok_or_else(|| w("rec_trim_failed"))?;
    let of = i64::try_from(src.length_ms())
        .unwrap_or(0)
        .max(r.seconds * 1000);
    if cut.leaves(of) < 1000 {
        return Err(w("rec_trim_too_short"));
    }
    let format = r.kind().unwrap_or(Format::M4a);
    let spec = Spec {
        rate: src.rate(),
        channels: u16::try_from(src.channels()).unwrap_or(1),
        ..Spec::for_editing(format, u32::try_from(r.bitrate).unwrap_or(0))
    };
    let new_id = phone.new_id();
    let file = recorder::recording::file_name(&new_id, format.ext());
    let path = rec.folders.recordings.join(&file);
    let result = (|| -> Result<u64, String> {
        let mut out = crate::session::writer(phone, &path, spec)?;
        let rate = src.rate();
        let mut edit = Edit::new(
            src.channels(),
            frames_of(u64::try_from(cut.from.max(0)).unwrap_or(0), rate),
            frames_of(u64::try_from(cut.to.max(0)).unwrap_or(0), rate),
            cut.keep,
        );
        src.seek_ms(0)?;
        let mut frames = 0u64;
        while let Some(pcm) = src.next_piece()? {
            let kept = edit.push(&pcm);
            frames += kept.len() as u64 / src.channels().max(1) as u64;
            out.write(&kept).map_err(|e| e.to_string())?;
        }
        out.finish().map_err(|e| e.to_string())?;
        Ok(ms_of(frames, rate))
    })();
    let ms = match result {
        Ok(ms) => ms,
        Err(_) => {
            let _ = std::fs::remove_file(&path);
            return Err(w("rec_trim_failed"));
        }
    };
    let now = phone.now_ms();
    let mut n = r.clone();
    n.id = new_id.clone();
    n.file = file;
    n.seconds = (i64::try_from(ms).unwrap_or(0) + 500) / 1000;
    n.size = std::fs::metadata(&path)
        .map(|m| m.len() as i64)
        .unwrap_or(0);
    n.transcript = edited(&r.transcript, cut.from, cut.to, cut.keep);
    n.markers = edited_markers(&r.markers, cut.from, cut.to, cut.keep);
    n.hash.clear();
    n.sha.clear();
    n.rev = 0;
    n.base.clear();
    n.owner.clear();
    let words = if cut.replace {
        rec.lib.put(n);
        rec.delete(&[id.to_string()], now)?;
        w("rec_trim_replaced")
    } else {
        n.name = clean_name(&fill(
            if cut.keep {
                "rec_trim_name"
            } else {
                "rec_cut_name"
            },
            &[&r.name],
        ));
        n.made = now;
        rec.lib.put(n);
        w("rec_trim_saved")
    };
    rec.save(now)?;
    Ok((new_id, words))
}

/// A transcript's lines that play at `ms` (the one tinted while playing): its index.
pub fn line_at(lines: &[Line], ms: i64) -> Option<usize> {
    lines.iter().rposition(|l| l.start <= ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::MemorySource;
    use plenty_audio::wav::WavWriter;
    use plenty_audio::SoundWriter;
    use std::sync::atomic::{AtomicI64, Ordering};

    pub struct Fake {
        pub now: AtomicI64,
        pub n: AtomicI64,
    }

    impl Phone for Fake {
        fn now_ms(&self) -> i64 {
            self.now.load(Ordering::SeqCst)
        }
        fn new_id(&self) -> String {
            format!("id-{}", self.n.fetch_add(1, Ordering::SeqCst))
        }
        fn platform_writer(
            &self,
            path: &Path,
            _f: Format,
            rate: u32,
            ch: u16,
            _b: u32,
        ) -> Result<Box<dyn SoundWriter>, String> {
            Ok(Box::new(
                WavWriter::new(std::fs::File::create(path).map_err(io)?, rate, ch).map_err(io)?,
            ))
        }
        fn model(&self) -> String {
            "Pixel 9a".into()
        }
    }

    fn fake() -> Fake {
        Fake {
            now: AtomicI64::new(1_765_000_000_000),
            n: AtomicI64::new(1),
        }
    }

    fn with_one(d: &Path) -> Rec {
        let mut rec = Rec::open(d).unwrap();
        let mut r = Recording::new("a-1", "Team meeting", "a-1.wav", "wav", 10, 9, 10);
        r.transcript = vec![Line::new(1000, 2000, "One"), Line::new(6000, 7000, "Six")];
        r.markers = vec![1500, 6500];
        r.format = "wav".into();
        rec.lib.put(r);
        std::fs::write(rec.folders.recordings.join("a-1.wav"), b"sound").unwrap();
        rec.save(1).unwrap();
        rec
    }

    #[test]
    fn changes_are_kept_and_delete_goes_to_the_bin_with_undo() {
        let d = tempfile::tempdir().unwrap();
        let mut rec = with_one(d.path());
        assert!(rec.rename("a-1", "  Budget talk ", 2).unwrap());
        assert!(!rec.rename("a-1", "   ", 2).unwrap());
        rec.describe("a-1", "Who was there", 3).unwrap();
        rec.star(&["a-1".into()], true, 4).unwrap();
        rec.fix_line("a-1", 1, "Seven", 5).unwrap();
        rec.mark("a-1", 3000, 5).unwrap();
        let rec2 = Rec::open(d.path()).unwrap();
        let r = rec2.lib.get("a-1").unwrap();
        assert_eq!(
            (r.name.as_str(), r.note.as_str(), r.starred),
            ("Budget talk", "Who was there", true)
        );
        assert_eq!(r.transcript[1].text, "Seven");
        assert_eq!(r.markers, vec![1500, 3000, 6500]);
        let (bin_ids, words) = rec.delete(&["a-1".into()], 10).unwrap();
        assert_eq!(words, w("rec_moved_to_bin"));
        assert!(rec.lib.get("a-1").is_none());
        assert!(rec.folders.bin.join("a-1.wav").exists());
        assert_eq!(rec.restore(&bin_ids, 11).unwrap(), vec!["a-1".to_string()]);
        assert!(rec.sound("a-1").is_some());
        assert_eq!(rec.lib.get("a-1").unwrap().transcript.len(), 2);
        rec.fix_line("a-1", 0, "", 12).unwrap();
        assert_eq!(rec.lib.get("a-1").unwrap().transcript.len(), 1);
    }

    #[test]
    fn trimming_moves_the_transcript_and_markers_and_replacing_bins_the_original() {
        let d = tempfile::tempdir().unwrap();
        let mut rec = with_one(d.path());
        let phone = fake();
        let sound = vec![1000i16; 8000 * 10];
        let mut src = MemorySource::new(8000, 1, sound.clone());
        let keep = Cut {
            from: 5000,
            to: 8000,
            keep: true,
            replace: false,
        };
        let (id, words) = trim(&mut rec, &phone, "a-1", &mut src, keep).unwrap();
        assert_eq!(words, w("rec_trim_saved"));
        let n = rec.lib.get(&id).unwrap();
        assert_eq!(n.name, fill("rec_trim_name", &["Team meeting"]));
        assert_eq!(n.seconds, 3);
        assert_eq!(n.transcript.len(), 1);
        assert_eq!(n.transcript[0].start, 1000);
        assert_eq!(n.markers, vec![1500]);
        assert!(rec.lib.get("a-1").is_some(), "the original stays");
        let mut src = MemorySource::new(8000, 1, sound.clone());
        let cut = Cut {
            from: 0,
            to: 9500,
            keep: false,
            replace: true,
        };
        assert_eq!(
            trim(&mut rec, &phone, "a-1", &mut src, cut).unwrap_err(),
            w("rec_trim_too_short")
        );
        let mut src = MemorySource::new(8000, 1, sound);
        let cut = Cut {
            from: 2000,
            to: 4000,
            keep: false,
            replace: true,
        };
        let (id, words) = trim(&mut rec, &phone, "a-1", &mut src, cut).unwrap();
        assert_eq!(words, w("rec_trim_replaced"));
        assert!(rec.lib.get("a-1").is_none());
        assert_eq!(rec.bin.entries.len(), 1);
        let n = rec.lib.get(&id).unwrap();
        assert_eq!((n.name.as_str(), n.seconds), ("Team meeting", 8));
        assert_eq!(n.markers, vec![1500, 4500]);
        assert_eq!(line_at(&n.transcript, 4600), Some(1));
        assert_eq!(line_at(&n.transcript, 500), None);
    }

    #[test]
    fn a_recording_cut_short_comes_back() {
        let d = tempfile::tempdir().unwrap();
        let mut rec = Rec::open(d.path()).unwrap();
        let p = rec.folders.recordings.join("rec-1.wav");
        let mut wr = WavWriter::new(std::fs::File::create(&p).unwrap(), 8000, 1).unwrap();
        wr.write(&vec![5i16; 8000 * 3]).unwrap();
        drop(wr); // never finished: the header says nothing
        std::fs::write(rec.folders.recordings.join("stray.tmp"), b"x").unwrap();
        let phone = fake();
        phone.now.store(i64::MAX / 2, Ordering::SeqCst);
        let names = rec
            .tidy(&phone, &|p| {
                plenty_audio::decode::info(p)
                    .ok()
                    .map(|i| (i.ms / 1000) as i64)
            })
            .unwrap();
        assert_eq!(names, vec![format!("{} 1", w("rec_recovered"))]);
        assert_eq!(rec.lib.all()[0].seconds, 3);
        assert!(!rec.folders.recordings.join("stray.tmp").exists());
    }
}
