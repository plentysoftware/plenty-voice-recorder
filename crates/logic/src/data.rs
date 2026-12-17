//! Your data (handover §7.5): the app's own zip both ways at any size (written and read a file at a time, never held
//! whole: a library of long WAVs can be gigabytes), recordings as sound files to a folder (all of them, or the ones
//! picked: S6) and added from one, Space used on this phone, the settings as a readable file, and the backup (the
//! same zip, locked with the backup password as it's written).

use std::io::{Read, Seek, Write};
use std::path::Path;

use jiff::tz::TimeZone;
use recorder::export::{self, BinPart, Contents};
use recorder::json::Obj;
use recorder::recording::Recording;
use recorder::words::{count, fill, w};
use serde_json::Value;
use zip::ZipArchive;

use crate::bin::{Bin, KEEP_MS};
use crate::state::Rec;
use crate::Phone;

/// The recordings that go in an export: all of them (`ids` None) or the ones picked, with their sound here.
fn chosen<'a>(rec: &'a Rec, ids: Option<&[String]>) -> Vec<&'a Recording> {
    rec.lib
        .all()
        .into_iter()
        .filter(|r| ids.is_none_or(|ids| ids.contains(&r.id)))
        .filter(|r| rec.sound(&r.id).is_some())
        .collect()
}

/// Writes the app's zip (`plenty-voice-recorder-…zip`: `recordings/<id>.<ext>` and `recordings.json`) of all
/// recordings or the ones picked; a copy leaves out the place. Gives back how many went in.
pub fn export<W: Write + Seek>(
    rec: &Rec,
    out: W,
    ids: Option<&[String]>,
    copy: bool,
) -> Result<usize, String> {
    let list = chosen(rec, ids);
    export::pack(out, &list, copy, |r| open_sound(rec, r)).map_err(|_| w("plenty_move_failed"))
}

fn open_sound(rec: &Rec, r: &Recording) -> Option<Box<dyn Read>> {
    let p = rec.sound(&r.id)?;
    let f = std::fs::File::open(p).ok()?;
    Some(Box::new(f) as Box<dyn Read>)
}

/// The zip's file name now.
pub fn export_name(now: i64, tz: &TimeZone) -> String {
    export::file_name_for(now, tz)
}

/// Bytes the recordings' sound files take (for "4 recordings, 120 MB").
pub fn recordings_bytes(rec: &Rec) -> u64 {
    rec.lib
        .all()
        .iter()
        .filter_map(|r| rec.sound(&r.id))
        .filter_map(|p| std::fs::metadata(p).ok())
        .map(|m| m.len())
        .sum()
}

/// "4 recordings, 120 MB".
pub fn recordings_line(rec: &Rec) -> String {
    format!(
        "{}, {}",
        count("rec_recordings", rec.lib.all().len() as i64),
        size_words(recordings_bytes(rec))
    )
}

/// A size in words: "120 MB", "1.2 GB", "800 KB".
pub fn size_words(bytes: u64) -> String {
    const MB: u64 = 1_000_000;
    if bytes >= 1000 * MB {
        format!("{:.1} GB", bytes as f64 / 1e9)
    } else if bytes >= MB {
        format!("{} MB", (bytes + MB / 2) / MB)
    } else {
        format!("{} KB", bytes.div_ceil(1000))
    }
}

/// Reads one of the app's zips (any size) and adds what isn't here yet: "Added 3 recordings." `seconds_of` reads a
/// sound's length when the details lack it.
pub fn import<R: Read + Seek>(
    rec: &mut Rec,
    phone: &dyn Phone,
    file: R,
    seconds_of: &dyn Fn(&Path) -> Option<i64>,
) -> Result<String, String> {
    let mut z = ZipArchive::new(file).map_err(|_| export::not_ours())?;
    let Contents { copy, items } = export::contents(&mut z)?;
    let now = phone.now_ms();
    let mut added = 0;
    for (o, audio) in items {
        // one waiting in this phone's bin stays there
        if !copy && rec.bin.holds(&recorder::json::text(&o, "id")) {
            continue;
        }
        let tmp = rec
            .folders
            .recordings
            .join(format!("import-{}.tmp", phone.new_id()));
        let size = {
            let Ok(mut entry) = z.by_name(&audio) else {
                continue;
            };
            let Ok(mut out) = std::fs::File::create(&tmp) else {
                continue;
            };
            match std::io::copy(&mut entry, &mut out) {
                Ok(n) => n,
                Err(_) => {
                    let _ = std::fs::remove_file(&tmp);
                    continue;
                }
            }
        };
        let secs = seconds_of(&tmp);
        match export::to_add(&rec.lib, &o, copy, &phone.new_id(), secs, now, size as i64) {
            Some(r) => match rec.folders.sound(&r.file) {
                Some(dest) if std::fs::rename(&tmp, &dest).is_ok() => {
                    rec.lib.put(r);
                    added += 1;
                }
                _ => {
                    let _ = std::fs::remove_file(&tmp);
                }
            },
            None => {
                let _ = std::fs::remove_file(&tmp);
            }
        }
    }
    bin_back(rec, &mut z, now);
    rec.save(now)?;
    Ok(export::added_words(added))
}

/// Puts a backup's bin entries back in the bin, each with its sound and the time it was deleted, leaving out ones
/// already here (in the bin or among the recordings) and ones that have waited 30 days. A binned recording never
/// comes back as a recording. Gives back how many went in.
fn bin_back<R: Read + Seek>(rec: &mut Rec, z: &mut ZipArchive<R>, now: i64) -> usize {
    let text = {
        let Ok(f) = z.by_name(export::BIN_LIST) else {
            return 0;
        };
        let mut s = String::new();
        if f.take(export::MAX_LIST + 1).read_to_string(&mut s).is_err() {
            return 0;
        }
        s
    };
    let Ok(entries) = plenty_store::takeover::read_bin(&text) else {
        return 0;
    };
    let mut added = 0;
    for e in entries {
        let Some(id) = Bin::recording_of(&e) else {
            continue;
        };
        if e.kind != recorder::recording::BIN_KIND
            || now - e.at >= KEEP_MS
            || rec.bin.entries.iter().any(|x| x.id == e.id)
            || rec.bin.holds(&id)
            || rec.lib.get(&id).is_some()
        {
            continue;
        }
        if let Some(f) = Bin::sound_of(&e) {
            let tmp = rec.folders.bin.join(format!("{f}.tmp"));
            let copied = z
                .by_name(&format!("{}{f}", export::BIN_SOUNDS))
                .ok()
                .and_then(|mut entry| {
                    let mut out = std::fs::File::create(&tmp).ok()?;
                    std::io::copy(&mut entry, &mut out).ok()
                });
            if copied.is_none() || std::fs::rename(&tmp, rec.folders.bin.join(&f)).is_err() {
                let _ = std::fs::remove_file(&tmp);
            }
        }
        rec.bin.entries.push(e);
        added += 1;
    }
    rec.bin.entries.sort_by_key(|e| std::cmp::Reverse(e.at));
    added
}

/// A folder the person picked, to write into (the shell's document tree).
pub trait FolderOut {
    /// Makes a file in the folder (a sub-folder `dir` first, made once) and gives back something to write it with.
    fn create(&self, dir: &str, name: &str, mime: &str) -> std::io::Result<Box<dyn Write>>;
}

/// A folder the person picked, to read from.
pub trait FolderIn {
    /// Its files: (name, bytes, last changed ms).
    fn list(&self) -> Vec<(String, u64, i64)>;
    /// Opens one.
    fn open(&self, name: &str) -> std::io::Result<Box<dyn Read>>;
}

/// Saves recordings to a folder as ordinary sound files with a `recordings.json` beside them (names, descriptions,
/// transcripts, markers, stars), in a new sub-folder "Voice recordings 2026-12-15 0930": all of yours, or the ones
/// picked (S6). Gives back the words ("Saved 3 recordings.").
pub fn save_to_folder(
    rec: &Rec,
    folder: &dyn FolderOut,
    ids: Option<&[String]>,
    not_here: usize,
    now: i64,
    tz: &TimeZone,
) -> Result<String, String> {
    let list: Vec<&Recording> = chosen(rec, ids)
        .into_iter()
        .filter(|r| ids.is_some() || !r.theirs())
        .collect();
    let dir = export::folder_name(now, tz);
    let names = export::folder_file_names(&list, tz);
    let mut entries = Vec::new();
    for (r, name) in list.iter().zip(&names) {
        let Some(path) = rec.sound(&r.id) else {
            continue;
        };
        let mime = r.kind().unwrap_or(recorder::format::Format::M4a).mime();
        let mut out = folder
            .create(&dir, name, mime)
            .map_err(|_| w("rec_folder_cant"))?;
        let mut f = std::fs::File::open(path).map_err(|_| w("rec_folder_cant"))?;
        std::io::copy(&mut f, &mut out).map_err(|_| w("rec_folder_cant"))?;
        out.flush().map_err(|_| w("rec_folder_cant"))?;
        entries.push(export::entry(r, name, false));
    }
    let n = entries.len();
    let text = export::list_text(entries, false);
    let mut out = folder
        .create(&dir, export::LIST, "application/json")
        .map_err(|_| w("rec_folder_cant"))?;
    out.write_all(text.as_bytes())
        .map_err(|_| w("rec_folder_cant"))?;
    out.flush().map_err(|_| w("rec_folder_cant"))?;
    let saved = count("rec_saved_to_folder", n as i64);
    Ok(if not_here > 0 {
        fill("rec_folder_saved_some", &[&saved, &not_here.to_string()])
    } else {
        saved
    })
}

/// Adds recordings from a folder: with its `recordings.json` (names, descriptions, transcripts, markers, stars), or
/// any sound files by their names; ones already here are left out. Gives back the words ("Added 3 recordings.").
pub fn add_from_folder(
    rec: &mut Rec,
    phone: &dyn Phone,
    folder: &dyn FolderIn,
    seconds_of: &dyn Fn(&Path) -> Option<i64>,
) -> Result<String, String> {
    let files = folder.list();
    let details: Vec<(String, Obj)> = match files.iter().find(|(n, _, _)| n == export::LIST) {
        Some(_) => {
            let mut text = String::new();
            folder
                .open(export::LIST)
                .and_then(|f| f.take(export::MAX_LIST + 1).read_to_string(&mut text))
                .map_err(|_| w("rec_folder_cant"))?;
            export::folder_details(&text)
        }
        None => Vec::new(),
    };
    let now = phone.now_ms();
    let mut added = 0;
    for (name, size, modified) in &files {
        if name == export::LIST {
            continue;
        }
        let o = match details.iter().find(|(a, _)| a == name) {
            Some((_, o)) => o.clone(),
            None => match export::details_for_file(name, *modified) {
                Some(o) => o,
                None => continue,
            },
        };
        let tmp = rec
            .folders
            .recordings
            .join(format!("add-{}.tmp", phone.new_id()));
        let copied = folder.open(name).and_then(|mut f| {
            std::fs::File::create(&tmp).and_then(|mut out| std::io::copy(&mut f, &mut out))
        });
        if copied.is_err() {
            let _ = std::fs::remove_file(&tmp);
            continue;
        }
        let secs = seconds_of(&tmp);
        match export::to_add(
            &rec.lib,
            &o,
            false,
            &phone.new_id(),
            secs,
            *modified,
            *size as i64,
        ) {
            Some(r) => match rec.folders.sound(&r.file) {
                Some(dest) if std::fs::rename(&tmp, &dest).is_ok() => {
                    rec.lib.put(r);
                    added += 1;
                }
                _ => {
                    let _ = std::fs::remove_file(&tmp);
                }
            },
            None => {
                let _ = std::fs::remove_file(&tmp);
            }
        }
    }
    rec.save(now)?;
    Ok(export::added_words(added))
}

fn folder_bytes(dir: &Path) -> u64 {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| e.metadata().ok())
                .filter(|m| m.is_file())
                .map(|m| m.len())
                .sum()
        })
        .unwrap_or(0)
}

/// Space used on this phone: (row's word key, bytes) for Recordings, Recycle bin, Transcription models, Waiting to be
/// transcribed and Waveforms.
pub fn space(rec: &Rec) -> Vec<(&'static str, u64)> {
    vec![
        (
            "rec_space_recordings",
            folder_bytes(&rec.folders.recordings),
        ),
        ("rec_space_bin", folder_bytes(&rec.folders.bin)),
        (
            "rec_space_models",
            folder_bytes(&crate::models::dir(&rec.files)),
        ),
        (
            "rec_space_waiting",
            folder_bytes(&rec.files.join(plenty_transcribe::queue::DIR)),
        ),
        (
            "rec_space_waveforms",
            folder_bytes(&rec.files.join(recorder::takeover::PEAKS_DIR)),
        ),
    ]
}

/// The settings as a readable file (without this phone's own model).
pub fn settings_file(rec: &Rec) -> String {
    serde_json::to_string_pretty(&Value::Object(recorder::settings::for_file(&rec.settings)))
        .unwrap_or_default()
}

/// Settings from a file: known keys with allowed values only; "Save where each recording was made" can be turned off
/// by a file, never on.
pub fn settings_from_file(rec: &mut Rec, text: &str) -> Result<(), String> {
    let o = recorder::json::object(text).ok_or_else(|| w("plenty_move_failed"))?;
    rec.settings = recorder::settings::merged(&rec.settings, &o, true);
    rec.save_settings()
}

/// Reset all settings (recordings and models are left alone).
pub fn reset_settings(rec: &mut Rec) -> Result<(), String> {
    let model = rec.settings.get("model").cloned();
    rec.settings = recorder::settings::defaults();
    if let Some(m) = model {
        rec.settings.insert("model".into(), m);
    }
    rec.save_settings()
}

/// A backup: the whole zip (the recycle bin too: its entries and their sounds, which an older build passes over)
/// written to `tmp` (in the cache), for the shell to lock with the backup password as it
/// copies it into the backup folder (Plenty Core's `schedule::lock`). Gives back its size.
pub fn backup_to(rec: &Rec, tmp: &Path) -> Result<u64, String> {
    let f = std::fs::File::create(tmp).map_err(|_| w("plenty_move_failed"))?;
    let bin = BinPart {
        list: rec.bin.to_json().to_string(),
        files: rec.bin.entries.iter().filter_map(Bin::sound_of).collect(),
    };
    export::pack_with_bin(
        f,
        &chosen(rec, None),
        false,
        |r| open_sound(rec, r),
        Some(&bin),
        |name| {
            let f = std::fs::File::open(rec.folders.bin.join(name)).ok()?;
            Some(Box::new(f) as Box<dyn Read>)
        },
    )
    .map_err(|_| w("plenty_move_failed"))?;
    std::fs::metadata(tmp)
        .map(|m| m.len())
        .map_err(|_| w("plenty_move_failed"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicI64, Ordering};

    struct P(AtomicI64);
    impl Phone for P {
        fn now_ms(&self) -> i64 {
            1_765_000_000_000
        }
        fn new_id(&self) -> String {
            format!("n-{}", self.0.fetch_add(1, Ordering::SeqCst))
        }
        fn platform_writer(
            &self,
            _p: &Path,
            _f: recorder::format::Format,
            _r: u32,
            _c: u16,
            _b: u32,
        ) -> Result<Box<dyn plenty_audio::SoundWriter>, String> {
            Err("no".into())
        }
        fn model(&self) -> String {
            String::new()
        }
    }

    fn two(d: &Path) -> Rec {
        let mut rec = Rec::open(d).unwrap();
        for (id, name) in [("a-1", "Team meeting"), ("b-2", "Idea")] {
            let mut r = Recording::new(
                id,
                name,
                &format!("{id}.m4a"),
                "m4a",
                3,
                1_765_000_000_000,
                5,
            );
            r.place = "1,2".into();
            r.markers = vec![100];
            rec.lib.put(r);
            std::fs::write(
                rec.folders.recordings.join(format!("{id}.m4a")),
                name.as_bytes(),
            )
            .unwrap();
        }
        rec.save(1).unwrap();
        rec
    }

    #[test]
    fn the_zip_goes_out_and_comes_back_in_on_another_phone() {
        let d1 = tempfile::tempdir().unwrap();
        let rec = two(d1.path());
        let zip = d1.path().join("out.zip");
        assert_eq!(
            export(&rec, std::fs::File::create(&zip).unwrap(), None, false).unwrap(),
            2
        );
        let d2 = tempfile::tempdir().unwrap();
        let mut other = Rec::open(d2.path()).unwrap();
        let phone = P(AtomicI64::new(1));
        let said = import(
            &mut other,
            &phone,
            std::fs::File::open(&zip).unwrap(),
            &|_| None,
        )
        .unwrap();
        assert_eq!(said, export::added_words(2));
        assert_eq!(
            std::fs::read(other.sound("a-1").unwrap()).unwrap(),
            b"Team meeting"
        );
        assert_eq!(other.lib.get("a-1").unwrap().place, "1.00000,2.00000");
        // again: nothing new
        let said = import(
            &mut other,
            &phone,
            std::fs::File::open(&zip).unwrap(),
            &|_| None,
        )
        .unwrap();
        assert_eq!(said, export::added_words(0));
        // a copy of one: no place, a new id
        let copy = d1.path().join("copy.zip");
        export(
            &rec,
            std::fs::File::create(&copy).unwrap(),
            Some(&["b-2".into()]),
            true,
        )
        .unwrap();
        let d3 = tempfile::tempdir().unwrap();
        let mut third = Rec::open(d3.path()).unwrap();
        import(
            &mut third,
            &phone,
            std::fs::File::open(&copy).unwrap(),
            &|_| None,
        )
        .unwrap();
        let all = third.lib.all();
        assert_eq!(all.len(), 1);
        assert_ne!(all[0].id, "b-2");
        assert_eq!(all[0].place, "");
        let mut not = std::io::Cursor::new(b"not a zip".to_vec());
        assert_eq!(
            import(&mut third, &phone, &mut not, &|_| None).unwrap_err(),
            export::not_ours()
        );
        assert!(recordings_line(&rec).starts_with(&count("rec_recordings", 2)));
    }

    #[derive(Clone, Default)]
    struct Dir(Rc<RefCell<BTreeMap<String, Vec<u8>>>>);
    struct Into(Dir, String);
    impl Write for Into {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0
                 .0
                .borrow_mut()
                .entry(self.1.clone())
                .or_default()
                .extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl FolderOut for Dir {
        fn create(&self, _dir: &str, name: &str, _m: &str) -> std::io::Result<Box<dyn Write>> {
            self.0.borrow_mut().insert(name.into(), Vec::new());
            Ok(Box::new(Into(self.clone(), name.into())))
        }
    }
    impl FolderIn for Dir {
        fn list(&self) -> Vec<(String, u64, i64)> {
            self.0
                .borrow()
                .iter()
                .map(|(n, b)| (n.clone(), b.len() as u64, 1_765_000_000_000))
                .collect()
        }
        fn open(&self, name: &str) -> std::io::Result<Box<dyn Read>> {
            let b = self.0.borrow().get(name).cloned().unwrap_or_default();
            Ok(Box::new(std::io::Cursor::new(b)))
        }
    }

    #[test]
    fn a_folder_of_sound_files_both_ways() {
        let d1 = tempfile::tempdir().unwrap();
        let rec = two(d1.path());
        let dir = Dir::default();
        let tz = TimeZone::UTC;
        let said = save_to_folder(&rec, &dir, Some(&["a-1".into()]), 0, 1, &tz).unwrap();
        assert_eq!(said, count("rec_saved_to_folder", 1));
        assert_eq!(dir.0.borrow().len(), 2, "the sound and recordings.json");
        dir.0
            .borrow_mut()
            .insert("Voice memo.mp3".into(), b"mp3".to_vec());
        let d2 = tempfile::tempdir().unwrap();
        let mut other = Rec::open(d2.path()).unwrap();
        let phone = P(AtomicI64::new(1));
        let said = add_from_folder(&mut other, &phone, &dir, &|_| Some(4)).unwrap();
        assert_eq!(said, export::added_words(2));
        let names: Vec<String> = other.lib.all().iter().map(|r| r.name.clone()).collect();
        assert!(names.contains(&"Team meeting".to_string()));
        assert!(names.contains(&"Voice memo".to_string()));
        assert_eq!(other.lib.get("a-1").unwrap().markers, vec![100]);
    }

    #[test]
    fn settings_file_space_and_backup() {
        let d = tempfile::tempdir().unwrap();
        let mut rec = two(d.path());
        rec.set("location", true.into()).unwrap();
        rec.set("model", "english-39".into()).unwrap();
        let text = settings_file(&rec);
        assert!(
            !text.contains("english-39"),
            "the model is this phone's own"
        );
        settings_from_file(&mut rec, r#"{"location": false, "format": "flac"}"#).unwrap();
        assert_eq!(rec.settings["location"], false);
        assert_eq!(rec.settings["format"], "flac");
        settings_from_file(&mut rec, r#"{"location": true}"#).unwrap();
        assert_eq!(rec.settings["location"], false, "a file can't turn it on");
        reset_settings(&mut rec).unwrap();
        assert_eq!(rec.settings["format"], "m4a");
        assert_eq!(rec.settings["model"], "english-39");
        let s = space(&rec);
        assert_eq!(s[0], ("rec_space_recordings", 16));
        let tmp = d.path().join("backup.zip");
        assert!(backup_to(&rec, &tmp).unwrap() > 16);
        assert_eq!(size_words(1_500_000_000), "1.5 GB");
        assert_eq!(size_words(120_400_000), "120 MB");
        assert_eq!(size_words(1), "1 KB");
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let now = 1_765_000_000_000;
        let d1 = tempfile::tempdir().unwrap();
        let mut rec = two(d1.path());
        let (binned, _) = rec.delete(&["b-2".into()], now - 1000).unwrap();
        assert_eq!(binned.len(), 1);
        // one that has waited 30 days doesn't come back
        let mut old = rec.bin.entries[0].clone();
        old.id = "bin-old".into();
        old.data = old.data.replace("b-2", "c-3");
        old.at = now - KEEP_MS;
        rec.bin.entries.push(old);
        let tmp = d1.path().join("backup.zip");
        backup_to(&rec, &tmp).unwrap();
        let d2 = tempfile::tempdir().unwrap();
        let mut other = Rec::open(d2.path()).unwrap();
        let phone = P(AtomicI64::new(1));
        import(
            &mut other,
            &phone,
            std::fs::File::open(&tmp).unwrap(),
            &|_| None,
        )
        .unwrap();
        assert!(other.lib.get("a-1").is_some(), "the live one is live");
        assert!(other.lib.get("b-2").is_none(), "the binned one isn't");
        drop(other);
        let mut other = Rec::open(d2.path()).unwrap();
        assert_eq!(other.bin.entries.len(), 1, "it's back in the bin");
        assert_eq!(other.bin.entries[0].id, binned[0]);
        assert_eq!(other.bin.entries[0].at, now - 1000, "with the same time");
        assert_eq!(
            std::fs::read(other.folders.bin.join("b-2.m4a")).unwrap(),
            b"Idea",
            "and its sound"
        );
        // again: nothing new
        import(
            &mut other,
            &phone,
            std::fs::File::open(&tmp).unwrap(),
            &|_| None,
        )
        .unwrap();
        assert_eq!(other.bin.entries.len(), 1);
        assert_eq!(other.lib.all().len(), 1);
        // and it comes back from the bin with its sound
        assert_eq!(
            other.restore(&binned, now).unwrap(),
            vec!["b-2".to_string()]
        );
        assert_eq!(std::fs::read(other.sound("b-2").unwrap()).unwrap(), b"Idea");
    }
}
