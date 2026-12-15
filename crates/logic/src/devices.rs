//! Sync with another device and through a folder (0.20.3's `RecPhoneSync`), through Plenty Core's runner
//! (`plenty_sync::phone`): your own recordings (not this phone only, not someone else's) with their descriptions,
//! transcripts, markers and place (paired devices are your own), each under the same id it has on every device and
//! on Plenty Connect, and its sound at full quality as a file named by its SHA-256 (any size: big ones come in
//! pieces over as many rounds as it takes). A Kotlin 0.20.3 phone and this one pair both ways.

use std::io::Read;
use std::sync::{Mutex, MutexGuard};

use plenty_sync::phone::core::{FileRef, Records, Store as SyncStore};
use recorder::library::Library;
use recorder::sync::{self as rules, COLLECTION};
use serde_json::{Map, Value};

use crate::state::Rec;

/// The app's key, as other devices know it.
pub const APP: &str = "recorder";

/// Voice Recorder's records for the runner.
pub struct RecordsForDevices<'a> {
    rec: &'a Mutex<Rec>,
    now: i64,
    new_id: Box<dyn Fn() -> String + Send + Sync + 'a>,
    changed: Mutex<bool>,
    /// Recordings deleted by another device (the player and transcription stop for them).
    pub deleted: Mutex<Vec<String>>,
}

fn sha_of(rec: &mut Rec, id: &str) -> Option<String> {
    let r = rec.lib.get(id)?;
    let known = Library::known_sha(r);
    if !known.is_empty() {
        return Some(known);
    }
    let path = rec.folders.sound(&r.file).filter(|p| p.exists())?;
    let file = r.file.clone();
    let sha = plenty_sync::files::sha256_file(&path).ok()?;
    rec.lib.set_sha(id, &file, &sha);
    Some(sha)
}

impl<'a> RecordsForDevices<'a> {
    /// The records now; `new_id` names a recording that arrives with no usable id.
    pub fn new(
        rec: &'a Mutex<Rec>,
        now: i64,
        new_id: impl Fn() -> String + Send + Sync + 'a,
    ) -> RecordsForDevices<'a> {
        RecordsForDevices {
            rec,
            now,
            new_id: Box::new(new_id),
            changed: Mutex::new(false),
            deleted: Mutex::new(Vec::new()),
        }
    }

    fn r(&self) -> MutexGuard<'_, Rec> {
        self.rec.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn mark(&self) {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner()) = true;
    }

    /// Whether anything changed here.
    pub fn did_change(&self) -> bool {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl SyncStore for RecordsForDevices<'_> {
    fn records(&self, collection: &str) -> Result<Records, String> {
        if collection != COLLECTION {
            return Ok(Vec::new());
        }
        let mut rec = self.r();
        let ids: Vec<String> = rec
            .lib
            .all()
            .into_iter()
            .filter(|r| rules::mine(r))
            .map(|r| r.id.clone())
            .collect();
        let mut out = Vec::new();
        for id in ids {
            let Some(sha) = sha_of(&mut rec, &id) else {
                continue;
            };
            if let Some(o) = rec.lib.get(&id).and_then(|r| rules::phone_data(r, &sha)) {
                out.push((id, o));
            }
        }
        let _ = rec.save(self.now);
        Ok(out)
    }

    fn include(&self, _c: &str, local: &str, _data: &Map<String, Value>) -> bool {
        self.r().lib.get(local).is_some_and(rules::mine)
    }

    fn shared_id_of(&self, _c: &str, local: &str, _data: &Map<String, Value>) -> Option<String> {
        Some(local.to_string())
    }

    fn write(
        &self,
        collection: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        if collection != COLLECTION {
            return Ok(None);
        }
        let new_id = (self.new_id)();
        let mut rec = self.r();
        let Some((id, jobs)) = rec.lib.from_phone(local, data, &new_id, self.now) else {
            return Ok(None);
        };
        rec.folders.apply(&jobs);
        // its sound may be here already (the same SHA-256 under another recording)
        let sha = recorder::recording::safe_hash(&recorder::json::text(data, "file"));
        if let Some(src) = rec.lib.file_with_sha(&sha).map(str::to_string) {
            place_sound(&mut rec, &sha, &src);
        }
        rec.save(self.now)?;
        self.mark();
        Ok(Some(id))
    }

    fn delete(&self, collection: &str, local: &str) -> Result<(), String> {
        if collection != COLLECTION {
            return Ok(());
        }
        let mut rec = self.r();
        if !rec.lib.get(local).is_some_and(rules::mine) {
            return Ok(());
        }
        rec.delete(&[local.to_string()], self.now)?;
        self.deleted
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(local.to_string());
        self.mark();
        Ok(())
    }

    fn files(&self, _c: &str, data: &Map<String, Value>) -> Vec<FileRef> {
        rules::file_of(data)
            .map(|(hash, size, mime)| {
                vec![FileRef {
                    hash,
                    size,
                    name: mime.to_string(),
                }]
            })
            .unwrap_or_default()
    }

    fn open_file(&self, _c: &str, file: &FileRef) -> Option<Box<dyn Read>> {
        let rec = self.r();
        let name = rec.lib.file_with_sha(&file.hash)?.to_string();
        let path = rec.folders.sound(&name)?;
        let f = std::fs::File::open(path).ok()?;
        Some(Box::new(f))
    }

    fn save_file(&self, _c: &str, file: &FileRef, path: &std::path::Path) -> bool {
        let mut rec = self.r();
        let waiting = rec.lib.waiting_for(&file.hash);
        if waiting.is_empty() {
            return false;
        }
        let size = std::fs::metadata(path).map(|m| m.len() as i64).unwrap_or(0);
        let mut first: Option<String> = None;
        for (id, name) in waiting {
            let Some(dest) = rec.folders.sound(&name) else {
                continue;
            };
            let ok = match &first {
                None => std::fs::rename(path, &dest)
                    .or_else(|_| std::fs::copy(path, &dest).map(|_| ()))
                    .is_ok(),
                Some(f) => rec
                    .folders
                    .sound(f)
                    .is_some_and(|src| std::fs::copy(src, &dest).is_ok()),
            };
            if ok {
                rec.lib.sound_placed(&id, &name, size);
                rec.lib.set_sha(&id, &name, &file.hash);
                first.get_or_insert(name);
            }
        }
        let _ = rec.save(self.now);
        self.mark();
        first.is_some()
    }
}

/// Voice Recorder's side of one sync with your other devices and the folder (Plenty Core's runner), away from the
/// screen. Gives back what the runner did and the recordings another device deleted.
#[allow(clippy::too_many_arguments)]
pub fn run<'f>(
    rec: &Mutex<Rec>,
    now: i64,
    new_id: &(dyn Fn() -> String + Send + Sync),
    keep: &plenty_sync::phone::keep::Keep,
    nearby: &dyn plenty_sync::phone::runner::Nearby,
    open_folder: &dyn Fn(&str) -> Option<Box<dyn plenty_sync::phone::folder::Folder + 'f>>,
    backup_password: &dyn Fn() -> Option<String>,
    name: &str,
    listen_ms: i64,
    manual: bool,
) -> (plenty_sync::phone::runner::Ran, bool, Vec<String>) {
    use plenty_sync::phone::runner::{self, App};
    let store = RecordsForDevices::new(rec, now, new_id);
    let app = App {
        app: APP,
        name,
        collections: vec![COLLECTION.to_string()],
        store: &store,
        phone: true,
        folder: true,
        files: true,
    };
    let clock = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| i64::try_from(d.as_millis()).unwrap_or(now))
            .unwrap_or(now)
    };
    let ran = runner::run(
        keep,
        &app,
        nearby,
        open_folder,
        backup_password,
        listen_ms,
        manual,
        &clock,
    );
    let changed = ran.changed > 0 || store.did_change();
    let deleted = std::mem::take(&mut *store.deleted.lock().unwrap_or_else(|e| e.into_inner()));
    (ran, changed, deleted)
}

/// A sound that's here under one recording, copied for the others waiting for it.
fn place_sound(rec: &mut Rec, sha: &str, src: &str) {
    let Some(from) = rec.folders.sound(src) else {
        return;
    };
    for (id, name) in rec.lib.waiting_for(sha) {
        let Some(dest) = rec.folders.sound(&name) else {
            continue;
        };
        if std::fs::copy(&from, &dest).is_ok() {
            let size = std::fs::metadata(&dest)
                .map(|m| m.len() as i64)
                .unwrap_or(0);
            rec.lib.sound_placed(&id, &name, size);
            rec.lib.set_sha(&id, &name, sha);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use recorder::recording::Recording;

    #[test]
    fn mine_go_with_their_sound_by_sha_and_arrive_on_the_other_device() {
        let d1 = tempfile::tempdir().unwrap();
        let d2 = tempfile::tempdir().unwrap();
        let mut a = Rec::open(d1.path()).unwrap();
        let mut r = Recording::new("a-1", "Talk", "a-1.flac", "flac", 3, 9, 5);
        r.transcript = vec![recorder::transcript::Line::new(0, 900, "Hi")];
        r.place = "1.5,2.5".into();
        a.lib.put(r);
        let mut theirs = Recording::new("t-1", "Sam's", "t-1.m4a", "m4a", 3, 9, 5);
        theirs.owner = "sam".into();
        a.lib.put(theirs);
        std::fs::write(a.folders.recordings.join("a-1.flac"), b"flac!").unwrap();
        let a = Mutex::new(a);
        let b = Mutex::new(Rec::open(d2.path()).unwrap());
        let from = RecordsForDevices::new(&a, 1, || "x".into());
        let to = RecordsForDevices::new(&b, 2, || "y".into());
        let list = from.records(COLLECTION).unwrap();
        assert_eq!(list.len(), 1, "someone else's doesn't go");
        let (id, data) = &list[0];
        assert_eq!(data["place"], "1.5,2.5", "your own devices get the place");
        let files = from.files(COLLECTION, data);
        assert_eq!(files[0].name, "audio/flac");
        assert_eq!(
            to.write(COLLECTION, None, data).unwrap().as_deref(),
            Some("a-1")
        );
        assert!(
            b.lock().unwrap().sound(id).is_none(),
            "its sound comes after it"
        );
        let mut sound = Vec::new();
        from.open_file(COLLECTION, &files[0])
            .unwrap()
            .read_to_end(&mut sound)
            .unwrap();
        let tmp = d2.path().join("arrived");
        std::fs::write(&tmp, &sound).unwrap();
        assert!(to.save_file(COLLECTION, &files[0], &tmp));
        let got = b.lock().unwrap();
        let r = got.lib.get("a-1").unwrap();
        assert_eq!(r.transcript[0].text, "Hi");
        assert_eq!(std::fs::read(got.sound("a-1").unwrap()).unwrap(), b"flac!");
        drop(got);
        to.delete(COLLECTION, "a-1").unwrap();
        assert!(b.lock().unwrap().lib.get("a-1").is_none());
        assert_eq!(
            b.lock().unwrap().bin.entries.len(),
            1,
            "to the bin, as deleting it here"
        );
        assert!(to.did_change());
    }
}
