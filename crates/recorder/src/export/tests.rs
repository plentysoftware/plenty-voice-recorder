use super::*;
use std::io::Cursor;

const TODAY: &str = include_str!("../../testdata/recordings.json");

fn tz() -> TimeZone {
    TimeZone::fixed(jiff::tz::offset(10))
}

/// A file as 0.20.3 writes it: the sounds, then `recordings.json` with `toString(2)`'s two-space indent (and
/// Android's `\/` for a slash).
fn old_zip() -> Vec<u8> {
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    let o = SimpleFileOptions::default();
    z.start_file("recordings/a-1.m4a", o).unwrap();
    z.write_all(b"not really m4a, but bytes").unwrap();
    z.start_file("recordings/b-2.wav", o).unwrap();
    z.write_all(&[0u8; 100]).unwrap();
    z.start_file("recordings.json", o).unwrap();
    z.write_all(
        br#"{
  "app": "recorder",
  "copy": false,
  "recordings": [
    {
      "name": "Lecture",
      "file": "",
      "ext": "m4a",
      "seconds": 61,
      "made": 1765000000000,
      "size": 25,
      "starred": true,
      "note": "Week 3",
      "transcript": [[0, 1000, "Hello"]],
      "markers": [500],
      "place": "1.00000,2.00000",
      "id": "a-1",
      "audio": "recordings\/a-1.m4a"
    },
    {
      "name": "",
      "ext": "wav",
      "made": 0,
      "id": "../evil",
      "audio": "recordings/b-2.wav"
    },
    {"name": "Sneaky", "id": "s", "audio": "../etc/passwd"},
    {"name": "Elsewhere", "id": "t", "audio": "other/x.m4a"}
  ]
}"#,
    )
    .unwrap();
    z.finish().unwrap().into_inner()
}

#[test]
fn todays_files_open() {
    let mut zip = ZipArchive::new(Cursor::new(old_zip())).unwrap();
    let c = contents(&mut zip).unwrap();
    assert!(!c.copy);
    let audio: Vec<&str> = c.items.iter().map(|(_, a)| a.as_str()).collect();
    assert_eq!(
        audio,
        ["recordings/a-1.m4a", "recordings/b-2.wav"],
        "nothing outside recordings/"
    );
    let lib = Library::new();
    let (o, _) = &c.items[0];
    let r = to_add(&lib, o, c.copy, "new", None, 9, 25).unwrap();
    assert_eq!(
        (r.id.as_str(), r.name.as_str(), r.file.as_str()),
        ("a-1", "Lecture", "a-1.m4a")
    );
    assert!(r.starred);
    assert_eq!(r.transcript.len(), 1);
    assert_eq!(r.markers, [500]);
    assert_eq!(r.place, "1.00000,2.00000");
    // a bad id, no name, no time, no length: a new id, the next name, the file's time and length
    let (o, _) = &c.items[1];
    let r = to_add(&lib, o, false, "fresh", Some(4), 77, 100).unwrap();
    assert_eq!(
        (r.id.as_str(), r.name.as_str(), r.made, r.seconds),
        ("fresh", "Recording 1", 77, 4)
    );
}

#[test]
fn files_that_arent_ours() {
    let junk = ZipArchive::new(Cursor::new(b"PK nope".to_vec()));
    assert!(junk.is_err());
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    z.start_file("recordings.json", SimpleFileOptions::default())
        .unwrap();
    z.write_all(b"{\"app\":\"notes\"}").unwrap();
    let bytes = z.finish().unwrap().into_inner();
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    assert_eq!(
        contents(&mut zip),
        Err("That isn't a Plenty Voice Recorder file.".into())
    );
}

#[test]
fn ours_both_ways_and_readable_by_0_20_3s_rules() {
    let lib = Library::from_json(TODAY);
    let list = lib.all();
    let mut out = Cursor::new(Vec::new());
    let n = pack(&mut out, &list, false, |r| {
        (!r.file.is_empty()).then(|| {
            Box::new(Cursor::new(format!("sound of {}", r.id).into_bytes())) as Box<dyn Read>
        })
    })
    .unwrap();
    assert_eq!(n, 3, "the one only on the server isn't here to pack");
    let bytes = out.into_inner();
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    // the list is last, as 0.20.3 writes it
    assert_eq!(
        zip.by_index(zip.len() - 1).unwrap().name().unwrap(),
        "recordings.json"
    );
    let c = contents(&mut zip).unwrap();
    assert_eq!(c.items.len(), 3);
    let (first, audio) = &c.items[0];
    assert_eq!(audio, "recordings/e_5.3gp");
    assert_eq!(first["id"], "e_5");
    let mut s = String::new();
    zip.by_name(audio).unwrap().read_to_string(&mut s).unwrap();
    assert_eq!(s, "sound of e_5");
    // the fields 0.20.3's import reads, with their kinds
    let (m, _) = c
        .items
        .iter()
        .find(|(o, _)| o["id"] == "6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60")
        .unwrap();
    assert!(m["seconds"].is_i64() && m["made"].is_i64() && m["starred"].is_boolean());
    assert_eq!(m["place"], "-27.46980,153.02510");
    assert_eq!(m["transcript"][1][2], "First the budget.");
    // importing our own file again adds nothing (the same ids)
    assert!(to_add(&lib, m, false, "x", None, 0, 0).is_none());
    // the same name, time and length under another id: also already here
    let mut same = m.clone();
    same.insert("id".into(), json!("other"));
    assert!(to_add(&lib, &same, false, "x", None, 0, 0).is_none());
}

#[test]
fn a_copy_leaves_out_the_place_and_becomes_new() {
    let lib = Library::from_json(TODAY);
    let one = lib.get("6f1c2a9e-0b7d-4e55-9a3c-2d8e1f4b5a60").unwrap();
    let mut out = Cursor::new(Vec::new());
    pack(&mut out, &[one], true, |_| {
        Some(Box::new(Cursor::new(vec![1u8])) as Box<dyn Read>)
    })
    .unwrap();
    let mut zip = ZipArchive::new(Cursor::new(out.into_inner())).unwrap();
    let c = contents(&mut zip).unwrap();
    assert!(c.copy);
    let (o, _) = &c.items[0];
    assert!(o.get("place").is_none());
    let r = to_add(&lib, o, true, "theirs-now", None, 0, 1);
    assert!(
        r.is_none(),
        "the same name, time and length is already here"
    );
    let r = to_add(&Library::new(), o, true, "theirs-now", None, 0, 1).unwrap();
    assert_eq!(r.id, "theirs-now");
    assert_eq!(added_words(3), "Added 3 recordings.");
    assert_eq!(added_words(1), "Added 1 recording.");
}

#[test]
fn names_of_files_and_folders() {
    assert_eq!(
        file_name_for(1_765_752_600_000, &tz()),
        "plenty-voice-recorder-2025-12-15-0850.zip"
    );
    assert_eq!(
        folder_name(1_765_752_600_000, &tz()),
        "Voice recordings 2025-12-15 0850"
    );
    let a = Recording::new("a", "Meeting: Q1/Q2?", "", "m4a", 1, 1_765_752_600_000, 1);
    let b = Recording::new("b", "MEETING: Q1/Q2?", "", "m4a", 1, 1_765_752_600_000, 1);
    let c = Recording::new("c", "  ", "", "wav", 1, 1_765_752_600_000, 1);
    let d = Recording::new("d", "meeting: q1/q2?", "", "M4A", 1, 1_765_752_600_000, 1);
    let names = folder_file_names(&[&a, &b, &c, &d], &tz());
    assert_eq!(
        names,
        [
            "Meeting_ Q1_Q2_ (2025-12-15 0850).m4a",
            "MEETING_ Q1_Q2_ (2025-12-15 0850) #2.m4a",
            "Recording (2025-12-15 0850).wav",
            "meeting_ q1_q2_ (2025-12-15 0850) #3.m4a",
        ]
    );
}

#[test]
fn adding_a_folder() {
    assert_eq!(details_for_file("Talk.MP3", 5).unwrap()["ext"], "mp3");
    assert_eq!(details_for_file("Talk.MP3", 5).unwrap()["name"], "Talk");
    assert!(details_for_file("notes.txt", 5).is_none());
    assert!(details_for_file("noext", 5).is_none());
    let lib = Library::from_json(TODAY);
    let entries: Vec<Obj> = lib
        .all()
        .iter()
        .map(|r| entry(r, &format!("{}.{}", r.name, r.ext), false))
        .collect();
    let d = folder_details(&list_text(entries, false));
    assert_eq!(d.len(), 4);
    assert_eq!(d[0].0, "Shopping list.3gp");
    assert!(folder_details("[1,2]").is_empty());
}
