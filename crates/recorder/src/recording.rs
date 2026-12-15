//! A recording and its details, in 0.20.3's shapes: the details record Plenty Connect keeps (`data`), reading
//! details from any record (`with_details`, forgiving like `org.json`), what goes to the server (`for_server`), and
//! the checks that keep file names, hashes and places safe. Fields this version doesn't know are kept in
//! [`Recording::others`] and sent on (Standard §9.2).

use serde_json::{json, Value};

use crate::format::Format;
use crate::json::{self, Obj};
use crate::transcript::{self, Line};

/// The longest a name may be.
pub const MAX_NAME: usize = 80;
/// The longest a description may be.
pub const MAX_NOTE: usize = 2000;
/// The most markers one recording keeps.
pub const MAX_MARKERS: usize = 1000;
/// The recycle bin's kind for a recording (kept so 0.20.3's entries come back).
pub const BIN_KIND: &str = "recording";
/// Sound file endings the app knows (anything else becomes "m4a": it becomes part of a file name).
pub const EXTS: [&str; 12] = [
    "m4a", "mp4", "aac", "mp3", "ogg", "oga", "opus", "wav", "3gp", "amr", "flac", "webm",
];

/// The details fields this version reads and writes (everything else is kept as it came).
pub const KNOWN: [&str; 30] = [
    "id",
    "name",
    "file",
    "ext",
    "seconds",
    "made",
    "size",
    "starred",
    "note",
    "transcript",
    "markers",
    "format",
    "rate",
    "channels",
    "bitrate",
    "author",
    "device",
    "place",
    "named",
    "localFile",
    "share",
    "local",
    "rev",
    "dirty",
    "deleted",
    "hash",
    "owner",
    "base",
    "sha",
    "audio",
];

/// One recording.
#[derive(Debug, Clone, PartialEq)]
pub struct Recording {
    /// Its id, the same on every phone and on Plenty Connect.
    pub id: String,
    /// Its name (one line, at most [`MAX_NAME`]).
    pub name: String,
    /// The audio's file name in the recordings folder, or "" while it's only on the server.
    pub file: String,
    /// The file's ending.
    pub ext: String,
    /// Its length in seconds.
    pub seconds: i64,
    /// When it was made, ms since 1970.
    pub made: i64,
    /// The file's size in bytes.
    pub size: i64,
    /// Starred.
    pub starred: bool,
    /// Its description (at most [`MAX_NOTE`]).
    pub note: String,
    /// The audio's SHA-256 on the server ("" until it's uploaded).
    pub hash: String,
    /// Who it's shared with on Plenty Connect (`private`, `household:view`, `people:<id>=edit`…).
    pub share: String,
    /// Kept on this phone only: never sent to Plenty Connect.
    pub local: bool,
    /// "" for yours, or the id of the person whose it is.
    pub owner: String,
    /// The server's revision.
    pub rev: i64,
    /// Changed here since the last sync.
    pub dirty: bool,
    /// Deleted, waiting to tell the server.
    pub deleted: bool,
    /// Its details as the server last had them (JSON text): what a change on two phones is merged against.
    pub base: String,
    /// What was said.
    pub transcript: Vec<Line>,
    /// Moments flagged, ms from the start, sorted, no repeats.
    pub markers: Vec<i64>,
    /// How it was recorded ([`Format::id`]), or "" when not known.
    pub format: String,
    /// Samples a second (0: not known).
    pub rate: i64,
    /// Channels (0: not known).
    pub channels: i64,
    /// Bits a second (0: not known, or WAV and FLAC).
    pub bitrate: i64,
    /// Who recorded it (their Plenty Connect name), or "".
    pub author: String,
    /// On what phone (and microphone).
    pub device: String,
    /// "latitude,longitude", or "" (only when that setting was on).
    pub place: String,
    /// The sound's SHA-256 (base64url) for other-device sync, worked out once, or "".
    pub sha: String,
    /// False while it has its automatic name ("Recording 4"; handover §6.8). None: no field (named).
    pub named: Option<bool>,
    /// Details this version doesn't know, kept and sent on.
    pub others: Obj,
}

impl Recording {
    /// A new recording of yours with its file.
    pub fn new(
        id: &str,
        name: &str,
        file: &str,
        ext: &str,
        seconds: i64,
        made: i64,
        size: i64,
    ) -> Recording {
        Recording {
            id: id.to_string(),
            name: name.to_string(),
            file: file.to_string(),
            ext: safe_ext(ext),
            seconds,
            made,
            size,
            starred: false,
            note: String::new(),
            hash: String::new(),
            share: "private".to_string(),
            local: false,
            owner: String::new(),
            rev: 0,
            dirty: true,
            deleted: false,
            base: String::new(),
            transcript: Vec::new(),
            markers: Vec::new(),
            format: String::new(),
            rate: 0,
            channels: 0,
            bitrate: 0,
            author: String::new(),
            device: String::new(),
            place: String::new(),
            sha: String::new(),
            named: None,
            others: Obj::new(),
        }
    }

    /// Its format: as recorded, or from the file's ending for older or added recordings.
    pub fn kind(&self) -> Option<Format> {
        if self.format.is_empty() {
            Format::of_ext(&self.ext)
        } else {
            Format::known(&self.format)
        }
    }

    /// Whether it still has its automatic name (shows Name it).
    pub fn needs_name(&self) -> bool {
        self.named == Some(false)
    }

    /// Whether it's someone else's (shared with you).
    pub fn theirs(&self) -> bool {
        !self.owner.is_empty()
    }

    /// What the server keeps for it (0.20.3's `data`): details it doesn't have aren't written, so older recordings
    /// look as they did. Unknown fields come after, as they came.
    pub fn data(&self) -> Obj {
        let mut o = Obj::new();
        o.insert("name".into(), json!(self.name));
        o.insert("file".into(), json!(self.hash));
        o.insert("ext".into(), json!(self.ext));
        o.insert("seconds".into(), json!(self.seconds));
        o.insert("made".into(), json!(self.made));
        o.insert("size".into(), json!(self.size));
        o.insert("starred".into(), json!(self.starred));
        o.insert("note".into(), json!(self.note));
        if !self.transcript.is_empty() {
            o.insert("transcript".into(), transcript::to_json(&self.transcript));
        }
        if !self.markers.is_empty() {
            o.insert("markers".into(), json!(self.markers));
        }
        if !self.format.is_empty() {
            o.insert("format".into(), json!(self.format));
        }
        for (k, v) in [
            ("rate", self.rate),
            ("channels", self.channels),
            ("bitrate", self.bitrate),
        ] {
            if v > 0 {
                o.insert(k.into(), json!(v));
            }
        }
        for (k, v) in [
            ("author", &self.author),
            ("device", &self.device),
            ("place", &self.place),
        ] {
            if !v.is_empty() {
                o.insert(k.into(), json!(v));
            }
        }
        if self.named == Some(false) {
            o.insert("named".into(), json!(false));
        }
        for (k, v) in &self.others {
            o.entry(k.clone()).or_insert_with(|| v.clone());
        }
        o
    }

    /// What's sent to Plenty Connect: [`data`](Recording::data), with `null` for a transcript or markers taken off
    /// (the server keeps details a phone leaves out, for older phones), and where it was made only from its owner.
    pub fn for_server(&self) -> Obj {
        let mut o = self.data();
        if self.transcript.is_empty() {
            o.insert("transcript".into(), Value::Null);
        }
        if self.markers.is_empty() {
            o.insert("markers".into(), Value::Null);
        }
        if self.theirs() {
            o.remove("place");
        }
        o
    }

    /// Its details read from `o` (name, star, note, transcript, markers, how and where it was made, `named`, and
    /// unknown fields), on top of what it has. A name that cleans to nothing keeps the one it had.
    pub fn with_details(&self, o: &Obj) -> Recording {
        let mut r = self.clone();
        let name = clean_name(&str_of(o, "name"));
        if !name.is_empty() {
            r.name = name;
        }
        r.starred = json::flag(o, "starred");
        r.note = json::take(&str_of(o, "note"), MAX_NOTE);
        r.transcript = transcript::from_json(o.get("transcript"));
        r.markers = markers(o.get("markers"));
        let f = str_of(o, "format");
        r.format = if Format::known(&f).is_some() {
            f
        } else {
            String::new()
        };
        r.rate = json::int(o, "rate").clamp(0, 384_000);
        r.channels = json::int(o, "channels").clamp(0, 8);
        r.bitrate = json::int(o, "bitrate").clamp(0, 10_000_000);
        r.author = clean_name(&str_of(o, "author"));
        r.device = clean_name(&str_of(o, "device"));
        r.place = safe_place(&str_of(o, "place"));
        r.named = match o.get("named") {
            Some(Value::Bool(false)) => Some(false),
            Some(Value::Bool(true)) => Some(true),
            _ => None,
        };
        r.others = json::others(o, &KNOWN);
        r
    }
}

/// A text detail, or "" when it's missing or `null` (a removed detail comes from the server as `null`).
pub fn str_of(o: &Obj, key: &str) -> String {
    json::text(o, key)
}

/// A sound file's ending, only ever one we know ("m4a" otherwise).
pub fn safe_ext(ext: &str) -> String {
    let e = ext.trim().to_lowercase();
    if EXTS.contains(&e.as_str()) {
        e
    } else {
        "m4a".to_string()
    }
}

/// A file's SHA-256 on the server (43 base64url characters), or "": it becomes part of a server address.
pub fn safe_hash(hash: &str) -> String {
    if hash.len() == 43
        && hash
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        hash.to_string()
    } else {
        String::new()
    }
}

/// Whether `name` is a file straight in the recordings folder: no folders, no "..", not hidden.
pub fn safe_file_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 120
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'-')
}

/// The file name for a recording's audio, from its id (anything odd becomes "_").
pub fn file_name(id: &str, ext: &str) -> String {
    let base: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .take(100)
        .collect();
    let base = if base.is_empty() {
        "recording".to_string()
    } else {
        base
    };
    format!("{base}.{}", safe_ext(ext))
}

/// A name to show: one line, no control characters, trimmed, at most [`MAX_NAME`].
pub fn clean_name(name: &str) -> String {
    let one: String = name
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    json::take(one.trim(), MAX_NAME)
}

/// "latitude,longitude" to five places when both are sensible, else "".
pub fn safe_place(p: &str) -> String {
    let parts: Vec<&str> = p.split(',').collect();
    let [lat, lon] = parts.as_slice() else {
        return String::new();
    };
    let (Ok(lat), Ok(lon)) = (lat.trim().parse::<f64>(), lon.trim().parse::<f64>()) else {
        return String::new();
    };
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return String::new();
    }
    format!("{lat:.5},{lon:.5}")
}

/// Markers from JSON: at most [`MAX_MARKERS`], not below 0, no repeats, in order.
pub fn markers(v: Option<&Value>) -> Vec<i64> {
    let Some(Value::Array(a)) = v else {
        return Vec::new();
    };
    let mut out: Vec<i64> = a
        .iter()
        .take(MAX_MARKERS)
        .map(|x| json::number_of(x).map(|f| f.trunc() as i64).unwrap_or(0))
        .filter(|m| *m >= 0)
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// 3:15, or 1:02:03.
pub fn duration(seconds: i64) -> String {
    let s = seconds.max(0);
    let (h, m, sec) = (s / 3600, (s / 60) % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m}:{sec:02}")
    }
}

/// The next free "Recording 12" among `names` (counting from how many there are, plus one).
pub fn next_name<'a>(prefix: &str, names: impl Iterator<Item = &'a str> + Clone) -> String {
    let count = names.clone().count();
    let mut n = count + 1;
    loop {
        let candidate = format!("{prefix} {n}");
        if !names.clone().any(|x| x == candidate) {
            return candidate;
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn o(v: Value) -> Obj {
        v.as_object().cloned().unwrap()
    }

    fn rec() -> Recording {
        let mut r = Recording::new("r1", "Talk", "", "m4a", 10, 1, 5);
        r.format = "wav".into();
        r.rate = 48_000;
        r.channels = 1;
        r
    }

    // 0.20.3's RecStoreTest, the same inputs and answers
    #[test]
    fn durations() {
        assert_eq!(duration(42), "0:42");
        assert_eq!(duration(195), "3:15");
        assert_eq!(duration(3723), "1:02:03");
    }

    #[test]
    fn only_sound_types_we_know_become_file_names() {
        assert_eq!(safe_ext("m4a"), "m4a");
        assert_eq!(safe_ext("MP3"), "mp3");
        assert_eq!(safe_ext("m4a/../../shared_prefs/x.xml"), "m4a");
        assert_eq!(safe_ext("../x"), "m4a");
        assert_eq!(safe_ext(""), "m4a");
        assert_eq!(safe_ext("exe"), "m4a");
    }

    #[test]
    fn server_file_references_are_checked() {
        let good = "A".repeat(43);
        assert_eq!(safe_hash(&good), good);
        assert_eq!(safe_hash("../web/session"), "");
        assert_eq!(safe_hash(&"A".repeat(42)), "");
        assert_eq!(safe_hash(&format!("{}/", "A".repeat(42))), "");
    }

    #[test]
    fn file_names_stay_in_the_recordings_folder() {
        assert_eq!(file_name("abc-123", "m4a"), "abc-123.m4a");
        assert_eq!(file_name("../../etc/passwd", "m4a"), "______etc_passwd.m4a");
        assert_eq!(file_name("a.b", "nope"), "a_b.m4a");
        assert_eq!(file_name("", "m4a"), "recording.m4a");
        assert!(safe_file_name("rec-1733300000000.m4a"));
        assert!(safe_file_name("0b7c3f0e-1c2d-4e5f-8a9b-0c1d2e3f4a5b.m4a"));
        assert!(!safe_file_name("../x.m4a"));
        assert!(!safe_file_name("a/b.m4a"));
        assert!(!safe_file_name(".hidden"));
        assert!(!safe_file_name(""));
    }

    #[test]
    fn names_are_one_line_and_not_too_long() {
        assert_eq!(
            clean_name("  Meeting\nnotes ").replace("  ", " "),
            "Meeting notes"
        );
        assert_eq!(clean_name(&"x".repeat(500)).chars().count(), MAX_NAME);
        assert_eq!(clean_name(""), "");
    }

    // 0.20.3's RecServerDataTest
    #[test]
    fn a_transcript_or_markers_taken_off_are_sent_as_null() {
        let s = rec().for_server();
        assert_eq!(s.get("transcript"), Some(&Value::Null));
        assert_eq!(s.get("markers"), Some(&Value::Null));
        assert_eq!(s["format"], "wav");
        assert!(!s.contains_key("author"));
    }

    #[test]
    fn a_transcript_and_markers_go_as_themselves() {
        let mut r = rec();
        r.transcript = vec![Line::new(0, 900, "Hello")];
        r.markers = vec![500];
        let s = r.for_server();
        assert_eq!(s["transcript"][0][2], "Hello");
        assert_eq!(s["markers"][0], 500);
    }

    #[test]
    fn only_the_owner_sends_where_it_was_made() {
        let mut r = rec();
        r.place = "1.00000,2.00000".into();
        assert_eq!(r.for_server()["place"], "1.00000,2.00000");
        r.owner = "p_sam".into();
        assert!(!r.for_server().contains_key("place"));
    }

    #[test]
    fn null_details_read_as_none() {
        let mut r = rec();
        r.transcript = vec![Line::new(0, 1, "x")];
        r.markers = vec![1];
        let d = o(
            json!({"name":"Talk","transcript":null,"markers":null,"author":null,"device":null,"place":null,"format":null}),
        );
        let r = r.with_details(&d);
        assert!(r.transcript.is_empty() && r.markers.is_empty());
        assert_eq!(
            (
                r.author.as_str(),
                r.device.as_str(),
                r.place.as_str(),
                r.format.as_str()
            ),
            ("", "", "", "")
        );
    }

    #[test]
    fn what_was_sent_comes_back_the_same() {
        let mut r = rec();
        r.transcript = vec![Line::new(0, 900, "Hello")];
        r.markers = vec![500];
        let text = Value::Object(r.for_server()).to_string();
        let back = rec().with_details(&json::object(&text).unwrap());
        assert_eq!(back.transcript, r.transcript);
        assert_eq!(back.markers, r.markers);
        assert_eq!(back.format, "wav");
    }

    #[test]
    fn details_are_checked_and_unknown_ones_kept() {
        let d = o(json!({
            "name": "  ", "starred": "true", "note": "n".repeat(3000), "markers": [5, -1, 5, 2, "7"],
            "format": "ogg", "rate": 9_999_999, "channels": -3, "place": "91,0", "named": false, "colour": "red"
        }));
        let r = rec().with_details(&d);
        assert_eq!(r.name, "Talk");
        assert!(r.starred);
        assert_eq!(r.note.chars().count(), MAX_NOTE);
        assert_eq!(r.markers, vec![2, 5, 7]);
        assert_eq!((r.format.as_str(), r.rate, r.channels), ("", 384_000, 0));
        assert_eq!(r.place, "");
        assert!(r.needs_name());
        assert_eq!(r.others["colour"], "red");
        let back = r.data();
        assert_eq!(back["colour"], "red");
        assert_eq!(back["named"], false);
        assert_eq!(safe_place(" -33.8688 , 151.20930 "), "-33.86880,151.20930");
        assert_eq!(safe_place("1,2,3"), "");
    }

    #[test]
    fn data_keeps_0_20_3s_order_and_leaves_out_what_it_hasnt() {
        let r = Recording::new("x", "A", "x.m4a", "m4a", 3, 4, 5);
        let d = r.data();
        let keys: Vec<&String> = d.keys().collect();
        assert_eq!(
            keys,
            ["name", "file", "ext", "seconds", "made", "size", "starred", "note"]
        );
        let mut named = r.clone();
        named.named = Some(true);
        assert!(!named.data().contains_key("named"));
    }

    #[test]
    fn the_next_free_name() {
        let names = ["Recording 1", "Recording 3", "Talk"];
        assert_eq!(next_name("Recording", names.iter().copied()), "Recording 4");
        let names = ["Recording 2", "Recording 3"];
        assert_eq!(next_name("Recording", names.iter().copied()), "Recording 4");
        assert_eq!(next_name("Recording", [].iter().copied()), "Recording 1");
    }

    #[test]
    fn its_kind() {
        let mut r = Recording::new("x", "A", "", "MP3", 0, 0, 0);
        assert_eq!(r.kind(), Some(Format::Mp3));
        r.format = "flac".into();
        assert_eq!(r.kind(), Some(Format::Flac));
    }
}
