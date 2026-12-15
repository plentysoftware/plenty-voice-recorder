//! Your recordings as a list, with 0.20.3's rules for every change (its `RecStore`), but no files touched: each
//! change that moves or deletes a sound file hands back [`FileJob`]s for the logic to do. The list file
//! (`files/recordings.json`) is read and written here in 0.20.3's shape, so the takeover reads today's file as it
//! is and a file written by 0.21.0 still opens in 0.20.3.

use serde_json::{json, Value};

use crate::format::Format;
use crate::json::{self, Obj};
use crate::recording::{self, file_name, safe_ext, safe_file_name, safe_hash, Recording};
use crate::transcript::{self, Line};

/// The list file's name in the app's `files` folder.
pub const LIST_FILE: &str = "recordings.json";
/// The recordings folder (in `files`).
pub const DIR: &str = "recordings";
/// The recycle bin's sound files (in `files`).
pub const BIN_DIR: &str = "bin-audio";
/// The most a list file may be before it isn't one (a library of thousands with long transcripts fits easily).
pub const MAX_LIST: usize = 256 * 1024 * 1024;

/// Something to do to a sound file after a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileJob {
    /// Delete this file in the recordings folder.
    Delete(String),
    /// Move this file from the recordings folder into the bin's folder, under the second name.
    ToBin(String, String),
    /// Move this file from the bin's folder back into the recordings folder, under the second name.
    FromBin(String, String),
}

/// What goes into the recycle bin for a deleted recording (Plenty Core's bin entry).
#[derive(Debug, Clone, PartialEq)]
pub struct BinItem {
    /// The bin's kind ([`recording::BIN_KIND`]).
    pub kind: &'static str,
    /// The recording's name.
    pub name: String,
    /// Its line in the bin (its length, "3:15").
    pub line: String,
    /// Its details with `id` and `binFile` (0.20.3's entry data, as text).
    pub data: String,
}

/// The list of recordings.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Library {
    items: Vec<Recording>,
}

fn file_kept(r: &Recording) -> Option<&str> {
    if safe_file_name(&r.file) {
        Some(r.file.as_str())
    } else {
        None
    }
}

impl Library {
    /// An empty list.
    pub fn new() -> Library {
        Library::default()
    }

    /// Every recording, deleted ones (waiting to tell the server) too, in the order they were added.
    pub fn raw(&self) -> &[Recording] {
        &self.items
    }

    /// The recordings to show: not deleted, newest first.
    pub fn all(&self) -> Vec<&Recording> {
        let mut v: Vec<&Recording> = self.items.iter().filter(|r| !r.deleted).collect();
        v.sort_by_key(|r| std::cmp::Reverse(r.made));
        v
    }

    /// One recording (not deleted).
    pub fn get(&self, id: &str) -> Option<&Recording> {
        self.raw_get(id).filter(|r| !r.deleted)
    }

    fn raw_get(&self, id: &str) -> Option<&Recording> {
        self.items.iter().find(|r| r.id == id)
    }

    fn slot(&mut self, id: &str) -> Option<&mut Recording> {
        self.items.iter_mut().find(|r| r.id == id)
    }

    fn set(&mut self, r: Recording) {
        match self.slot(&r.id) {
            Some(s) => *s = r,
            None => self.items.push(r),
        }
    }

    fn remove(&mut self, id: &str) -> Option<Recording> {
        let i = self.items.iter().position(|r| r.id == id)?;
        Some(self.items.remove(i))
    }

    /// Adds or changes a recording: still to send, not deleted; one kept on this phone only forgets the server's
    /// copy of its sound (sent again if it's shared later).
    pub fn put(&mut self, r: Recording) {
        let mut r = r;
        r.dirty = true;
        r.deleted = false;
        if r.local {
            r.hash.clear();
        }
        self.set(r);
    }

    /// Renames one (the name cleaned; an empty name keeps the old one). It now counts as named.
    pub fn rename(&mut self, id: &str, name: &str) -> bool {
        let name = recording::clean_name(name);
        let Some(mut r) = self.get(id).cloned() else {
            return false;
        };
        if !name.is_empty() {
            r.name = name;
        }
        r.named = if r.named.is_some() { Some(true) } else { None };
        self.put(r);
        true
    }

    /// The next free "Recording 12".
    pub fn next_name(&self, prefix: &str) -> String {
        let all = self.all();
        recording::next_name(prefix, all.iter().map(|r| r.name.as_str()))
    }

    /// Deleting: the recording goes to the recycle bin with its sound (moved into the bin's folder), and is told to
    /// the server next time (one never sent just goes). Its bin entry and the file move come back.
    pub fn delete(&mut self, id: &str) -> Option<(BinItem, Vec<FileJob>)> {
        let r = self.get(id)?.clone();
        let mut jobs = Vec::new();
        let bin_file = match file_kept(&r) {
            Some(f) => {
                let b = file_name(&r.id, &r.ext);
                jobs.push(FileJob::ToBin(f.to_string(), b.clone()));
                b
            }
            None => String::new(),
        };
        let mut data = r.data();
        data.insert("id".into(), json!(r.id));
        data.insert("binFile".into(), json!(bin_file));
        let item = BinItem {
            kind: recording::BIN_KIND,
            name: r.name.clone(),
            line: recording::duration(r.seconds),
            data: Value::Object(data).to_string(),
        };
        if r.rev == 0 {
            self.remove(id);
        } else if let Some(s) = self.slot(id) {
            s.dirty = true;
            s.deleted = true;
            s.file.clear();
        }
        Some((item, jobs))
    }

    /// Puts a recording back from the bin (its entry's data). `bin_file_there` says whether its sound is still in
    /// the bin's folder. None when there's nothing to bring back (no sound here or on the server).
    pub fn restore_from_bin(
        &mut self,
        data: &str,
        bin_file_there: bool,
    ) -> Option<(String, Vec<FileJob>)> {
        let o = json::object(data)?;
        let id = json::text(&o, "id");
        if id.is_empty() {
            return None;
        }
        let ext = safe_ext(&json::text_or(&o, "ext", "m4a"));
        let name = file_name(&id, &ext);
        let bin = json::text(&o, "binFile");
        let kept = bin_file_there && safe_file_name(&bin);
        let hash = safe_hash(&json::text(&o, "file"));
        if !kept && hash.is_empty() {
            return None;
        }
        let mut jobs = Vec::new();
        if kept {
            jobs.push(FileJob::FromBin(bin, name.clone()));
        }
        let base = Recording::new(
            &id,
            "Recording",
            if kept { &name } else { "" },
            &ext,
            json::int(&o, "seconds"),
            json::long_or(&o, "made", 0),
            json::long_or(&o, "size", 0),
        );
        let mut r = base.with_details(&o);
        r.hash = hash;
        self.put(r);
        Some((id, jobs))
    }

    /// A recording of yours the server won't take under its id (someone else's there): a new id, sent again as new,
    /// private. None when it isn't yours or was deleted (then it's just dropped).
    pub fn rekey(&mut self, id: &str, new_id: &str) -> Option<String> {
        if self.raw_get(id)?.theirs() {
            return None;
        }
        let mut r = self.remove(id)?;
        if r.deleted {
            return None;
        }
        r.id = new_id.to_string();
        r.rev = 0;
        r.dirty = true;
        r.share = "private".into();
        r.base.clear();
        self.items.push(r);
        Some(new_id.to_string())
    }

    /// A change to someone else's recording was turned down (view only): the server's copy comes back.
    pub fn refused(&mut self, id: &str) {
        if let Some(r) = self.slot(id) {
            r.dirty = false;
        }
    }

    /// Where a recording of yours is kept, and who it's shared with (this phone only means private).
    pub fn set_place(&mut self, id: &str, share: &str, local: bool) {
        let Some(mut r) = self.get(id).cloned() else {
            return;
        };
        r.share = if local {
            "private".into()
        } else {
            share.into()
        };
        r.local = local;
        self.put(r);
    }

    /// The server took it at `rev` (a deleted one is forgotten); `sent` becomes its base when given.
    pub fn mark_sent(&mut self, id: &str, rev: i64, hash: &str, sent: &str) {
        let deleted = match self.raw_get(id) {
            Some(r) => r.deleted,
            None => return,
        };
        if deleted {
            self.remove(id);
        } else if let Some(r) = self.slot(id) {
            r.rev = rev;
            r.dirty = false;
            r.hash = hash.to_string();
            if !sent.is_empty() {
                r.base = sent.to_string();
            }
        }
    }

    /// Another phone changed it too: `merged` is both changes, on top of the server's `rev` and details (`base`).
    pub fn merged(&mut self, id: &str, merged: &Obj, rev: i64, base: &str) {
        let Some(r) = self.raw_get(id).cloned() else {
            return;
        };
        let mut m = r.with_details(merged);
        let h = safe_hash(&json::text(merged, "file"));
        if !h.is_empty() {
            m.hash = h;
        }
        m.rev = rev;
        m.base = base.to_string();
        m.dirty = true;
        self.set(m);
    }

    /// Sent again on top of the server's `rev`.
    pub fn mark_rev(&mut self, id: &str, rev: i64) {
        if let Some(r) = self.slot(id) {
            r.rev = rev;
            r.dirty = true;
        }
    }

    /// Its sound is on the server under `hash`.
    pub fn set_hash(&mut self, id: &str, hash: &str) {
        if let Some(r) = self.slot(id) {
            r.hash = hash.to_string();
        }
    }

    /// A recording from your other phones (or the household's), or a change to one. Its sound comes when it's
    /// played. `now` is used when the record has no time.
    #[allow(clippy::too_many_arguments)]
    pub fn from_server(
        &mut self,
        id: &str,
        rev: i64,
        deleted: bool,
        data: Option<&Obj>,
        owner: &str,
        share: &str,
        now: i64,
    ) -> Vec<FileJob> {
        let here = self.raw_get(id).cloned();
        let mut jobs = Vec::new();
        if here.as_ref().is_some_and(|h| h.local) {
            return jobs; // on this phone only: the server doesn't touch it
        }
        if deleted {
            if let Some(h) = &here {
                if let Some(f) = file_kept(h) {
                    jobs.push(FileJob::Delete(f.to_string()));
                }
                self.remove(id);
            }
            return jobs;
        }
        let Some(data) = data else { return jobs };
        if here.as_ref().is_some_and(|h| h.dirty) {
            // changed here too: sending it finds the clash and merges the two
            return jobs;
        }
        let hash = safe_hash(&json::text(data, "file"));
        let keep_file = match &here {
            Some(h) if h.hash == hash || (!hash.is_empty() && h.sha == hash) => h.file.clone(),
            _ => String::new(),
        };
        if let Some(h) = &here {
            if keep_file.is_empty() {
                if let Some(f) = file_kept(h) {
                    jobs.push(FileJob::Delete(f.to_string()));
                }
            }
        }
        let mut r = Recording::new(
            id,
            "Recording",
            &keep_file,
            &json::text(data, "ext"),
            json::int(data, "seconds"),
            json::long_or(data, "made", now),
            json::long_or(data, "size", 0),
        );
        r.hash = hash.clone();
        r.rev = rev;
        r.dirty = false;
        r.owner = owner.to_string();
        r.share = share.to_string();
        r.base = Value::Object(data.clone()).to_string();
        r.sha = hash;
        let r = r.with_details(data);
        self.set(r);
        jobs
    }

    /// New lines of a recording's transcript (transcription works through it a piece at a time).
    pub fn add_lines(&mut self, id: &str, lines: &[Line]) {
        let Some(mut r) = self.get(id).cloned() else {
            return;
        };
        r.transcript = transcript::append(&r.transcript, lines);
        self.put(r);
    }

    /// Replaces a recording's transcript (a fixed word, a deleted line, or made again).
    pub fn set_transcript(&mut self, id: &str, lines: Vec<Line>) {
        let Some(mut r) = self.get(id).cloned() else {
            return;
        };
        r.transcript = lines;
        self.put(r);
    }

    /// The sound fetched from the server is in place: the file name it should have (the logic moves it there).
    pub fn got_audio_file(&mut self, id: &str) -> Option<String> {
        let r = self.slot(id)?;
        if r.deleted {
            return None;
        }
        let name = file_name(&r.id, &r.ext);
        r.file = name.clone();
        Some(name)
    }

    /// Leaving Plenty Connect: what was only on the server, deleted, or someone else's goes; the rest is yours,
    /// private and still to send if you join again.
    pub fn forget_server(&mut self) {
        self.items
            .retain(|r| !(r.deleted || r.file.is_empty() || r.theirs()));
        for r in &mut self.items {
            r.rev = 0;
            r.dirty = true;
            r.hash.clear();
            r.share = "private".into();
            r.base.clear();
        }
    }

    /// The SHA-256 the other-device sync knows a recording's sound by, if already known (the server's hash first).
    pub fn known_sha(r: &Recording) -> String {
        let h = safe_hash(&r.hash);
        if !h.is_empty() {
            return h;
        }
        safe_hash(&r.sha)
    }

    /// Notes the SHA-256 worked out from a recording's file (kept, so it's worked out once).
    pub fn set_sha(&mut self, id: &str, file: &str, sha: &str) {
        if let Some(r) = self.slot(id) {
            if r.file == file {
                r.sha = safe_hash(sha);
            }
        }
    }

    /// The recording whose sound has this SHA-256 and whose file is here, if any.
    pub fn file_with_sha(&self, sha: &str) -> Option<&str> {
        if safe_hash(sha).is_empty() {
            return None;
        }
        self.items
            .iter()
            .filter(|r| !r.deleted && (r.sha == sha || r.hash == sha))
            .find_map(file_kept)
    }

    /// A recording from your other device (its record as [`crate::sync::phone_data`] makes it): new or a change.
    /// Its sound comes after it. Returns its id here, or None when it isn't kept (someone else's, or this phone
    /// only, here). `new_id` names it when neither side has a usable id.
    pub fn from_phone(
        &mut self,
        id: Option<&str>,
        data: &Obj,
        new_id: &str,
        now: i64,
    ) -> Option<(String, Vec<FileJob>)> {
        let sha = safe_hash(&json::text(data, "file"));
        let given = json::text(data, "id");
        let given = if valid_id(&given) { Some(given) } else { None };
        let key = id.map(str::to_string).or_else(|| given.clone());
        let here = key.as_deref().and_then(|k| self.raw_get(k)).cloned();
        if here.as_ref().is_some_and(|h| h.theirs() || h.local) {
            return None;
        }
        let rid = here
            .as_ref()
            .map(|h| h.id.clone())
            .or(given)
            .unwrap_or_else(|| new_id.to_string());
        let same_sound = here
            .as_ref()
            .is_some_and(|h| !sha.is_empty() && (h.sha == sha || h.hash == sha));
        let mut jobs = Vec::new();
        let base = match &here {
            Some(h) if same_sound => h.clone(),
            _ => {
                let mut b = Recording::new(
                    &rid,
                    "Recording",
                    "",
                    &json::text(data, "ext"),
                    json::int(data, "seconds"),
                    json::long_or(data, "made", now),
                    json::long_or(data, "size", 0),
                );
                b.sha = sha.clone();
                if let Some(h) = &here {
                    b.rev = h.rev;
                    b.share = h.share.clone();
                    b.base = h.base.clone();
                }
                b
            }
        };
        if let Some(h) = &here {
            if !same_sound {
                if let Some(f) = file_kept(h) {
                    jobs.push(FileJob::Delete(f.to_string()));
                }
            }
        }
        let mut r = base.with_details(data);
        r.dirty = true;
        r.deleted = false;
        self.set(r);
        Some((rid, jobs))
    }

    /// A sound with this SHA-256 arrived from your other device: the recordings waiting for it, each with the file
    /// name it goes in (the logic puts a copy there, then calls [`Library::sound_placed`]).
    pub fn waiting_for(&self, sha: &str) -> Vec<(String, String)> {
        self.items
            .iter()
            .filter(|r| !r.deleted && !r.theirs() && r.sha == sha && file_kept(r).is_none())
            .map(|r| (r.id.clone(), file_name(&r.id, &r.ext)))
            .collect()
    }

    /// A sound is in place for a recording.
    pub fn sound_placed(&mut self, id: &str, file: &str, size: i64) {
        if let Some(r) = self.slot(id) {
            r.file = file.to_string();
            r.size = size;
        }
    }

    /// Files in the recordings folder no recording uses, each `(name, last changed ms, bytes)`: which to try to
    /// recover (a recording the app was closed in the middle of: `rec-…`, not empty) and which to delete. Ones
    /// changed in the last two minutes are left alone (a recording or a fetch that may have just started). Not while
    /// recording.
    pub fn tidy_plan(&self, files: &[(String, i64, u64)], now: i64) -> (Vec<String>, Vec<String>) {
        let used: Vec<&str> = self
            .items
            .iter()
            .map(|r| r.file.as_str())
            .filter(|f| !f.is_empty())
            .collect();
        let recent = now - 2 * 60 * 1000;
        let mut recover = Vec::new();
        let mut delete = Vec::new();
        for (name, modified, len) in files {
            if used.contains(&name.as_str()) || *modified >= recent {
                continue;
            }
            if name.starts_with("rec-") && *len > 0 {
                recover.push(name.clone());
            } else {
                delete.push(name.clone());
            }
        }
        (recover, delete)
    }

    /// A recovered recording ("Recovered recording 2") for a file cut short that still plays for `seconds`.
    pub fn recovered(
        &mut self,
        id: &str,
        prefix: &str,
        file: &str,
        seconds: i64,
        modified: i64,
        size: i64,
    ) -> String {
        let ext = file.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
        let name = self.next_name(prefix);
        let mut r = Recording::new(
            id,
            &name,
            file,
            ext,
            seconds,
            modified - seconds * 1000,
            size,
        );
        r.format = Format::of_ext(ext)
            .map(|f| f.id().to_string())
            .unwrap_or_default();
        self.put(r);
        name
    }

    /// The list file's JSON (0.20.3's `toJson`): each recording's details, then `id`, `localFile`, `share`,
    /// `local`, and with `meta` the sync notes (`rev`, `dirty`, `deleted`, `hash`, `owner`, `base`, `sha`). Without
    /// `meta`, deleted ones are left out.
    pub fn to_json(&self, meta: bool) -> Value {
        Value::Array(
            self.items
                .iter()
                .filter(|r| meta || !r.deleted)
                .map(|r| {
                    let mut o = r.data();
                    o.insert("id".into(), json!(r.id));
                    o.insert("localFile".into(), json!(r.file));
                    o.insert("share".into(), json!(r.share));
                    o.insert("local".into(), json!(r.local));
                    if meta {
                        o.insert("rev".into(), json!(r.rev));
                        o.insert("dirty".into(), json!(r.dirty));
                        o.insert("deleted".into(), json!(r.deleted));
                        o.insert("hash".into(), json!(r.hash));
                        o.insert("owner".into(), json!(r.owner));
                        o.insert("base".into(), json!(r.base));
                        o.insert("sha".into(), json!(r.sha));
                    }
                    Value::Object(o)
                })
                .collect(),
        )
    }

    /// Reads a list file as 0.20.3 wrote it (its `load`). An entry without an id, or that isn't an object, is left
    /// out (0.20.3 stopped reading there); a file that isn't a list gives an empty library.
    pub fn from_json(text: &str) -> Library {
        let mut lib = Library::new();
        if text.len() > MAX_LIST {
            return lib;
        }
        let Ok(Value::Array(a)) = serde_json::from_str::<Value>(text) else {
            return lib;
        };
        for v in a {
            let Value::Object(o) = v else { continue };
            let id = match o.get("id") {
                Some(Value::String(s)) if !s.is_empty() => s.clone(),
                Some(Value::Number(n)) => n.to_string(),
                _ => continue,
            };
            let mut base = Recording::new(
                &id,
                &json::text(&o, "name"),
                &json::text(&o, "localFile"),
                &json::text_or(&o, "ext", "m4a"),
                json::int(&o, "seconds"),
                json::long_or(&o, "made", 0),
                json::long_or(&o, "size", 0),
            );
            base.hash = json::text(&o, "hash");
            base.rev = json::long_or(&o, "rev", 0);
            base.dirty = match o.get("dirty") {
                None => true,
                Some(_) => json::flag(&o, "dirty"),
            };
            base.deleted = json::flag(&o, "deleted");
            base.share = json::text_or(&o, "share", "private");
            base.local = json::flag(&o, "local");
            base.owner = json::text(&o, "owner");
            base.base = json::text(&o, "base");
            base.sha = safe_hash(&json::text(&o, "sha"));
            let mut r = base.with_details(&o);
            if r.name.is_empty() {
                r.name = json::text(&o, "name");
            }
            if lib.raw_get(&r.id).is_none() {
                lib.items.push(r);
            }
        }
        lib
    }
}

/// An id another phone or a file may give a recording: 1 to 64 of letters, digits, `_` and `-`.
pub fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

#[cfg(test)]
mod tests;
