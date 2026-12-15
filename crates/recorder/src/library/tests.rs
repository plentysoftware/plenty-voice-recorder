use super::*;
use serde_json::json;

const TODAY: &str = include_str!("../../testdata/recordings.json");

fn o(v: Value) -> Obj {
    v.as_object().cloned().unwrap()
}

fn lib() -> Library {
    Library::from_json(TODAY)
}

#[test]
fn todays_list_file_reads_as_it_is() {
    let l = lib();
    assert_eq!(
        l.raw().len(),
        5,
        "the entry without an id and the junk are left out"
    );
    let m = l.get("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60").unwrap();
    assert_eq!(m.name, "Team meeting");
    assert_eq!(
        m.file, "rec-1765675800000.m4a",
        "the sound stays where it is, under its own name"
    );
    assert_eq!(
        (m.seconds, m.made, m.size),
        (2538, 1_765_675_800_000, 40_612_345)
    );
    assert!(m.starred && !m.dirty && !m.local);
    assert_eq!(m.note, "Budget for 2027\nSam, Lexi");
    assert_eq!(m.transcript.len(), 2);
    assert_eq!(m.transcript[1], Line::new(4200, 9100, "First the budget."));
    assert_eq!(m.markers, [190_000, 724_000]);
    assert_eq!(
        (m.format.as_str(), m.rate, m.channels, m.bitrate),
        ("m4a", 44_100, 1, 128_000)
    );
    assert_eq!(m.device, "Pixel 9a · Phone's microphone");
    assert_eq!(m.place, "-27.46980,153.02510");
    assert_eq!((m.share.as_str(), m.rev), ("household:view", 7));
    assert!(m.base.contains("\"note\":\"\""));
    assert_eq!(m.named, None, "0.20.3's recordings count as named");

    let local = l.get("b-2").unwrap();
    assert!(local.local && local.dirty);
    assert!(
        l.get("c-3").is_none(),
        "deleted, waiting to tell the server"
    );
    assert!(l.raw().iter().any(|r| r.id == "c-3" && r.deleted));
    let theirs = l.get("d-4").unwrap();
    assert!(theirs.theirs() && theirs.file.is_empty());
    let odd = l.get("e_5").unwrap();
    assert_eq!(odd.seconds, 9);
    assert!(
        odd.starred && odd.dirty,
        "forgiving like org.json; no dirty means dirty"
    );
    assert_eq!(odd.others["colour"], "red");
    assert_eq!(odd.others["id2"], 1);
}

#[test]
fn written_back_it_reads_the_same_both_ways() {
    let l = lib();
    let text = l.to_json(true).to_string();
    assert_eq!(Library::from_json(&text), l);
    // every field 0.20.3 reads is there with its own name and kind
    let back: Value = serde_json::from_str(&text).unwrap();
    let first = back[0].as_object().unwrap();
    for k in [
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
        "id",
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
    ] {
        assert!(first.contains_key(k), "{k}");
    }
    assert!(
        first["seconds"].is_i64()
            && first["starred"].is_boolean()
            && first["transcript"][0][0].is_i64()
    );
    // without the sync notes, deleted ones go
    let plain = l.to_json(false);
    assert_eq!(plain.as_array().unwrap().len(), 4);
    assert!(!plain[0].as_object().unwrap().contains_key("rev"));
}

#[test]
fn newest_first_and_next_names() {
    let l = lib();
    let ids: Vec<&str> = l.all().iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        ["e_5", "6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60", "b-2", "d-4"]
    );
    assert_eq!(l.next_name("Recording"), "Recording 5");
}

#[test]
fn deleting_goes_to_the_bin_with_its_sound() {
    let mut l = lib();
    let (item, jobs) = l.delete("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60").unwrap();
    assert_eq!(item.kind, "recording");
    assert_eq!(item.line, "42:18");
    assert_eq!(
        jobs,
        [FileJob::ToBin(
            "rec-1765675800000.m4a".into(),
            "6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60.m4a".into()
        )]
    );
    let data = json::object(&item.data).unwrap();
    assert_eq!(data["binFile"], "6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60.m4a");
    assert_eq!(data["id"], "6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60");
    let gone = l.raw().iter().find(|r| r.id.starts_with("6f1c")).unwrap();
    assert!(
        gone.deleted && gone.dirty && gone.file.is_empty(),
        "the server is told"
    );
    // one never sent just goes
    l.delete("b-2").unwrap();
    assert!(l.raw().iter().all(|r| r.id != "b-2"));

    // and comes back whole
    let (id, jobs) = l.restore_from_bin(&item.data, true).unwrap();
    assert_eq!(
        jobs,
        [FileJob::FromBin(
            "6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60.m4a".into(),
            "6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60.m4a".into()
        )]
    );
    let r = l.get(&id).unwrap();
    assert_eq!(r.transcript.len(), 2);
    assert_eq!(r.markers, [190_000, 724_000]);
    assert_eq!(r.hash, "AbCdEfGhIjKlMnOpQrStUvWxYz0123456789-_abcde");
    assert!(r.dirty);
    // 0.20.3's own bin entry shape (no binFile, only on the server) still comes back, to be fetched
    let mut l2 = Library::new();
    let old = r#"{"name":"X","file":"ZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZ","ext":"mp3","seconds":61,"made":5,"size":9,"id":"c-3","binFile":""}"#;
    let (id, jobs) = l2.restore_from_bin(old, false).unwrap();
    assert!(jobs.is_empty());
    assert_eq!(l2.get(&id).unwrap().file, "");
    assert!(l2
        .restore_from_bin(r#"{"id":"q","ext":"m4a"}"#, false)
        .is_none());
}

#[test]
fn local_recordings_forget_the_servers_copy() {
    let mut l = lib();
    let mut r = l
        .get("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60")
        .unwrap()
        .clone();
    r.local = true;
    l.put(r);
    assert_eq!(
        l.get("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60").unwrap().hash,
        ""
    );
    l.set_place("e_5", "household:view", true);
    let e = l.get("e_5").unwrap();
    assert_eq!((e.share.as_str(), e.local), ("private", true));
}

#[test]
fn renaming_names_it() {
    let mut l = Library::new();
    let mut r = Recording::new("a", "Recording 1", "a.m4a", "m4a", 3, 1, 9);
    r.named = Some(false);
    l.put(r);
    assert!(l.get("a").unwrap().needs_name());
    assert!(l.rename("a", " Lecture\n"));
    let r = l.get("a").unwrap();
    assert_eq!((r.name.as_str(), r.named), ("Lecture", Some(true)));
    assert!(!r.data().contains_key("named"));
}

#[test]
fn rekeying_makes_it_new_and_private() {
    let mut l = lib();
    let id = l
        .rekey("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60", "new-1")
        .unwrap();
    let r = l.get(&id).unwrap();
    assert_eq!(
        (r.rev, r.share.as_str(), r.base.as_str()),
        (0, "private", "")
    );
    assert!(l.get("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60").is_none());
    assert_eq!(l.rekey("d-4", "x"), None, "someone else's never");
    assert_eq!(l.rekey("c-3", "y"), None, "a deleted one is dropped");
    assert!(l.raw().iter().all(|r| r.id != "c-3"));
}

#[test]
fn sent_and_merged() {
    let mut l = lib();
    l.mark_sent("e_5", 1, "", r#"{"name":"Shopping list"}"#);
    let e = l.get("e_5").unwrap();
    assert!(!e.dirty && e.rev == 1 && e.base == r#"{"name":"Shopping list"}"#);
    l.mark_sent("c-3", 4, "", "");
    assert!(
        l.raw().iter().all(|r| r.id != "c-3"),
        "a delete the server took is forgotten"
    );
    l.merged("e_5", &o(json!({"name":"Shopping","starred":true,"file":"QQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQ"})), 3, "{}");
    let e = l.get("e_5").unwrap();
    assert_eq!((e.name.as_str(), e.rev, e.dirty), ("Shopping", 3, true));
    assert_eq!(e.hash, "QQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQQ");
    l.refused("d-4");
    l.mark_rev("d-4", 9);
    assert_eq!(l.get("d-4").unwrap().rev, 9);
}

#[test]
fn from_the_server() {
    let mut l = lib();
    let data = o(
        json!({"name":"From my tablet","file":"PPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPP","ext":"flac","seconds":30,"made":10,"size":99,"starred":false,"note":"hi","markers":[5]}),
    );
    assert!(l
        .from_server("t-1", 4, false, Some(&data), "", "private", 77)
        .is_empty());
    let t = l.get("t-1").unwrap();
    assert_eq!(
        (t.name.as_str(), t.ext.as_str(), t.file.as_str(), t.rev),
        ("From my tablet", "flac", "", 4)
    );
    assert_eq!(t.sha, t.hash);
    assert!(!t.dirty);
    // the same sound: its file stays; a new sound: the old file goes
    let mut same = data.clone();
    same.insert("name".into(), json!("Renamed"));
    l.got_audio_file("t-1");
    assert!(l
        .from_server("t-1", 5, false, Some(&same), "", "private", 0)
        .is_empty());
    assert_eq!(l.get("t-1").unwrap().file, "t-1.flac");
    let mut other = data.clone();
    other.insert(
        "file".into(),
        json!("RRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRR"),
    );
    assert_eq!(
        l.from_server("t-1", 6, false, Some(&other), "", "private", 0),
        [FileJob::Delete("t-1.flac".into())]
    );
    // deleted there
    assert!(l
        .from_server("t-1", 7, true, None, "", "private", 0)
        .is_empty());
    assert!(l.get("t-1").is_none());
    // this phone only: never touched; changed here: left for the clash
    l.from_server("b-2", 9, true, None, "", "private", 0);
    assert!(l.get("b-2").is_some());
    l.from_server("e_5", 9, false, Some(&data), "", "private", 0);
    assert_eq!(l.get("e_5").unwrap().name, "Shopping list");
    // no time given: now
    let mut nt = data.clone();
    nt.remove("made");
    l.from_server("t-2", 1, false, Some(&nt), "p_sam", "household:view", 77);
    let t2 = l.get("t-2").unwrap();
    assert_eq!((t2.made, t2.owner.as_str()), (77, "p_sam"));
}

#[test]
fn from_another_device() {
    let mut l = lib();
    let sha = "SSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSS";
    let d = o(
        json!({"name":"From my phone","file":sha,"ext":"m4a","seconds":3,"made":1,"size":4,"id":"p-1"}),
    );
    let (id, jobs) = l.from_phone(None, &d, "unused", 0).unwrap();
    assert_eq!(id, "p-1", "the same id on both");
    assert!(jobs.is_empty());
    assert_eq!(
        l.waiting_for(sha),
        [("p-1".to_string(), "p-1.m4a".to_string())]
    );
    l.sound_placed("p-1", "p-1.m4a", 4);
    assert!(l.waiting_for(sha).is_empty());
    assert_eq!(l.file_with_sha(sha), Some("p-1.m4a"));
    // someone else's or this phone only here: not kept
    assert!(l.from_phone(Some("d-4"), &d, "x", 0).is_none());
    assert!(l.from_phone(Some("b-2"), &d, "x", 0).is_none());
    // a bad id gets a new one
    let mut bad = d.clone();
    bad.insert("id".into(), json!("../../x"));
    assert_eq!(l.from_phone(None, &bad, "fresh", 0).unwrap().0, "fresh");
    // a new sound for one here: its old file goes
    let mut changed = d.clone();
    changed.insert(
        "file".into(),
        json!("TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT"),
    );
    assert_eq!(
        l.from_phone(Some("p-1"), &changed, "x", 0).unwrap().1,
        [FileJob::Delete("p-1.m4a".into())]
    );
}

#[test]
fn leaving_plenty_connect() {
    let mut l = lib();
    l.forget_server();
    let ids: Vec<&str> = l.raw().iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60", "b-2", "e_5"]);
    assert!(l
        .raw()
        .iter()
        .all(|r| r.rev == 0 && r.dirty && r.hash.is_empty() && r.share == "private"));
}

#[test]
fn transcripts_grow_a_piece_at_a_time() {
    let mut l = lib();
    l.add_lines(
        "e_5",
        &[
            Line::new(0, 900, " Milk, eggs "),
            Line::new(900, 1000, "[BLANK_AUDIO]"),
        ],
    );
    assert_eq!(
        l.get("e_5").unwrap().transcript,
        [Line::new(0, 900, "Milk, eggs")]
    );
    l.set_transcript("e_5", Vec::new());
    assert!(l.get("e_5").unwrap().transcript.is_empty());
}

#[test]
fn recovering_what_the_app_was_closed_in_the_middle_of() {
    let mut l = lib();
    let now = 1_000_000_000;
    let files = vec![
        ("rec-1.wav".to_string(), now - 600_000, 44_000u64),
        ("rec-2.flac".to_string(), now - 10_000, 9_000),
        ("rec-3.m4a".to_string(), now - 600_000, 0),
        ("fetch-x".to_string(), now - 600_000, 10),
        ("rec-1765675800000.m4a".to_string(), now - 600_000, 10),
    ];
    let (recover, delete) = l.tidy_plan(&files, now);
    assert_eq!(recover, ["rec-1.wav"]);
    assert_eq!(delete, ["rec-3.m4a", "fetch-x"]);
    let name = l.recovered(
        "rv",
        "Recovered recording",
        "rec-1.wav",
        4,
        now - 600_000,
        44_000,
    );
    assert_eq!(name, "Recovered recording 5");
    let r = l.get("rv").unwrap();
    assert_eq!(
        (r.format.as_str(), r.made, r.ext.as_str()),
        ("wav", now - 604_000, "wav")
    );
}

#[test]
fn ids_from_outside_are_checked() {
    assert!(valid_id("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60"));
    assert!(!valid_id(""));
    assert!(!valid_id(&"a".repeat(65)));
    assert!(!valid_id("a.b"));
    assert!(Library::from_json("{}").raw().is_empty());
    assert!(Library::from_json("not json").raw().is_empty());
}
