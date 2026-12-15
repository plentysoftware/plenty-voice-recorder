//! Two phones changed the same recording (one renamed it, the other added a note): each detail takes the side that
//! changed it since the server last had it (`base`), so neither change is lost. If both changed the same detail,
//! this phone's wins (it's the one being saved now). With no base to compare against, this phone's goes, as in
//! 0.20.3.

use crate::json::Obj;

/// The two changes together: their fields first in their order, then ours that they don't have.
pub fn merge(base: Option<&Obj>, ours: &Obj, theirs: &Obj) -> Obj {
    let mut keys: Vec<&String> = theirs.keys().collect();
    for k in ours.keys() {
        if !theirs.contains_key(k) {
            keys.push(k);
        }
    }
    let mut out = Obj::new();
    for k in keys {
        let o = ours.get(k);
        let t = theirs.get(k);
        let chosen = match (o, t) {
            (None, Some(t)) => t,
            (Some(o), None) => o,
            (None, None) => continue,
            (Some(o), Some(t)) => match base {
                None => o,
                Some(b) => {
                    if Some(o) != b.get(k) {
                        o
                    } else {
                        t
                    }
                }
            },
        };
        out.insert(k.clone(), chosen.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(s: &str) -> Obj {
        crate::json::object(s).unwrap()
    }

    // 0.20.3's RecMergeTest and TranscriptTest's two-phone case, the same inputs and answers
    #[test]
    fn each_phones_change_is_kept() {
        let base = j(r#"{"name":"Meeting","note":"","starred":false}"#);
        let ours = j(r#"{"name":"Board meeting","note":"","starred":false}"#);
        let theirs = j(r#"{"name":"Meeting","note":"Minutes for Sam","starred":true}"#);
        assert_eq!(
            merge(Some(&base), &ours, &theirs),
            j(r#"{"name":"Board meeting","note":"Minutes for Sam","starred":true}"#)
        );
    }

    #[test]
    fn both_changed_the_same_detail_this_phone_wins() {
        let base = j(r#"{"name":"Meeting"}"#);
        assert_eq!(
            merge(
                Some(&base),
                &j(r#"{"name":"Ours"}"#),
                &j(r#"{"name":"Theirs"}"#)
            ),
            j(r#"{"name":"Ours"}"#)
        );
    }

    #[test]
    fn nothing_changed_here_takes_theirs() {
        let base = j(r#"{"name":"Meeting","note":"a"}"#);
        let theirs = j(r#"{"name":"Meeting","note":"b"}"#);
        assert_eq!(merge(Some(&base), &base, &theirs), theirs);
    }

    #[test]
    fn no_base_means_this_phones_as_before() {
        assert_eq!(
            merge(
                None,
                &j(r#"{"name":"Ours"}"#),
                &j(r#"{"name":"Theirs","note":"x"}"#)
            ),
            j(r#"{"name":"Ours","note":"x"}"#)
        );
    }

    #[test]
    fn two_phones_changing_the_transcript_and_the_name_keep_both() {
        let base = j(r#"{"name":"A","transcript":[[0,1000,"hi"]],"markers":[]}"#);
        let ours = j(r#"{"name":"A","transcript":[[0,1000,"hello"]],"markers":[]}"#);
        let theirs = j(r#"{"name":"B","transcript":[[0,1000,"hi"]],"markers":[500]}"#);
        let m = merge(Some(&base), &ours, &theirs);
        assert_eq!(m["name"], "B");
        assert_eq!(m["transcript"].to_string(), r#"[[0,1000,"hello"]]"#);
        assert_eq!(m["markers"].to_string(), "[500]");
    }
}
