//! What's kept, in Plenty Core's store: each recording in the collection `recordings` as the list-file object 0.20.3
//! wrote (its details, `id`, `localFile`, `share`, `local` and the sync notes), so the engine's rules work on it as
//! they are and nothing is lost; the settings in `recorder-app.json` beside it.

use std::path::{Path, PathBuf};

use plenty_store::{Store, StoreError};
use recorder::json::Obj;
use recorder::library::Library;
use recorder::sync::COLLECTION;
use serde_json::Value;

/// The settings file's name (in the store's folder).
pub const SETTINGS: &str = "recorder-app.json";

/// The app's kept things.
pub struct Kept {
    store: Store,
    dir: PathBuf,
}

impl Kept {
    /// Opens (or makes) the store in `dir`.
    pub fn open(dir: &Path) -> Result<Kept, StoreError> {
        Ok(Kept {
            store: Store::open(dir)?,
            dir: dir.to_path_buf(),
        })
    }

    /// The recordings.
    pub fn library(&self) -> Result<Library, StoreError> {
        let list: Vec<Value> = self
            .store
            .list(COLLECTION)?
            .into_iter()
            .map(|s| s.data)
            .collect();
        Ok(Library::from_json(&Value::Array(list).to_string()))
    }

    /// Keeps the recordings as they are now: changed ones written, ones gone removed.
    pub fn save(&self, lib: &Library, now: i64) -> Result<(), StoreError> {
        let Value::Array(list) = lib.to_json(true) else {
            return Ok(());
        };
        let mut here: Vec<String> = Vec::new();
        for v in list {
            let Some(id) = v.get("id").and_then(Value::as_str).map(str::to_string) else {
                continue;
            };
            let same = self
                .store
                .get(COLLECTION, &id)?
                .is_some_and(|s| s.data == v);
            if !same {
                self.store.put(COLLECTION, &id, v, now)?;
            }
            here.push(id);
        }
        for s in self.store.list(COLLECTION)? {
            if !here.contains(&s.id) {
                self.store.forget(COLLECTION, &s.id)?;
            }
        }
        Ok(())
    }

    /// The settings (defaults when there are none yet).
    pub fn settings(&self) -> Obj {
        std::fs::read_to_string(self.dir.join(SETTINGS))
            .ok()
            .and_then(|t| recorder::json::object(&t))
            .unwrap_or_else(recorder::settings::defaults)
    }

    /// Keeps the settings.
    pub fn save_settings(&self, s: &Obj) -> std::io::Result<()> {
        let tmp = self.dir.join(format!("{SETTINGS}.tmp"));
        std::fs::write(&tmp, Value::Object(s.clone()).to_string())?;
        std::fs::rename(tmp, self.dir.join(SETTINGS))
    }

    /// Plenty Core's store itself (the bin, files).
    pub fn store(&self) -> &Store {
        &self.store
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use recorder::recording::Recording;

    #[test]
    fn kept_both_ways() {
        let d = tempfile::tempdir().unwrap();
        let k = Kept::open(d.path()).unwrap();
        let mut lib = Library::new();
        let mut r = Recording::new("a", "Talk", "a.m4a", "m4a", 3, 1, 9);
        r.others.insert("colour".into(), "red".into());
        lib.put(r);
        lib.put(Recording::new("b", "Two", "b.wav", "wav", 3, 2, 9));
        k.save(&lib, 5).unwrap();
        assert_eq!(k.library().unwrap(), lib);
        lib.delete("b");
        k.save(&lib, 6).unwrap();
        let back = k.library().unwrap();
        assert_eq!(back.raw().len(), 1);
        assert_eq!(back.get("a").unwrap().others["colour"], "red");
        assert_eq!(k.settings()["format"], "m4a");
        let mut s = k.settings();
        s.insert("format".into(), "flac".into());
        k.save_settings(&s).unwrap();
        assert_eq!(Kept::open(d.path()).unwrap().settings()["format"], "flac");
    }
}
