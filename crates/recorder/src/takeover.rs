//! The takeover of 0.20.3's files (handover §9): what today's app left in its private folder, read once and checked,
//! for the logic to move into Plenty Core's store. Nothing old is changed or re-encoded: the sounds stay in
//! `files/recordings/` and `files/bin-audio/` under their own names, pieces waiting to be transcribed stay in
//! `files/transcribe/`, models in `files/models/`. Only the cached waveforms (`files/peaks/`) are made again.
//! Settings come as plain values (Plenty Core's `plenty_store::takeover::read_prefs` reads Android's XML).

use serde_json::Value;

use crate::json::Obj;
use crate::library::Library;
use crate::settings;
use crate::sync;

/// The cached waveforms' folder (in `files`): not taken over, made again.
pub const PEAKS_DIR: &str = "peaks";
/// The transcription queue's folder (in `files`): kept, so transcription carries on.
pub const QUEUE_DIR: &str = "transcribe";

/// What 0.20.3 left, read and checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// The recordings (sync notes and unknown fields kept).
    pub library: Library,
    /// Recordings whose sound file has gone from the folder: they show as on the server when it has them.
    pub missing_sound: Vec<String>,
    /// The settings, through the same rules as a settings file (but the phone's own `location` and `model` kept).
    pub settings: Obj,
    /// Imported models' names, by id (this phone's own).
    pub model_names: Vec<(String, String)>,
    /// Whether 0.20.3 had already pulled from the start (so nothing is pulled twice).
    pub pulled_from_start: bool,
}

/// Reads what 0.20.3 left: its list file's text (None when it never made one), its three settings files as plain
/// values, and the names of the files in its recordings folder.
pub fn read(
    list: Option<&str>,
    prefs: &Obj,
    sync_prefs: &Obj,
    model_prefs: &Obj,
    sound_files: &[String],
) -> Found {
    let mut library = list.map(Library::from_json).unwrap_or_default();
    let mut missing_sound = Vec::new();
    let gone: Vec<String> = library
        .raw()
        .iter()
        .filter(|r| !r.file.is_empty() && !sound_files.contains(&r.file))
        .map(|r| r.id.clone())
        .collect();
    for id in gone {
        library.sound_placed(
            &id,
            "",
            library
                .raw()
                .iter()
                .find(|r| r.id == id)
                .map(|r| r.size)
                .unwrap_or(0),
        );
        missing_sound.push(id);
    }
    let mut model_names: Vec<(String, String)> = model_prefs
        .iter()
        .filter(|(k, _)| crate::models::is_imported_file(&format!("{k}.bin")))
        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
        .collect();
    model_names.sort();
    Found {
        library,
        missing_sound,
        settings: settings::takeover(prefs),
        model_names,
        pulled_from_start: sync_prefs.get(sync::PULLED_FLAG) == Some(&Value::Bool(true)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const TODAY: &str = include_str!("../testdata/recordings.json");

    fn o(v: Value) -> Obj {
        v.as_object().cloned().unwrap()
    }

    #[test]
    fn todays_folder_comes_across() {
        let files = vec![
            "rec-1765675800000.m4a".to_string(),
            "e_5.3gp".to_string(),
            "rec-99.wav".to_string(),
        ];
        let f = read(
            Some(TODAY),
            &o(
                json!({"format": "wav", "location": true, "model": "english-74", "filter": "starred"}),
            ),
            &o(json!({"pulled_v02": true})),
            &o(json!({"imported-1765000000000": "Dutch", "junk": "x"})),
            &files,
        );
        assert_eq!(f.library.raw().len(), 5);
        assert_eq!(f.missing_sound, ["b-2"], "its WAV has gone from the folder");
        assert_eq!(f.library.get("b-2").unwrap().file, "");
        assert_eq!(
            f.library
                .get("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60")
                .unwrap()
                .file,
            "rec-1765675800000.m4a"
        );
        assert_eq!(f.settings["format"], "wav");
        assert_eq!(f.settings["location"], true);
        assert_eq!(f.settings["model"], "english-74");
        assert_eq!(
            f.model_names,
            [("imported-1765000000000".to_string(), "Dutch".to_string())]
        );
        assert!(f.pulled_from_start);
        // the left-over recording file is for the tidy-up (recovered if it plays)
        let (recover, _) = f
            .library
            .tidy_plan(&[("rec-99.wav".into(), 0, 10)], 10_000_000);
        assert_eq!(recover, ["rec-99.wav"]);
    }

    #[test]
    fn a_phone_that_never_recorded() {
        let f = read(None, &Obj::new(), &Obj::new(), &Obj::new(), &[]);
        assert!(f.library.raw().is_empty());
        assert_eq!(f.settings, settings::defaults());
        assert!(!f.pulled_from_start);
    }
}
