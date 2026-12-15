//! Plenty Connect's round for recordings (0.20.3's `RecSync`), as plain rules: which sounds go up first, which
//! records go and in what batches, the change each sends, what each answer means (taken, merged, refused, too big),
//! and the words for what the server didn't keep. And the other-device sync's records (0.20.3's `RecPhoneSync`):
//! the same details, naming the sound by its SHA-256. The logic does the calls.

use serde_json::{json, Value};

use crate::format::Format;
use crate::json::{self, Obj};
use crate::library::{FileJob, Library};
use crate::merge;
use crate::recording::{safe_ext, safe_hash, Recording};
use crate::words;

/// The collection on Plenty Connect.
pub const COLLECTION: &str = "recordings";
/// The pull's name on the phone (0.20.3's `ConnectPull(…, "recorder")`), so nothing is pulled twice.
pub const PULL_NAME: &str = "recorder";
/// The flag 0.20.3 set once it had pulled from the start (`plenty_recorder_sync`).
pub const PULLED_FLAG: &str = "pulled_v02";
/// The most the server takes for one file (4 GB less a byte).
pub const MAX_UPLOAD: u64 = 4 * 1024 * 1024 * 1024 - 1;
/// The most changes in one request.
pub const MAX_BATCH: usize = 200;
/// The most bytes (about) in one request, well under the server's 8 MB.
pub const MAX_BATCH_BYTES: u64 = 4_000_000;
/// Rounds at most once a minute unless asked.
pub const EVERY_MS: i64 = 60 * 1000;

/// Whose recordings may go to your other devices: yours, not deleted, not this phone only.
pub fn mine(r: &Recording) -> bool {
    !r.deleted && !r.theirs() && !r.local
}

/// The recordings whose sound goes up first (yours, changed, not this phone only, not yet on the server, with a
/// file here). The logic leaves out files over [`MAX_UPLOAD`].
pub fn sounds_to_send(lib: &Library) -> Vec<&Recording> {
    lib.raw()
        .iter()
        .filter(|r| {
            r.dirty
                && !r.deleted
                && !r.local
                && !r.theirs()
                && r.hash.is_empty()
                && !r.file.is_empty()
        })
        .collect()
}

/// The records to send: changed, and either deleted, with their sound up, or this phone only after being up
/// (taken off the server). One that was always this phone only never goes.
pub fn records_to_send(lib: &Library) -> Vec<&Recording> {
    lib.raw()
        .iter()
        .filter(|r| {
            r.dirty
                && (r.deleted || !r.hash.is_empty() || (r.local && r.rev > 0))
                && !(r.local && r.rev == 0)
        })
        .collect()
}

/// About how many bytes a record is, for batching.
pub fn size_guess(r: &Recording) -> u64 {
    let chars = |s: &str| s.chars().count() as u64;
    300 + chars(&r.name)
        + chars(&r.note)
        + r.transcript
            .iter()
            .map(|l| chars(&l.text) * 3 + 30)
            .sum::<u64>()
        + r.markers.len() as u64 * 12
}

/// The records in groups the server takes in one go: at most [`MAX_BATCH`] and about [`MAX_BATCH_BYTES`].
pub fn batches<'a>(list: &[&'a Recording]) -> Vec<Vec<&'a Recording>> {
    let mut out = Vec::new();
    let mut cur: Vec<&Recording> = Vec::new();
    let mut size = 0u64;
    for r in list {
        let bytes = size_guess(r);
        if !cur.is_empty() && (cur.len() >= MAX_BATCH || size + bytes > MAX_BATCH_BYTES) {
            out.push(std::mem::take(&mut cur));
            size = 0;
        }
        cur.push(r);
        size += bytes;
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// One change for `/api/v1/sync`: only the owner says who it's shared with; this phone only goes as a delete.
pub fn change(r: &Recording) -> Value {
    let mut c = Obj::new();
    c.insert("c".into(), json!(COLLECTION));
    c.insert("id".into(), json!(r.id));
    c.insert("base".into(), json!(r.rev));
    if !r.theirs() {
        c.insert("share".into(), json!(r.share));
    }
    c.insert("deleted".into(), json!(r.deleted || r.local));
    if !r.deleted && !r.local {
        c.insert("data".into(), Value::Object(r.for_server()));
    }
    Value::Object(c)
}

/// A request's body: the second pass sends what was merged, on top of the server's copy (`lastWins`).
pub fn body(batch: &[&Recording], second_pass: bool) -> Value {
    json!({
        "lastWins": second_pass,
        "changes": batch.iter().map(|r| change(r)).collect::<Vec<_>>(),
    })
}

/// What an answer meant, for the logic to act on.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Taken.
    Sent,
    /// Changed on another phone too: merged (or a delete won), to go again.
    Merged(Vec<FileJob>),
    /// A change to someone else's recording was refused: the pull starts again from the beginning.
    Refused,
    /// Yours, but the server has that id as someone else's: a new id, to go again.
    Rekeyed(String),
    /// Not kept, in these words (for the Plenty Connect page).
    NotKept(String),
    /// Nothing to do (no answer for it).
    Nothing,
}

/// Acts on the server's answer to one change. `sent` is the data that went (its text, the base after); `problem`
/// gives the server's own words for an error code (Plenty Core's `ConnectProblem`), if any.
pub fn answer(
    lib: &mut Library,
    r: &Recording,
    result: &Obj,
    new_id: &str,
    problem: impl Fn(&Obj, &str) -> String,
) -> Outcome {
    let sent = Value::Object(r.for_server()).to_string();
    let error = json::text(result, "error");
    if json::flag(result, "ok") {
        let rev = match result.get("rev") {
            Some(v) => json::number_of(v).map(|f| f as i64).unwrap_or(r.rev),
            None => r.rev,
        };
        lib.mark_sent(&r.id, rev, &r.hash, &sent);
        return Outcome::Sent;
    }
    if json::flag(result, "conflict") {
        let current = result.get("current").and_then(Value::as_object);
        return Outcome::Merged(clash(lib, r, current, &sent));
    }
    if r.theirs() {
        lib.refused(&r.id);
        return Outcome::Refused;
    }
    match error.as_str() {
        "taken" | "bad" => match lib.rekey(&r.id, new_id) {
            Some(id) => Outcome::Rekeyed(id),
            None => Outcome::Nothing,
        },
        "too-big" => Outcome::NotKept(words::fill("rec_record_too_big", &[&r.name])),
        "full" => Outcome::NotKept(words::fill("rec_server_full", &[&r.name])),
        "" => Outcome::Nothing,
        code => {
            let why = problem(result, code);
            Outcome::NotKept(if r.name.trim().is_empty() {
                why
            } else {
                words::fill("rec_sync_named", &[&r.name, &why])
            })
        }
    }
}

/// The server had a newer copy than this phone's change was made on: merge, or let a delete win.
pub fn clash(lib: &mut Library, r: &Recording, current: Option<&Obj>, sent: &str) -> Vec<FileJob> {
    let rev = current
        .and_then(|c| c.get("rev"))
        .and_then(json::number_of)
        .map(|f| f as i64)
        .unwrap_or(0);
    let gone_there = current.is_none_or(|c| json::flag(c, "deleted"));
    if r.deleted || r.local {
        // deleted (or taken off the server) here: that goes, on top of whatever the server has
        lib.mark_rev(&r.id, rev);
        return Vec::new();
    }
    if gone_there {
        if current.is_some() {
            // deleted on another phone while it was changed here: deleted it stays (that phone's bin has it)
            return lib.from_server(&r.id, rev, true, None, "", "private", 0);
        }
        // not on the server at all: sent again as new
        lib.mark_rev(&r.id, 0);
        return Vec::new();
    }
    let Some(theirs) = current
        .and_then(|c| c.get("data"))
        .and_then(Value::as_object)
    else {
        return Vec::new();
    };
    let base = if r.base.is_empty() {
        None
    } else {
        json::object(&r.base)
    };
    let ours = json::object(sent).unwrap_or_default();
    let merged = merge::merge(base.as_ref(), &ours, theirs);
    lib.merged(
        &r.id,
        &merged,
        rev,
        &Value::Object(theirs.clone()).to_string(),
    );
    Vec::new()
}

/// The first recording the server didn't keep, by name, and how many more.
pub fn not_kept_words(not_kept: &[String]) -> Option<String> {
    let first = not_kept.first()?;
    let more = not_kept.len() as i64 - 1;
    if more == 0 {
        Some(first.clone())
    } else {
        Some(format!("{first} {}", words::count("rec_sync_more", more)))
    }
}

/// Who a pulled change belongs to here: "" for yours (or when this phone doesn't know who it is).
pub fn owner_here(owner: &str, me: Option<&str>) -> String {
    match me {
        Some(m) if m != owner => owner.to_string(),
        _ => String::new(),
    }
}

/// A recording as it goes to your other device: what Plenty Connect gets, naming its sound by its SHA-256, and its
/// id. None until its SHA-256 is known.
pub fn phone_data(r: &Recording, sha: &str) -> Option<Obj> {
    let sha = safe_hash(sha);
    if sha.is_empty() {
        return None;
    }
    let mut o = r.data();
    o.insert("file".into(), json!(sha));
    o.insert("id".into(), json!(r.id));
    Some(o)
}

/// The sound a record from another device names: its SHA-256, its size (or -1), and its type.
pub fn file_of(data: &Obj) -> Option<(String, i64, &'static str)> {
    let sha = safe_hash(&json::text(data, "file"));
    if sha.is_empty() {
        return None;
    }
    let size = json::long_or(data, "size", -1);
    let size = if size > 0 { size } else { -1 };
    let ext = safe_ext(&json::text(data, "ext"));
    let mime = Format::of_ext(&ext).unwrap_or(Format::M4a).mime();
    Some((sha, size, mime))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcript::Line;

    const TODAY: &str = include_str!("../testdata/recordings.json");

    fn o(v: Value) -> Obj {
        v.as_object().cloned().unwrap()
    }

    fn no_words(_: &Obj, code: &str) -> String {
        format!("({code})")
    }

    #[test]
    fn what_goes_up_and_in_what_order() {
        let mut l = Library::from_json(TODAY);
        let mut new = Recording::new("n-1", "New", "n-1.m4a", "m4a", 3, 9, 10);
        new.dirty = true;
        l.put(new);
        let sounds: Vec<&str> = sounds_to_send(&l).iter().map(|r| r.id.as_str()).collect();
        assert_eq!(
            sounds,
            ["e_5", "n-1"],
            "b-2 is this phone only, d-4 someone else's, the meeting already up"
        );
        let records: Vec<&str> = records_to_send(&l).iter().map(|r| r.id.as_str()).collect();
        assert_eq!(
            records,
            ["c-3"],
            "the delete; nothing else has its sound up and is changed"
        );
        l.set_hash("n-1", "NNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNN");
        assert_eq!(records_to_send(&l).len(), 2);
    }

    #[test]
    fn a_change_says_what_0_20_3_said() {
        let l = Library::from_json(TODAY);
        let m = l.get("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60").unwrap();
        let c = change(m);
        assert_eq!(c["c"], "recordings");
        assert_eq!(c["base"], 7);
        assert_eq!(c["share"], "household:view");
        assert_eq!(c["deleted"], false);
        assert_eq!(c["data"]["place"], "-27.46980,153.02510");
        let theirs = change(l.get("d-4").unwrap());
        assert!(
            theirs.get("share").is_none(),
            "only the owner says who it's shared with"
        );
        assert!(theirs["data"].get("place").is_none());
        let deleted = l.raw().iter().find(|r| r.id == "c-3").unwrap();
        let d = change(deleted);
        assert_eq!(d["deleted"], true);
        assert!(d.get("data").is_none());
        let b = body(&[deleted], true);
        assert_eq!(b["lastWins"], true);
        assert_eq!(b["changes"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn batches_stay_small() {
        let many: Vec<Recording> = (0..450)
            .map(|i| Recording::new(&i.to_string(), "x", "", "m4a", 1, 1, 1))
            .collect();
        let refs: Vec<&Recording> = many.iter().collect();
        let b = batches(&refs);
        assert_eq!(b.iter().map(Vec::len).collect::<Vec<_>>(), [200, 200, 50]);
        let mut long = Recording::new("t", "x", "", "m4a", 1, 1, 1);
        long.transcript = (0..4000)
            .map(|i| Line::new(i, i, &"y".repeat(400)))
            .collect();
        let refs = vec![&long, &long, &many[0]];
        assert_eq!(batches(&refs).len(), 3, "each long transcript on its own");
    }

    #[test]
    fn answers() {
        let mut l = Library::from_json(TODAY);
        let e = l.get("e_5").unwrap().clone();
        assert_eq!(
            answer(&mut l, &e, &o(json!({"ok":true,"rev":2})), "x", no_words),
            Outcome::Sent
        );
        let e2 = l.get("e_5").unwrap();
        assert!(!e2.dirty && e2.rev == 2 && e2.base.contains("Shopping list"));

        let m = l
            .get("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60")
            .unwrap()
            .clone();
        assert_eq!(
            answer(&mut l, &m, &o(json!({"error":"taken"})), "fresh", no_words),
            Outcome::Rekeyed("fresh".into())
        );
        let f = l.get("fresh").unwrap().clone();
        assert_eq!(
            answer(&mut l, &f, &o(json!({"error":"too-big"})), "x", no_words),
            Outcome::NotKept("“Team meeting” has too long a transcript for your server to keep (6 MB at most for one recording). Shorten its transcript and it will sync.".into())
        );
        assert_eq!(
            answer(
                &mut l,
                &f,
                &o(json!({"error":"private-only"})),
                "x",
                no_words
            ),
            Outcome::NotKept("“Team meeting”: (private-only)".into())
        );
        let theirs = l.get("d-4").unwrap().clone();
        assert_eq!(
            answer(
                &mut l,
                &theirs,
                &o(json!({"error":"forbidden"})),
                "x",
                no_words
            ),
            Outcome::Refused
        );
        assert_eq!(
            not_kept_words(&["A".into(), "B".into(), "C".into()]).unwrap(),
            "A (2 more recordings weren't kept either.)"
        );
        assert_eq!(not_kept_words(&["A".into()]).unwrap(), "A");
        assert_eq!(not_kept_words(&[]), None);
    }

    #[test]
    fn a_clash_merges_detail_by_detail() {
        let mut l = Library::from_json(TODAY);
        let mut m = l
            .get("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60")
            .unwrap()
            .clone();
        m.name = "Board meeting".into(); // renamed here
        l.put(m.clone());
        let mut theirs = Recording::new(
            "x",
            "Team meeting",
            "",
            "m4a",
            2538,
            1_765_675_800_000,
            40_612_345,
        )
        .data();
        theirs.insert(
            "file".into(),
            json!("AbCdEfGhIjKlMnOpQrStUvWxYz0123456789-_abcde"),
        );
        theirs.insert("starred".into(), json!(false)); // unstarred there
        theirs.insert("note".into(), json!("Minutes for Sam")); // the note changed there too, and here
        let result = o(json!({"conflict": true, "current": {"rev": 8, "data": theirs}}));
        assert!(matches!(
            answer(&mut l, &m, &result, "x", no_words),
            Outcome::Merged(_)
        ));
        let after = l.get(&m.id).unwrap();
        assert_eq!(after.name, "Board meeting");
        assert!(!after.starred, "unstarred there, untouched here: theirs");
        assert_eq!(
            after.note, "Budget for 2027\nSam, Lexi",
            "changed on both: this phone's"
        );
        assert_eq!((after.rev, after.dirty), (8, true));
        assert_eq!(
            after.transcript.len(),
            2,
            "kept from here: the server's copy had none and the base had none"
        );

        // deleted on another phone meanwhile: deleted it stays, its sound goes
        let e = l
            .get("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60")
            .unwrap()
            .clone();
        let jobs = clash(
            &mut l,
            &e,
            Some(&o(json!({"rev": 9, "deleted": true}))),
            "{}",
        );
        assert_eq!(jobs, [FileJob::Delete("rec-1765675800000.m4a".into())]);
        assert!(l.get(&e.id).is_none());
        // not on the server at all: new again
        let s = l.get("e_5").unwrap().clone();
        clash(&mut l, &s, None, "{}");
        assert_eq!(l.get("e_5").unwrap().rev, 0);
    }

    #[test]
    fn other_device_records() {
        let l = Library::from_json(TODAY);
        let m = l.get("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60").unwrap();
        assert!(mine(m) && !mine(l.get("b-2").unwrap()) && !mine(l.get("d-4").unwrap()));
        let sha = Library::known_sha(m);
        let d = phone_data(m, &sha).unwrap();
        assert_eq!(d["file"], "AbCdEfGhIjKlMnOpQrStUvWxYz0123456789-_abcde");
        assert_eq!(d["id"], "6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60");
        assert_eq!(
            d["place"], "-27.46980,153.02510",
            "your own devices get the place"
        );
        assert!(phone_data(m, "").is_none());
        assert_eq!(
            file_of(&d),
            Some((
                "AbCdEfGhIjKlMnOpQrStUvWxYz0123456789-_abcde".into(),
                40_612_345,
                "audio/mp4"
            ))
        );
        assert_eq!(owner_here("p_sam", Some("p_me")), "p_sam");
        assert_eq!(owner_here("p_me", Some("p_me")), "");
        assert_eq!(owner_here("p_sam", None), "");
    }
}
