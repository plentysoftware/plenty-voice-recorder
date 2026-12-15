//! Transcription models: FUTO's English models (OpenAI's Whisper, fine-tuned by FUTO to read short pieces quickly),
//! downloaded straight from FUTO in one tap, or any whisper.cpp model file someone imports. None comes with the app.
//! The facts are 0.20.3's exactly (names, addresses, sizes, SHA-256s, file names in `files/models/`), so models people
//! already downloaded keep working. The downloading itself is Plenty Core's (`plenty-transcribe::model`).

/// One of FUTO's models.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Known {
    /// Its id, and its file's name without `.bin`.
    pub id: &'static str,
    /// Its name on screen.
    pub name: &'static str,
    /// Where it downloads from.
    pub url: &'static str,
    /// Its exact size.
    pub bytes: u64,
    /// Its SHA-256, as hex.
    pub sha256: &'static str,
    /// The word explaining it.
    pub about: &'static str,
}

/// FUTO's English models, as published at keyboard.futo.org.
pub const KNOWN: [Known; 3] = [
    Known {
        id: "english-39",
        name: "English-39",
        url: "https://keyboard.futo.org/voice-input-english-39.bin",
        bytes: 43_550_795,
        sha256: "4b5480aa1b14a7efc5b578ef176510970a898049671c3cd237285b3e3f6bfbfc",
        about: "rec_model_39_about",
    },
    Known {
        id: "english-74",
        name: "English-74",
        url: "https://keyboard.futo.org/voice-input-english-74.bin",
        bytes: 81_781_811,
        sha256: "e9b4b7b81b8a28769e8aa9962aa39bb9f21b622cf6a63982e93f065ed5caf1c8",
        about: "rec_model_74_about",
    },
    Known {
        id: "english-244",
        name: "English-244",
        url: "https://keyboard.futo.org/voice-input-english-244.bin",
        bytes: 264_477_561,
        sha256: "58fbe949992dafed917590d58bc12ca577b08b9957f0b3e0d7ee71b64bed3aa8",
        about: "rec_model_244_about",
    },
];

/// The model recommended (and used when none is picked and it's there).
pub const RECOMMENDED: &str = "english-74";
/// FUTO's page of more models.
pub const FUTO_PAGE: &str = "https://keyboard.futo.tech/voice-input-models";
/// The only host models download from.
pub const HOST: &str = "keyboard.futo.org";
/// The models folder (in `files`).
pub const DIR: &str = "models";
/// The settings file with imported models' names (this phone's own).
pub const NAMES_PREFS: &str = "plenty_recorder_models";
/// The biggest model file that may be imported.
pub const MAX_IMPORT: u64 = 3 * 1024 * 1024 * 1024;
/// Room left over when downloading or importing.
pub const SPARE_ROOM: u64 = 50 * 1024 * 1024;
/// An imported model's name when it has none.
pub const IMPORTED_NAME: &str = "Imported model";

/// One model on the phone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    /// `english-74` or `imported-<ms>`.
    pub id: String,
    /// Its name on screen.
    pub name: String,
    /// Its file's name in the models folder.
    pub file: String,
    /// FUTO's, when it's one of theirs: transcribed with the quick window.
    pub known: Option<Known>,
}

impl Model {
    /// FUTO's models read short pieces with a smaller window (quicker, as FUTO trained them).
    pub fn quick(&self) -> bool {
        self.known.is_some()
    }
}

/// One of FUTO's models by id.
pub fn known(id: &str) -> Option<Known> {
    KNOWN.iter().copied().find(|k| k.id == id)
}

/// Whether a file name is an imported model's (`imported-` and 13 digits, `.bin`).
pub fn is_imported_file(name: &str) -> bool {
    name.strip_prefix("imported-")
        .and_then(|r| r.strip_suffix(".bin"))
        .is_some_and(|d| d.len() == 13 && d.bytes().all(|b| b.is_ascii_digit()))
}

/// The models on the phone, from the models folder's files (`(name, bytes)`) and imported models' names: FUTO's
/// first when their size is exactly right, then imported ones by file name.
pub fn installed(files: &[(String, u64)], names: &dyn Fn(&str) -> Option<String>) -> Vec<Model> {
    let mut out = Vec::new();
    for k in KNOWN {
        let file = format!("{}.bin", k.id);
        if files.iter().any(|(n, b)| *n == file && *b == k.bytes) {
            out.push(Model {
                id: k.id.into(),
                name: k.name.into(),
                file,
                known: Some(k),
            });
        }
    }
    let mut imported: Vec<&String> = files
        .iter()
        .map(|(n, _)| n)
        .filter(|n| is_imported_file(n))
        .collect();
    imported.sort();
    for f in imported {
        let id = f.trim_end_matches(".bin").to_string();
        out.push(Model {
            name: names(&id).unwrap_or_else(|| IMPORTED_NAME.into()),
            id,
            file: f.clone(),
            known: None,
        });
    }
    out
}

/// The model in use: the one picked, or the recommended one, or the first there.
pub fn current<'a>(installed: &'a [Model], picked: &str) -> Option<&'a Model> {
    installed
        .iter()
        .find(|m| m.id == picked)
        .or_else(|| installed.iter().find(|m| m.id == RECOMMENDED))
        .or_else(|| installed.first())
}

/// The first bytes of a whisper.cpp model file ("lmgg": ggml, little-endian).
pub const MAGIC: [u8; 4] = *b"lmgg";

/// Whether a file starts like a whisper.cpp model.
pub fn looks_like_model(head: &[u8]) -> bool {
    head.get(..4) == Some(&MAGIC[..])
}

/// An imported file that is exactly one of FUTO's (same size and SHA-256) is kept as that model.
pub fn same_as_known(bytes: u64, sha256_hex: &str) -> Option<Known> {
    KNOWN
        .iter()
        .copied()
        .find(|k| k.bytes == bytes && k.sha256.eq_ignore_ascii_case(sha256_hex))
}

/// An imported model's name from its file's name: before the last dot, one line, at most 40 letters.
pub fn imported_name(display: &str) -> String {
    let stem = display.rsplit_once('.').map(|(s, _)| s).unwrap_or(display);
    let n = crate::json::take(&crate::recording::clean_name(stem), 40);
    if n.is_empty() {
        IMPORTED_NAME.into()
    } else {
        n
    }
}

/// An imported model's id from the time it was imported.
pub fn imported_id(now_ms: i64) -> String {
    format!("imported-{now_ms:013}")
}

/// Threads for transcription: most of the phone's cores, but not all (recording and the screen carry on).
pub fn threads(cores: usize) -> usize {
    cores.saturating_sub(1).clamp(1, 4)
}

/// The window FUTO's models read a piece with (`audio_ctx`): about the piece's own length (a frame each 20 ms,
/// plus 128), at most whisper's full 1500; 0 (the full window) for other models.
pub fn audio_ctx(samples: usize, quick: bool) -> i32 {
    if !quick {
        return 0;
    }
    let ctx = samples.div_ceil(320) + 128;
    ctx.min(1500) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn futos_models_are_todays_exactly() {
        assert_eq!(KNOWN.len(), 3);
        let k = known("english-74").unwrap();
        assert_eq!(k.bytes, 81_781_811);
        assert_eq!(
            k.sha256,
            "e9b4b7b81b8a28769e8aa9962aa39bb9f21b622cf6a63982e93f065ed5caf1c8"
        );
        assert_eq!(
            k.url,
            "https://keyboard.futo.org/voice-input-english-74.bin"
        );
        assert!(KNOWN
            .iter()
            .all(|k| k.url.starts_with("https://keyboard.futo.org/")));
        assert!(KNOWN.iter().all(|k| crate::words::has(k.about)));
    }

    #[test]
    fn whats_on_the_phone() {
        let files = vec![
            ("english-39.bin".to_string(), 43_550_795),
            ("english-74.bin".to_string(), 1_000), // half downloaded under the wrong name: not counted
            ("english-244.bin.part".to_string(), 5),
            ("imported-1765000000000.bin".to_string(), 77),
            ("imported-12.bin".to_string(), 77),
        ];
        let names = |id: &str| (id == "imported-1765000000000").then(|| "Dutch small".to_string());
        let m = installed(&files, &names);
        let ids: Vec<&str> = m.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(ids, ["english-39", "imported-1765000000000"]);
        assert_eq!(m[1].name, "Dutch small");
        assert!(m[0].quick() && !m[1].quick());
        assert_eq!(
            current(&m, "imported-1765000000000").unwrap().id,
            "imported-1765000000000"
        );
        assert_eq!(current(&m, "").unwrap().id, "english-39");
        assert!(current(&[], "").is_none());
    }

    #[test]
    fn imports_are_checked() {
        assert!(looks_like_model(b"lmggxxxx"));
        assert!(!looks_like_model(b"GGUF"));
        assert!(!looks_like_model(b"lm"));
        assert_eq!(
            same_as_known(
                43_550_795,
                "4B5480AA1B14A7EFC5B578EF176510970A898049671C3CD237285B3E3F6BFBFC"
            )
            .unwrap()
            .id,
            "english-39"
        );
        assert!(same_as_known(1, KNOWN[0].sha256).is_none());
        assert_eq!(imported_name("ggml-small.nl.bin"), "ggml-small.nl");
        assert_eq!(imported_name(".bin"), "Imported model");
        assert_eq!(imported_id(1_765_000_000_000), "imported-1765000000000");
        assert!(is_imported_file(&format!(
            "{}.bin",
            imported_id(1_765_000_000_000)
        )));
    }

    #[test]
    fn threads_and_the_quick_window() {
        assert_eq!(threads(8), 4);
        assert_eq!(threads(2), 1);
        assert_eq!(threads(1), 1);
        assert_eq!(audio_ctx(16_000 * 10, true), 628);
        assert_eq!(audio_ctx(16_000 * 30, true), 1500);
        assert_eq!(audio_ctx(321, true), 130);
        assert_eq!(audio_ctx(16_000, false), 0);
    }
}
