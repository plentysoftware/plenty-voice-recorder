//! The takeover, end to end: on the first start of 0.21.0, what 0.20.3 left in the app's private folder is read once
//! (its list file, its three settings files, the shared bin's recordings, the recordings folder's names), checked by
//! the engine, and kept in Plenty Core's store. The sounds aren't touched: they stay in `files/recordings/` and
//! `files/bin-audio/` under their own names. A mark file means it's done (the old files are only ever read, so a
//! takeover cut short simply runs again).

use std::fs;
use std::path::Path;

use plenty_store::takeover::{read_left, BinEntry};
use recorder::json::Obj;
use recorder::recording::BIN_KIND;
use recorder::settings::{FILE, SYNC_FILE};
use serde_json::Value;

use crate::files::Folders;
use crate::kept::Kept;

/// The mark that the takeover is done (in the store's folder).
pub const DONE: &str = "recorder-taken-over";

/// What the takeover found, for the log (counts only) and the app.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    /// Recordings kept.
    pub recordings: usize,
    /// Recordings whose sound had gone from the folder.
    pub missing_sound: usize,
    /// The bin's recordings (0.20.3's entries, to come back with their sound).
    pub bin: Vec<BinEntry>,
    /// Whether 0.20.3 had pulled from the start.
    pub pulled_from_start: bool,
    /// Imported models' names by id.
    pub model_names: Vec<(String, String)>,
}

fn plain(prefs: Option<&std::collections::BTreeMap<String, plenty_store::takeover::Pref>>) -> Obj {
    prefs
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
        .unwrap_or_default()
}

/// Runs the takeover from the app's folder (`app_dir`, holding `files/` and `shared_prefs/`) into `kept`, once.
/// None when it was already done.
pub fn run(
    app_dir: &Path,
    kept: &Kept,
    store_dir: &Path,
    now: i64,
) -> std::io::Result<Option<Report>> {
    if store_dir.join(DONE).exists() {
        return Ok(None);
    }
    let files = app_dir.join("files");
    let folders = Folders::new(&files)?;
    let list = fs::read_to_string(files.join(recorder::library::LIST_FILE)).ok();
    let left = read_left(app_dir, &[FILE, SYNC_FILE, recorder::models::NAMES_PREFS]);
    let names: Vec<String> = folders.listing().into_iter().map(|(n, _, _)| n).collect();
    let found = recorder::takeover::read(
        list.as_deref(),
        &plain(left.prefs.get(FILE)),
        &plain(left.prefs.get(SYNC_FILE)),
        &plain(left.prefs.get(recorder::models::NAMES_PREFS)),
        &names,
    );
    kept.save(&found.library, now)
        .map_err(std::io::Error::other)?;
    kept.save_settings(&found.settings)?;
    let bin = match left.bin {
        Some(Ok(entries)) => entries.into_iter().filter(|e| e.kind == BIN_KIND).collect(),
        _ => Vec::new(),
    };
    let report = Report {
        recordings: found.library.raw().len(),
        missing_sound: found.missing_sound.len(),
        bin,
        pulled_from_start: found.pulled_from_start,
        model_names: found.model_names,
    };
    fs::write(store_dir.join(DONE), Value::from(now).to_string())?;
    Ok(Some(report))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: &str = include_str!("../../recorder/testdata/recordings.json");

    /// A phone's folder as 0.20.3 leaves it.
    fn old_folder(root: &Path) {
        let files = root.join("files");
        fs::create_dir_all(files.join("recordings")).unwrap();
        fs::create_dir_all(files.join("bin-audio")).unwrap();
        fs::create_dir_all(root.join("shared_prefs")).unwrap();
        fs::write(files.join("recordings.json"), TODAY).unwrap();
        fs::write(files.join("recordings/rec-1765675800000.m4a"), b"m4a bytes").unwrap();
        fs::write(files.join("recordings/e_5.3gp"), b"3gp bytes").unwrap();
        fs::write(files.join("bin-audio/old.mp3"), b"mp3 bytes").unwrap();
        fs::write(
            root.join("shared_prefs/plenty_recorder.xml"),
            r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <string name="format">flac</string>
    <int name="rate" value="48000" />
    <boolean name="location" value="true" />
    <float name="speed" value="1.5" />
    <string name="filter">starred</string>
    <string name="model">english-74</string>
</map>"#,
        )
        .unwrap();
        fs::write(
            root.join("shared_prefs/plenty_recorder_sync.xml"),
            "<?xml version='1.0' encoding='utf-8' standalone='yes' ?>\n<map>\n    <boolean name=\"pulled_v02\" value=\"true\" />\n</map>",
        )
        .unwrap();
        fs::write(
            files.join("plenty_recycle_bin.json"),
            r#"[{"id":"b1","kind":"recording","title":"Old one","detail":"1:01","at":1765000000000,"data":"{\"name\":\"Old one\",\"ext\":\"mp3\",\"id\":\"c-3\",\"binFile\":\"old.mp3\"}"},
               {"id":"b2","kind":"note","title":"x","detail":"","at":1,"data":"{}"}]"#,
        )
        .unwrap();
    }

    #[test]
    fn today_s_folder_comes_across_once() {
        let d = tempfile::tempdir().unwrap();
        let app = d.path().join("app");
        let store_dir = d.path().join("store");
        old_folder(&app);
        let kept = Kept::open(&store_dir).unwrap();
        let r = run(&app, &kept, &store_dir, 99).unwrap().unwrap();
        assert_eq!(r.recordings, 5);
        assert_eq!(r.missing_sound, 1, "b-2's WAV isn't in the folder");
        assert!(r.pulled_from_start);
        assert_eq!(r.bin.len(), 1);
        assert_eq!(r.bin[0].title, "Old one");
        let lib = kept.library().unwrap();
        let m = lib.get("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60").unwrap();
        assert_eq!(m.file, "rec-1765675800000.m4a");
        assert_eq!(m.transcript.len(), 2);
        let s = kept.settings();
        assert_eq!(
            (
                s["format"].as_str(),
                s["rate"].as_i64(),
                s["location"].as_bool()
            ),
            (Some("flac"), Some(48_000), Some(true))
        );
        assert_eq!(s["filter"], "starred");
        assert_eq!(s["model"], "english-74");
        // the sounds weren't touched
        assert_eq!(
            fs::read(app.join("files/recordings/rec-1765675800000.m4a")).unwrap(),
            b"m4a bytes"
        );
        assert_eq!(
            fs::read(app.join("files/recordings.json")).unwrap(),
            TODAY.as_bytes()
        );
        // done once
        assert!(run(&app, &kept, &store_dir, 100).unwrap().is_none());
    }

    #[test]
    fn a_new_phone_has_nothing_to_take_over() {
        let d = tempfile::tempdir().unwrap();
        let kept = Kept::open(&d.path().join("s")).unwrap();
        let r = run(&d.path().join("app"), &kept, &d.path().join("s"), 1)
            .unwrap()
            .unwrap();
        assert_eq!(r, Report::default());
        assert!(kept.library().unwrap().raw().is_empty());
    }
}
