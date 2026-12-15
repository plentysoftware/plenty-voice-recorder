//! One round with Plenty Connect (0.20.3's `RecSync`, protocol v1, nothing new on the server): first each changed
//! recording's sound goes up as a file (through the encrypted link, in 4 MB pieces that carry on after a dropped
//! connection, up to 4 GB less a byte; one that won't go doesn't hold up the rest), then the records in batches
//! (a clash with another device's change is merged detail by detail and sent again on the second pass; someone
//! else's id gets a new one; what the server didn't keep is said by name), then the changes from your other devices
//! and the household's shared recordings come down (their sound comes when one is played). This phone only never
//! goes; the place goes only to your own server copy. The network is reached only through [`Server`].

use std::path::Path;

use recorder::json::{self, Obj};
use recorder::library::FileJob;
use recorder::recording::{safe_hash, Recording};
use recorder::sync::{self as rules, Outcome, COLLECTION, MAX_UPLOAD};
use recorder::words::w;
use serde_json::{json, Value};

use crate::state::Rec;
use crate::Phone;

/// A problem the server or the connection gave: its code (`unreachable`, `not-joined`, `full`…) and its words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The code.
    pub code: String,
    /// Plain words.
    pub words: String,
}

impl Problem {
    /// A problem.
    pub fn new(code: &str, words: &str) -> Problem {
        Problem {
            code: code.into(),
            words: words.into(),
        }
    }

    fn stops_the_round(&self) -> bool {
        self.code == "unreachable" || self.code == "not-joined"
    }
}

/// The server, as a round needs it (plenty-sync's `Client` on the phone, a fake in tests).
pub trait Server {
    /// A signed call.
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, Problem>;
    /// A file up, of any size, carrying on where an earlier try stopped: its hash as the server names it.
    fn upload_file(&self, path: &Path, size: u64, mime: &str) -> Result<String, Problem>;
    /// A file down into `to` (checked against its hash): its size.
    fn download_file(&self, hash: &str, to: &Path) -> Result<u64, Problem>;
    /// Your person id.
    fn person(&self) -> Option<String>;
    /// The server's own words for an error code in an answer (Plenty Core's `ConnectProblem`).
    fn problem_words(&self, result: &Obj, code: &str) -> String {
        json::text_or(result, "message", code)
    }
}

/// This app's own notes about Plenty Connect (beside the store): where the pull is up to, and the pull from the
/// start done once (0.20.3's `pulled_v02`).
pub const STATE: &str = "recorder-connect.json";

fn state(rec: &Rec) -> Obj {
    std::fs::read_to_string(rec.store_dir.join(STATE))
        .ok()
        .and_then(|t| json::object(&t))
        .unwrap_or_default()
}

fn save_state(rec: &Rec, s: &Obj) {
    let _ = std::fs::write(
        rec.store_dir.join(STATE),
        Value::Object(s.clone()).to_string(),
    );
}

/// The takeover carried 0.20.3's pull over: whether it had pulled from the start (else the first pull starts over),
/// and where it got to (`plenty_connect_pull`'s `recorder`), so nothing is pulled twice.
pub fn taken_over(rec: &Rec, pulled_from_start: bool, since: i64) {
    let mut s = state(rec);
    s.insert(rules::PULLED_FLAG.into(), json!(pulled_from_start));
    if pulled_from_start && since > 0 {
        s.insert("since".into(), json!(since));
    }
    save_state(rec, &s);
}

fn results(answer: &Value) -> Vec<Obj> {
    answer
        .get("results")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|v| v.as_object().cloned().unwrap_or_default())
                .collect()
        })
        .unwrap_or_default()
}

fn mime_of(r: &Recording) -> &'static str {
    r.kind().unwrap_or(recorder::format::Format::M4a).mime()
}

fn sounds_up(rec: &mut Rec, server: &dyn Server) -> Result<Option<Problem>, Problem> {
    let mut first = None;
    let todo: Vec<Recording> = rules::sounds_to_send(&rec.lib)
        .into_iter()
        .cloned()
        .collect();
    for r in todo {
        let Some(path) = rec.folders.sound(&r.file).filter(|p| p.exists()) else {
            continue;
        };
        let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        if size > MAX_UPLOAD {
            continue;
        }
        match server.upload_file(&path, size, mime_of(&r)) {
            Ok(hash) => {
                let hash = safe_hash(&hash);
                if !hash.is_empty() {
                    rec.lib.set_hash(&r.id, &hash);
                }
            }
            Err(p) if p.stops_the_round() => return Err(p),
            Err(p) => {
                if first.is_none() {
                    first = Some(p);
                }
            }
        }
    }
    Ok(first)
}

fn records_up(
    rec: &mut Rec,
    phone: &dyn Phone,
    server: &dyn Server,
    not_kept: &mut Vec<String>,
) -> Result<bool, Problem> {
    let mut start_over = false;
    for pass in 0..2 {
        let todo: Vec<Recording> = rules::records_to_send(&rec.lib)
            .into_iter()
            .cloned()
            .collect();
        let refs: Vec<&Recording> = todo.iter().collect();
        for batch in rules::batches(&refs) {
            let body = rules::body(&batch, pass == 1);
            let answer = server.call("POST", "/api/v1/sync", Some(&body))?;
            for (r, result) in batch.iter().zip(results(&answer)) {
                let new_id = phone.new_id();
                let outcome = rules::answer(&mut rec.lib, r, &result, &new_id, |o, c| {
                    server.problem_words(o, c)
                });
                match outcome {
                    Outcome::Merged(jobs) => {
                        rec.folders.apply(&jobs);
                    }
                    Outcome::Refused => start_over = true,
                    Outcome::NotKept(words) => {
                        if pass == 0 {
                            not_kept.push(words);
                        }
                    }
                    Outcome::Sent | Outcome::Rekeyed(_) | Outcome::Nothing => {}
                }
            }
        }
    }
    Ok(start_over)
}

/// The most pages one pull takes.
pub const MAX_PAGES: usize = 100;

fn pull(
    rec: &mut Rec,
    phone: &dyn Phone,
    server: &dyn Server,
    st: &mut Obj,
) -> Result<(), Problem> {
    let me = server.person();
    for _ in 0..MAX_PAGES {
        let since = json::long_or(st, "since", 0);
        let answer = server.call(
            "GET",
            &format!("/api/v1/sync?c={COLLECTION}&since={since}&limit=500"),
            None,
        )?;
        let changes = answer
            .get("changes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let now = phone.now_ms();
        let mut jobs: Vec<FileJob> = Vec::new();
        for ch in changes {
            let Some(c) = ch.as_object() else { continue };
            if json::text_or(c, "c", COLLECTION) != COLLECTION {
                continue;
            }
            let id = json::text(c, "id");
            if !recorder::library::valid_id(&id) {
                continue;
            }
            let owner = rules::owner_here(&json::text(c, "owner"), me.as_deref());
            jobs.extend(rec.lib.from_server(
                &id,
                json::long_or(c, "rev", 0),
                json::flag(c, "deleted"),
                c.get("data").and_then(Value::as_object),
                &owner,
                &json::text_or(c, "share", "private"),
                now,
            ));
        }
        rec.folders.apply(&jobs);
        let until = answer.get("until").and_then(Value::as_i64).unwrap_or(since);
        st.insert("since".into(), json!(until));
        let more = answer.get("more").and_then(Value::as_bool) == Some(true) && until > since;
        if !more {
            break;
        }
    }
    Ok(())
}

/// One whole round. Gives back the first problem in words (a sound that wouldn't go, or the recordings the server
/// didn't keep, by name, "and how many more"), the rest still went; an error when the round couldn't run.
pub fn round(
    rec: &mut Rec,
    phone: &dyn Phone,
    server: &dyn Server,
) -> Result<Option<String>, Problem> {
    let mut st = state(rec);
    if !json::flag(&st, rules::PULLED_FLAG) {
        st.insert("since".into(), json!(0));
        st.insert(rules::PULLED_FLAG.into(), json!(true));
    }
    let result = (|| -> Result<Option<String>, Problem> {
        let sound_problem = sounds_up(rec, server)?;
        let mut not_kept = Vec::new();
        if records_up(rec, phone, server, &mut not_kept)? {
            st.insert("since".into(), json!(0));
        }
        pull(rec, phone, server, &mut st)?;
        Ok(match sound_problem {
            Some(p) => Some(p.words),
            None => rules::not_kept_words(&not_kept),
        })
    })();
    let now = phone.now_ms();
    let _ = rec.save(now);
    st.insert("last".into(), json!(now));
    save_state(rec, &st);
    result
}

/// When the last round finished (0 for never).
pub fn last_round(rec: &Rec) -> i64 {
    json::long_or(&state(rec), "last", 0)
}

/// A recording that's only on the server: its sound fetched now (big ones in pieces, straight to a file, checked
/// against its hash). Call away from the screen's thread.
pub fn fetch_sound(rec: &mut Rec, server: &dyn Server, id: &str, now: i64) -> Result<(), String> {
    let r = rec
        .lib
        .get(id)
        .cloned()
        .ok_or_else(|| w("rec_cant_fetch"))?;
    let hash = match safe_hash(&r.hash) {
        h if !h.is_empty() => h,
        _ => safe_hash(&r.sha),
    };
    if hash.is_empty() {
        return Err(w("rec_cant_fetch"));
    }
    let safe: String =
        r.id.chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .take(60)
            .collect();
    let tmp = rec.folders.recordings.join(format!("fetch-{safe}"));
    let size = match server.download_file(&hash, &tmp) {
        Ok(s) => s,
        Err(_) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(w("rec_cant_fetch"));
        }
    };
    let name = rec
        .lib
        .got_audio_file(id)
        .ok_or_else(|| w("rec_cant_fetch"))?;
    let dest = rec
        .folders
        .sound(&name)
        .ok_or_else(|| w("rec_cant_fetch"))?;
    std::fs::rename(&tmp, &dest).map_err(|_| w("rec_cant_fetch"))?;
    rec.lib
        .sound_placed(id, &name, i64::try_from(size).unwrap_or(0));
    rec.save(now)
}

/// Left the server: what came from it goes (its sounds too), what's yours stays, and the pull starts over.
pub fn left(rec: &mut Rec, now: i64) {
    let theirs: Vec<String> = rec
        .lib
        .raw()
        .iter()
        .filter(|r| r.theirs())
        .filter_map(|r| rec.folders.sound(&r.file).map(|_| r.file.clone()))
        .collect();
    rec.lib.forget_server();
    rec.folders
        .apply(&theirs.into_iter().map(FileJob::Delete).collect::<Vec<_>>());
    let _ = rec.save(now);
    let mut st = state(rec);
    st.insert("since".into(), json!(0));
    st.insert("last".into(), json!(0));
    save_state(rec, &st);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI64, Ordering};
    use std::sync::Mutex;

    struct P(AtomicI64);
    impl Phone for P {
        fn now_ms(&self) -> i64 {
            1_765_000_000_000
        }
        fn new_id(&self) -> String {
            format!("new-{}", self.0.fetch_add(1, Ordering::SeqCst))
        }
        fn platform_writer(
            &self,
            _p: &Path,
            _f: recorder::format::Format,
            _r: u32,
            _c: u16,
            _b: u32,
        ) -> Result<Box<dyn plenty_audio::SoundWriter>, String> {
            Err("no".into())
        }
        fn model(&self) -> String {
            String::new()
        }
    }

    #[derive(Default)]
    struct Fake {
        sent: Mutex<Vec<Value>>,
        uploads: Mutex<Vec<String>>,
        pulls: Mutex<Vec<String>>,
        full: bool,
    }

    impl Server for Fake {
        fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, Problem> {
            if method == "POST" {
                let b = body.cloned().unwrap_or_default();
                self.sent.lock().unwrap().push(b.clone());
                let results: Vec<Value> = b["changes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|c| match c["id"].as_str().unwrap() {
                        "theirs-taken" => json!({"error": "taken"}),
                        "big" => json!({"error": "too-big"}),
                        _ => json!({"ok": true, "rev": 7}),
                    })
                    .collect();
                return Ok(json!({ "results": results }));
            }
            self.pulls.lock().unwrap().push(path.to_string());
            if path.contains("since=0") {
                Ok(json!({"changes": [
                    {"c": "recordings", "id": "h-1", "rev": 3, "owner": "sam", "share": "household:view",
                     "data": {"name": "Sam's talk", "file": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA", "ext": "m4a", "seconds": 60, "made": 5, "place": "1,2"}},
                ], "until": 9, "more": false}))
            } else {
                Ok(json!({"changes": [], "until": 9}))
            }
        }
        fn upload_file(&self, path: &Path, _size: u64, mime: &str) -> Result<String, Problem> {
            if self.full {
                return Err(Problem::new("full", "Your space on the server is full."));
            }
            self.uploads.lock().unwrap().push(format!(
                "{} {mime}",
                path.file_name().unwrap().to_string_lossy()
            ));
            Ok("BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB".into())
        }
        fn download_file(&self, _hash: &str, to: &Path) -> Result<u64, Problem> {
            std::fs::write(to, b"sound from the server").unwrap();
            Ok(21)
        }
        fn person(&self) -> Option<String> {
            Some("me".into())
        }
    }

    fn mine(rec: &mut Rec, id: &str) {
        let r = Recording::new(id, id, &format!("{id}.m4a"), "m4a", 3, 9, 10);
        rec.lib.put(r);
        std::fs::write(rec.folders.recordings.join(format!("{id}.m4a")), b"x").unwrap();
    }

    #[test]
    fn sounds_go_first_then_records_then_the_household_comes_down() {
        let d = tempfile::tempdir().unwrap();
        let mut rec = Rec::open(d.path()).unwrap();
        mine(&mut rec, "a-1");
        mine(&mut rec, "local-1");
        rec.lib.set_place("local-1", "private", true);
        let server = Fake::default();
        let phone = P(AtomicI64::new(1));
        assert_eq!(round(&mut rec, &phone, &server).unwrap(), None);
        assert_eq!(
            *server.uploads.lock().unwrap(),
            vec!["a-1.m4a audio/mp4".to_string()]
        );
        let sent = server.sent.lock().unwrap();
        let ids: Vec<&str> = sent[0]["changes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["a-1"], "this phone only never goes");
        assert_eq!(sent[0]["lastWins"], false);
        let a = rec.lib.get("a-1").unwrap();
        assert_eq!((a.rev, a.dirty), (7, false));
        let h = rec.lib.get("h-1").unwrap();
        assert_eq!(
            (h.owner.as_str(), h.name.as_str(), h.file.as_str()),
            ("sam", "Sam's talk", "")
        );
        assert!(
            server.pulls.lock().unwrap()[0].contains("since=0"),
            "from the start, once"
        );
        // its sound when it's played
        fetch_sound(&mut rec, &server, "h-1", 1).unwrap();
        assert!(rec.sound("h-1").is_some());
        // a second round pulls from where it got to
        round(&mut rec, &phone, &server).unwrap();
        assert!(server.pulls.lock().unwrap()[1].contains("since=9"));
        assert!(last_round(&rec) > 0);
        left(&mut rec, 2);
        assert!(
            rec.lib.get("h-1").is_none(),
            "someone else's goes when you leave"
        );
        assert!(rec.lib.get("a-1").is_some());
    }

    #[test]
    fn a_full_server_is_said_and_the_rest_carries_on() {
        let d = tempfile::tempdir().unwrap();
        let mut rec = Rec::open(d.path()).unwrap();
        mine(&mut rec, "a-1");
        let server = Fake {
            full: true,
            ..Fake::default()
        };
        let phone = P(AtomicI64::new(1));
        let said = round(&mut rec, &phone, &server).unwrap();
        assert_eq!(said.as_deref(), Some("Your space on the server is full."));
        assert!(
            server.sent.lock().unwrap().is_empty(),
            "its record waits for its sound"
        );
        assert!(rec.lib.get("h-1").is_some(), "the pull still ran");
    }
}
