//! The app's own file, both ways (0.20.3's `RecData`): `plenty-voice-recorder-YYYY-MM-DD-HHmm.zip` with each sound as
//! `recordings/<id>.<ext>` and `recordings.json` last (`{"app":"recorder","copy":…,"recordings":[…]}`, two-space
//! indent), any size (streamed, never held whole), the details at most 8 MB. A copy sent to someone (`copy: true`)
//! leaves out where it was made and arrives as a new recording of theirs. And Save recordings to a folder and Add
//! recordings from a folder: ordinary sound files plus `recordings.json`.

use std::io::{self, Read, Seek, Write};

use jiff::{tz::TimeZone, Timestamp};
use serde_json::{json, Value};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::json::{self, Obj};
use crate::library::{valid_id, Library};
use crate::recording::{self, file_name, safe_ext, Recording};
use crate::words;

/// The details file's name, in the zip and in a folder.
pub const LIST: &str = "recordings.json";
/// The most the details may be.
pub const MAX_LIST: u64 = 8 * 1024 * 1024;
/// Raw sound squeezes a lot (a lecture can halve): packed small. The rest is already squeezed: packed quickly.
const RAW: [&str; 5] = ["wav", "wave", "aif", "aiff", "pcm"];

fn local(ms: i64, tz: &TimeZone) -> jiff::civil::DateTime {
    Timestamp::from_millisecond(ms)
        .unwrap_or(Timestamp::UNIX_EPOCH)
        .to_zoned(tz.clone())
        .datetime()
}

/// The file's name: `plenty-voice-recorder-2026-12-15-0930.zip`.
pub fn file_name_for(now_ms: i64, tz: &TimeZone) -> String {
    format!(
        "plenty-voice-recorder-{}.zip",
        local(now_ms, tz).strftime("%Y-%m-%d-%H%M")
    )
}

/// One recording's entry in `recordings.json`: its details, its id and where its sound is.
pub fn entry(r: &Recording, audio: &str, copy: bool) -> Obj {
    let mut o = r.data();
    o.insert("id".into(), json!(r.id));
    o.insert("audio".into(), json!(audio));
    if copy {
        o.remove("place");
    }
    o
}

/// `recordings.json`'s text (two-space indent, as 0.20.3's `toString(2)`).
pub fn list_text(entries: Vec<Obj>, copy: bool) -> String {
    let top = json!({
        "app": "recorder",
        "copy": copy,
        "recordings": entries.into_iter().map(Value::Object).collect::<Vec<_>>(),
    });
    serde_json::to_string_pretty(&top).unwrap_or_default()
}

/// A backup's bin entries (0.20.3's bin file: `id`, `kind`, `title`, `detail`, `at`, `data`), beside the list. Older
/// builds read only the list and the sounds it names, so they pass over the bin.
pub const BIN_LIST: &str = "bin.json";
/// Where a backup keeps the bin's sound files: `bin/<its file in the bin>`.
pub const BIN_SOUNDS: &str = "bin/";

/// The recycle bin a backup carries: its entries as 0.20.3's bin file, and the names of its sound files.
#[derive(Debug, Clone, Default)]
pub struct BinPart {
    /// The entries' text.
    pub list: String,
    /// The bin's sound files to carry (plain names in the bin's folder).
    pub files: Vec<String>,
}

fn sound_options(ext: &str) -> SimpleFileOptions {
    let raw = RAW.contains(&ext.to_lowercase().as_str());
    SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(if raw { 9 } else { 1 }))
        .large_file(true)
}

/// Writes the zip: each recording's sound (read from `open`, which gives None for one whose sound isn't here: it's
/// left out), then the list. Returns how many went in.
pub fn pack<W: Write + Seek>(
    out: W,
    list: &[&Recording],
    copy: bool,
    open: impl FnMut(&Recording) -> Option<Box<dyn Read>>,
) -> io::Result<usize> {
    pack_with_bin(out, list, copy, open, None, |_| None)
}

/// Writes a backup's zip: as [`pack`], and the bin too (`bin`): each of its sound files (read from `open_bin`, which
/// gives None for one that isn't here: it's left out) as `bin/<name>`, and its entries as [`BIN_LIST`].
pub fn pack_with_bin<W: Write + Seek>(
    out: W,
    list: &[&Recording],
    copy: bool,
    mut open: impl FnMut(&Recording) -> Option<Box<dyn Read>>,
    bin: Option<&BinPart>,
    mut open_bin: impl FnMut(&str) -> Option<Box<dyn Read>>,
) -> io::Result<usize> {
    let mut z = ZipWriter::new(out);
    let mut entries = Vec::new();
    for r in list {
        let Some(mut sound) = open(r) else { continue };
        let name = format!("recordings/{}", file_name(&r.id, &r.ext));
        z.start_file(name.clone(), sound_options(&r.ext))
            .map_err(io::Error::other)?;
        io::copy(&mut sound, &mut z)?;
        entries.push(entry(r, &name, copy));
    }
    if let Some(b) = bin {
        for f in &b.files {
            let Some(mut sound) = open_bin(f.as_str()) else {
                continue;
            };
            let ext = f.rsplit('.').next().unwrap_or_default();
            z.start_file(format!("{BIN_SOUNDS}{f}"), sound_options(ext))
                .map_err(io::Error::other)?;
            io::copy(&mut sound, &mut z)?;
        }
        z.start_file(
            BIN_LIST,
            SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
        )
        .map_err(io::Error::other)?;
        z.write_all(b.list.as_bytes())?;
    }
    let n = entries.len();
    // the list last: an import finds it, then takes each sound
    z.start_file(
        LIST,
        SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
    )
    .map_err(io::Error::other)?;
    z.write_all(list_text(entries, copy).as_bytes())?;
    z.finish().map_err(io::Error::other)?;
    Ok(n)
}

/// What's in a Plenty Voice Recorder file: whether it's a copy, and each recording's details with its sound's entry.
#[derive(Debug, Clone, PartialEq)]
pub struct Contents {
    /// Sent as a copy: each becomes a new recording here.
    pub copy: bool,
    /// Each recording's details and the zip entry of its sound.
    pub items: Vec<(Obj, String)>,
}

/// "That isn't a Plenty Voice Recorder file."
pub fn not_ours() -> String {
    words::w("rec_not_backup")
}

/// Reads the details of a zip (any size: only `recordings.json`, at most 8 MB, is read now).
pub fn contents<R: Read + Seek>(zip: &mut ZipArchive<R>) -> Result<Contents, String> {
    let text = {
        let f = zip.by_name(LIST).map_err(|_| not_ours())?;
        let mut s = String::new();
        f.take(MAX_LIST + 1)
            .read_to_string(&mut s)
            .map_err(|_| not_ours())?;
        if s.len() as u64 > MAX_LIST {
            return Err(not_ours());
        }
        s
    };
    let top = json::object(&text).ok_or_else(not_ours)?;
    let Some(Value::Array(list)) = top.get("recordings") else {
        return Err(not_ours());
    };
    let items = list
        .iter()
        .filter_map(Value::as_object)
        .filter_map(|o| {
            let audio = json::text(o, "audio");
            (audio.starts_with("recordings/") && !audio.contains("..")).then(|| (o.clone(), audio))
        })
        .collect();
    Ok(Contents {
        copy: json::flag(&top, "copy"),
        items,
    })
}

/// A recording to add from a file's or folder's details, once its sound is here (`size` bytes, `seconds_of_file`
/// read from the sound when the details lack it, `modified` its file time). None when it's already here (the same
/// id, or the same name, time and length). A copy, or an id that isn't one of ours, gets `new_id`. The logic moves
/// the sound to the returned recording's `file`, then puts it in the library.
#[allow(clippy::too_many_arguments)]
pub fn to_add(
    lib: &Library,
    o: &Obj,
    copy: bool,
    new_id: &str,
    seconds_of_file: Option<i64>,
    modified: i64,
    size: i64,
) -> Option<Recording> {
    let given = json::text(o, "id");
    let id = if copy || !valid_id(&given) {
        new_id.to_string()
    } else {
        given
    };
    let seconds = Some(json::int(o, "seconds"))
        .filter(|s| *s > 0)
        .or(seconds_of_file)
        .unwrap_or(0);
    let mut name = recording::clean_name(&json::text(o, "name"));
    if name.is_empty() {
        name = lib.next_name(&words::w("rec_recording_word"));
    }
    let made = Some(json::long_or(o, "made", 0))
        .filter(|m| *m > 0)
        .unwrap_or(modified);
    let all = lib.all();
    if lib.raw().iter().any(|r| r.id == id)
        || all
            .iter()
            .any(|r| r.name == name && r.made == made && r.seconds == seconds)
    {
        return None;
    }
    let ext = safe_ext(&json::text_or(o, "ext", "m4a"));
    let base = Recording::new(&id, &name, &file_name(&id, &ext), &ext, seconds, made, size);
    let mut r = base.with_details(o);
    r.name = name;
    Some(r)
}

/// "Added 3 recordings."
pub fn added_words(n: i64) -> String {
    words::fill("rec_imported", &[&words::count("rec_recordings", n)])
}

/// The folder Save recordings to a folder makes: "Voice recordings 2026-12-15 0930".
pub fn folder_name(now_ms: i64, tz: &TimeZone) -> String {
    words::fill(
        "rec_folder_name",
        &[&local(now_ms, tz).strftime("%Y-%m-%d %H%M").to_string()],
    )
}

/// The sound files' names in a saved folder, in order: "<name> (2026-12-15 0930).m4a", characters folders can't
/// take as "_", at most 60 of the name, "Recording" for a blank one, and " #2", " #3" for repeats (any case).
pub fn folder_file_names(list: &[&Recording], tz: &TimeZone) -> Vec<String> {
    let mut used: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for r in list {
        let day = local(r.made, tz).strftime("%Y-%m-%d %H%M").to_string();
        let cleaned: String = r
            .name
            .chars()
            .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
            .take(60)
            .collect();
        let cleaned = if cleaned.trim().is_empty() {
            "Recording".to_string()
        } else {
            cleaned
        };
        let start = format!("{cleaned} ({day})");
        let mut base = start.clone();
        let mut n = 2;
        while used.contains(&format!("{base}.{}", r.ext).to_lowercase()) {
            base = format!("{start} #{n}");
            n += 1;
        }
        let name = format!("{base}.{}", r.ext);
        used.push(name.to_lowercase());
        out.push(name);
    }
    out
}

/// A sound file found in a folder being added, without details: named after the file. None when it isn't a sound
/// file we know (its ending).
pub fn details_for_file(file: &str, modified: i64) -> Option<Obj> {
    let (stem, ext) = file.rsplit_once('.')?;
    let ext = ext.to_lowercase();
    if safe_ext(&ext) != ext {
        return None;
    }
    let mut o = Obj::new();
    o.insert("name".into(), json!(stem));
    o.insert("ext".into(), json!(ext));
    o.insert("made".into(), json!(modified));
    Some(o)
}

/// A saved folder's `recordings.json` read into each sound's details by its file name (at most 8 MB; anything odd
/// gives none, and the files are added by their names).
pub fn folder_details(text: &str) -> Vec<(String, Obj)> {
    if text.len() as u64 > MAX_LIST {
        return Vec::new();
    }
    let Some(top) = json::object(text) else {
        return Vec::new();
    };
    json::objects(&top, "recordings")
        .into_iter()
        .filter_map(|o| {
            let a = json::text(o, "audio");
            (!a.is_empty()).then(|| (a, o.clone()))
        })
        .collect()
}

#[cfg(test)]
mod tests;
