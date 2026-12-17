//! The recycle bin (Plenty Core's `RecycleBin` screen over 0.20.3's entries): a deleted recording waits 30 days with
//! its sound in `files/bin-audio/`, and comes back with its sound, transcript and markers. The entries are kept as
//! 0.20.3's shared bin wrote them (`id`, `kind`, `title`, `detail`, `at`, `data`) in `recorder-bin.json` beside the
//! store, so the takeover's entries go in as they are and an export of the bin reads in 0.20.3 too.

use std::path::{Path, PathBuf};

use plenty_store::takeover::BinEntry;
use recorder::json::{self, Obj};
use recorder::library::{BinItem, FileJob, Library};
use recorder::recording::safe_file_name;
use serde_json::{json, Value};

/// The bin's file, in the store's folder.
pub const FILE: &str = "recorder-bin.json";
/// How long a recording waits in the bin.
pub const KEEP_MS: i64 = 30 * 24 * 60 * 60 * 1000;

/// The bin.
#[derive(Debug, Clone, Default)]
pub struct Bin {
    /// What's in it, newest first.
    pub entries: Vec<BinEntry>,
    path: PathBuf,
}

fn entry_json(e: &BinEntry) -> Value {
    json!({"id": e.id, "kind": e.kind, "title": e.title, "detail": e.detail, "at": e.at, "data": e.data})
}

impl Bin {
    /// The bin kept in `dir` (empty when there's none, or it can't be read).
    pub fn open(dir: &Path) -> Bin {
        let path = dir.join(FILE);
        let entries = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| plenty_store::takeover::read_bin(&t).ok())
            .unwrap_or_default();
        Bin { entries, path }
    }

    /// The entries as 0.20.3's bin file.
    pub fn to_json(&self) -> Value {
        Value::Array(self.entries.iter().map(entry_json).collect())
    }

    /// Keeps it.
    pub fn save(&self) -> std::io::Result<()> {
        if self.path.as_os_str().is_empty() {
            return Ok(());
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, self.to_json().to_string())?;
        std::fs::rename(tmp, &self.path)
    }

    /// Adds a deleted recording's entry (its id in the bin is `bin-<ms>-<n>`); gives back that id.
    pub fn add(&mut self, item: &BinItem, now: i64) -> String {
        let mut n = 0;
        let id = loop {
            let id = format!("bin-{now}-{n}");
            if !self.entries.iter().any(|e| e.id == id) {
                break id;
            }
            n += 1;
        };
        self.entries.insert(
            0,
            BinEntry {
                id: id.clone(),
                kind: item.kind.to_string(),
                title: item.name.clone(),
                detail: item.line.clone(),
                at: now,
                data: item.data.clone(),
            },
        );
        id
    }

    /// Adds entries carried over from 0.20.3 (only recordings), leaving out ones already here.
    pub fn take_over(&mut self, old: Vec<BinEntry>) {
        for e in old {
            if e.kind == recorder::recording::BIN_KIND && !self.entries.iter().any(|x| x.id == e.id)
            {
                self.entries.push(e);
            }
        }
        self.entries.sort_by_key(|e| std::cmp::Reverse(e.at));
    }

    /// The bin's sound file an entry names, if it's a plain name.
    pub fn sound_of(e: &BinEntry) -> Option<String> {
        let o: Obj = json::object(&e.data)?;
        let f = json::text(&o, "binFile");
        safe_file_name(&f).then_some(f)
    }

    /// The recording an entry holds (its id).
    pub fn recording_of(e: &BinEntry) -> Option<String> {
        let o: Obj = json::object(&e.data)?;
        let id = json::text(&o, "id");
        (!id.is_empty()).then_some(id)
    }

    /// Whether a recording (its id) is waiting in the bin.
    pub fn holds(&self, recording: &str) -> bool {
        self.entries
            .iter()
            .any(|e| Bin::recording_of(e).as_deref() == Some(recording))
    }

    /// Brings one back into `lib`: its id, and the file moves. None when there's nothing to bring back (it's left in
    /// the bin). `bin_dir` is where the bin's sound files are.
    pub fn restore(
        &mut self,
        id: &str,
        lib: &mut Library,
        bin_dir: &Path,
    ) -> Option<(String, Vec<FileJob>)> {
        let at = self.entries.iter().position(|e| e.id == id)?;
        let e = self.entries.get(at)?.clone();
        let there = Bin::sound_of(&e).is_some_and(|f| bin_dir.join(f).exists());
        let back = lib.restore_from_bin(&e.data, there)?;
        self.entries.remove(at);
        Some(back)
    }

    /// Deletes one for good: its sound file goes too. Gives back the sound file's name to delete from the bin folder.
    pub fn forget(&mut self, id: &str) -> Option<String> {
        let at = self.entries.iter().position(|e| e.id == id)?;
        let e = self.entries.remove(at);
        Bin::sound_of(&e)
    }

    /// Empties it (all), or only what's waited 30 days: the bin files to delete.
    pub fn empty(&mut self, now: i64, all: bool) -> Vec<String> {
        let (gone, kept): (Vec<BinEntry>, Vec<BinEntry>) = std::mem::take(&mut self.entries)
            .into_iter()
            .partition(|e| all || now - e.at >= KEEP_MS);
        self.entries = kept;
        gone.iter().filter_map(Bin::sound_of).collect()
    }

    /// Files in the bin folder no entry names (left by a crash): to delete.
    pub fn strays(&self, names: &[String]) -> Vec<String> {
        let named: Vec<String> = self.entries.iter().filter_map(Bin::sound_of).collect();
        names
            .iter()
            .filter(|n| !named.contains(n) && !n.ends_with(".tmp"))
            .cloned()
            .collect()
    }

    /// Bytes the bin's sound files take.
    pub fn bytes(&self, bin_dir: &Path) -> u64 {
        self.entries
            .iter()
            .filter_map(Bin::sound_of)
            .filter_map(|f| std::fs::metadata(bin_dir.join(f)).ok())
            .map(|m| m.len())
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use recorder::recording::Recording;

    #[test]
    fn deleted_comes_back_with_its_sound_and_empties_after_30_days() {
        let d = tempfile::tempdir().unwrap();
        let bin_dir = d.path().join("bin-audio");
        std::fs::create_dir_all(&bin_dir).unwrap();
        let mut lib = Library::new();
        let mut r = Recording::new("a-1", "Team meeting", "a-1.m4a", "m4a", 75, 9, 10);
        r.transcript = vec![recorder::transcript::Line::new(0, 900, "Hello")];
        lib.put(r);
        let (item, jobs) = lib.delete("a-1").unwrap();
        assert_eq!(
            jobs,
            vec![FileJob::ToBin("a-1.m4a".into(), "a-1.m4a".into())]
        );
        std::fs::write(bin_dir.join("a-1.m4a"), b"sound").unwrap();
        let mut bin = Bin::open(d.path());
        let id = bin.add(&item, 1000);
        bin.save().unwrap();
        let mut bin = Bin::open(d.path());
        assert_eq!(bin.entries.len(), 1);
        assert_eq!(bin.entries[0].title, "Team meeting");
        assert_eq!(bin.entries[0].detail, "1:15");
        assert_eq!(bin.bytes(&bin_dir), 5);
        assert!(lib.get("a-1").is_none());
        let (back, jobs) = bin.restore(&id, &mut lib, &bin_dir).unwrap();
        assert_eq!(back, "a-1");
        assert_eq!(
            jobs,
            vec![FileJob::FromBin("a-1.m4a".into(), "a-1.m4a".into())]
        );
        assert_eq!(lib.get("a-1").unwrap().transcript.len(), 1);
        assert!(bin.entries.is_empty());
        // thirty days
        let (item, _) = lib.delete("a-1").unwrap();
        bin.add(&item, 0);
        assert!(bin.empty(KEEP_MS - 1, false).is_empty());
        assert_eq!(bin.empty(KEEP_MS, false), vec!["a-1.m4a".to_string()]);
        assert_eq!(
            bin.strays(&["x.wav".into(), "y.tmp".into()]),
            vec!["x.wav".to_string()]
        );
    }

    #[test]
    fn the_takeovers_entries_go_in_as_they_are() {
        let mut bin = Bin::default();
        bin.take_over(vec![
            BinEntry {
                id: "b1".into(),
                kind: "recording".into(),
                title: "Old one".into(),
                detail: "1:01".into(),
                at: 5,
                data: r#"{"name":"Old one","ext":"mp3","id":"c-3","binFile":"old.mp3"}"#.into(),
            },
            BinEntry {
                id: "b2".into(),
                kind: "note".into(),
                title: "Not ours".into(),
                detail: String::new(),
                at: 6,
                data: "{}".into(),
            },
        ]);
        assert_eq!(bin.entries.len(), 1);
        assert_eq!(Bin::sound_of(&bin.entries[0]).as_deref(), Some("old.mp3"));
        assert_eq!(bin.to_json()[0]["kind"], "recording");
    }
}
