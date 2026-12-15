//! Voice Recorder's own settings (handover §7, 0.20.3's `RecPrefs` file `plenty_recorder`): each key with its default
//! and kind, the rules a settings file must pass (`quality`, `format`, `mic`, `filter`, `sort`), "Save where each
//! recording was made" protected (a file can switch it off, never on), and the model this phone's own. 0.20.3's
//! settings come across as they are; the rewrite's new keys (`sort`, the notification switches) start at their
//! defaults.

use serde_json::{json, Value};

use crate::format::{self, Format, Quality, Spec};
use crate::json::Obj;

/// 0.20.3's settings file (`shared_prefs/plenty_recorder.xml`), and this app's settings group's name.
pub const FILE: &str = "plenty_recorder";
/// The other device's sync notes 0.20.3 kept (`shared_prefs/plenty_recorder_sync.xml`), this phone's own.
pub const SYNC_FILE: &str = "plenty_recorder_sync";
/// "Automatic": the phone picks the microphone.
pub const MIC_AUTO: &str = "auto";
/// The microphone kinds a person can pick.
pub const MICS: [&str; 5] = [MIC_AUTO, "builtin", "wired", "usb", "bluetooth"];
/// The tabs (key `filter`, remembered from 0.20.3's chips).
pub const FILTERS: [&str; 2] = ["all", "starred"];
/// The sorts (S7, key `sort`).
pub const SORTS: [&str; 4] = ["newest", "oldest", "longest", "name"];
/// Player speeds, in the order a tap steps through them (0.20.3's, kept on purpose: handover §4 #20).
pub const SPEEDS: [f32; 6] = [1.0, 1.25, 1.5, 1.75, 2.0, 0.75];
/// The protected key: a file can turn it off, never on.
pub const PROTECTED: &str = "location";
/// This phone's own key: never in a settings file.
pub const PHONE_ONLY: &str = "model";

/// Every key with its default (0.20.3's list, then the rewrite's new ones). `model` is this phone's own.
pub fn defaults() -> Obj {
    let v = json!({
        "quality": "high",
        "format": "m4a",
        "rate": format::DEFAULT_RATE,
        "channels": 1,
        "mic": MIC_AUTO,
        "noise": false,
        "agc": false,
        "screen_on": false,
        "start_now": false,
        "location": false,
        "transcription": false,
        "asked_transcription": false,
        "transcribe_on_start": true,
        "skip_silence": false,
        "speed": 1.0,
        "filter": "all",
        "sort": "newest",
        "notify_recording": true,
        "notify_transcribing": true,
        "notify_stopped": true,
    });
    v.as_object().cloned().unwrap_or_default()
}

/// Whether a text setting's value is allowed (0.20.3's `appTextRules`, with `sort` added).
pub fn text_allowed(key: &str, value: &str) -> bool {
    match key {
        "quality" => ["high", "standard"].contains(&value),
        "format" => Format::known(value).is_some(),
        "mic" => MICS.contains(&value),
        "filter" => FILTERS.contains(&value),
        "sort" => SORTS.contains(&value),
        _ => true,
    }
}

/// The settings as they are kept: defaults, then each of `from` that has the default's kind and passes the rules.
/// A settings file (`from_file`) can only switch `location` off, and never sets `model`.
pub fn merged(current: &Obj, from: &Obj, from_file: bool) -> Obj {
    let defaults = defaults();
    let mut out = current.clone();
    for (k, v) in from {
        if from_file && k == PHONE_ONLY {
            continue;
        }
        if k == PHONE_ONLY {
            if let Value::String(_) = v {
                out.insert(k.clone(), v.clone());
            }
            continue;
        }
        let Some(d) = defaults.get(k) else {
            // a key this version doesn't know: kept and sent on
            out.insert(k.clone(), v.clone());
            continue;
        };
        let ok = match (d, v) {
            (Value::Bool(_), Value::Bool(_)) => true,
            (Value::String(_), Value::String(s)) => text_allowed(k, s),
            (Value::Number(dn), Value::Number(vn)) => dn.is_f64() || vn.is_i64(),
            _ => false,
        };
        if !ok {
            continue;
        }
        if from_file
            && k == PROTECTED
            && v == &Value::Bool(true)
            && current.get(k) != Some(&Value::Bool(true))
        {
            continue;
        }
        out.insert(k.clone(), v.clone());
    }
    out
}

/// What a settings file carries: everything but this phone's own model.
pub fn for_file(current: &Obj) -> Obj {
    let mut o = current.clone();
    o.remove(PHONE_ONLY);
    o
}

fn text<'a>(s: &'a Obj, key: &str, default: &'a str) -> &'a str {
    s.get(key).and_then(Value::as_str).unwrap_or(default)
}

fn whole(s: &Obj, key: &str, default: i64) -> i64 {
    s.get(key).and_then(Value::as_i64).unwrap_or(default)
}

/// A switch.
pub fn flag(s: &Obj, key: &str) -> bool {
    s.get(key).and_then(Value::as_bool).unwrap_or_else(|| {
        defaults()
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(false)
    })
}

/// What new recordings are made with (0.20.3's `spec`: a rate not offered is the default; channels 1 or 2).
pub fn spec(s: &Obj) -> Spec {
    let rate = u32::try_from(whole(s, "rate", i64::from(format::DEFAULT_RATE)))
        .unwrap_or(format::DEFAULT_RATE);
    Spec {
        format: Format::of(text(s, "format", "m4a")),
        rate: if format::RATES.contains(&rate) {
            rate
        } else {
            format::DEFAULT_RATE
        },
        channels: u16::try_from(whole(s, "channels", 1).clamp(1, 2)).unwrap_or(1),
        quality: Quality::of(text(s, "quality", "high")),
    }
}

/// The player's speed: one of [`SPEEDS`], else 1×.
pub fn speed(s: &Obj) -> f32 {
    let v = s.get("speed").and_then(Value::as_f64).unwrap_or(1.0) as f32;
    SPEEDS
        .iter()
        .copied()
        .find(|x| (x - v).abs() < 0.01)
        .unwrap_or(1.0)
}

/// The next speed a tap gives (1, 1.25, 1.5, 1.75, 2, 0.75, then 1 again).
pub fn next_speed(now: f32) -> f32 {
    let i = SPEEDS
        .iter()
        .position(|x| (x - now).abs() < 0.01)
        .unwrap_or(0);
    SPEEDS.get((i + 1) % SPEEDS.len()).copied().unwrap_or(1.0)
}

/// "1×", "1.25×", "0.75×".
pub fn speed_label(speed: f32) -> String {
    let t = format!("{speed:.2}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    format!("{t}×")
}

/// The tab remembered (`filter`): `all` or `starred`.
pub fn tab(s: &Obj) -> &str {
    let t = text(s, "filter", "all");
    if FILTERS.contains(&t) {
        t
    } else {
        "all"
    }
}

/// The takeover of 0.20.3's settings (its `plenty_recorder` file, read into plain values): kept as they are, by
/// the same rules, except the model, which this phone keeps as it was (it's this phone's own anyway).
pub fn takeover(old: &Obj) -> Obj {
    merged(&defaults(), old, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn o(v: Value) -> Obj {
        v.as_object().cloned().unwrap()
    }

    #[test]
    fn todays_settings_come_across() {
        // as 0.20.3's shared_prefs/plenty_recorder.xml reads (Plenty Core's takeover gives plain values)
        let old = o(json!({
            "quality": "standard", "format": "flac", "rate": 48000, "channels": 2, "mic": "usb", "noise": true,
            "agc": false, "screen_on": true, "start_now": false, "location": true, "transcription": true,
            "asked_transcription": true, "transcribe_on_start": false, "skip_silence": true, "speed": 1.25,
            "filter": "starred", "model": "english-39"
        }));
        let s = takeover(&old);
        assert_eq!(s["format"], "flac");
        assert_eq!(s["location"], true, "the phone's own setting comes across");
        assert_eq!(s["model"], "english-39");
        assert_eq!(s["sort"], "newest", "new keys start at their defaults");
        assert_eq!(tab(&s), "starred");
        assert_eq!(speed(&s), 1.25);
        let sp = spec(&s);
        assert_eq!(
            (sp.format, sp.rate, sp.channels, sp.quality),
            (Format::Flac, 48_000, 2, Quality::Standard)
        );
    }

    #[test]
    fn the_rules() {
        let cur = defaults();
        let bad = o(
            json!({"quality": "best", "format": "ogg", "mic": "magic", "filter": "x", "sort": "random", "rate": "fast", "noise": "yes"}),
        );
        assert_eq!(merged(&cur, &bad, true), cur);
        let good = o(json!({"sort": "longest", "mic": "bluetooth", "speed": 2, "colour": "kept"}));
        let m = merged(&cur, &good, true);
        assert_eq!(
            (m["sort"].as_str(), m["mic"].as_str()),
            (Some("longest"), Some("bluetooth"))
        );
        assert_eq!(m["speed"], 2);
        assert_eq!(m["colour"], "kept");
    }

    #[test]
    fn location_is_protected_and_the_model_is_this_phones() {
        let cur = defaults();
        let file = o(json!({"location": true, "model": "english-244"}));
        let m = merged(&cur, &file, true);
        assert_eq!(m["location"], false, "a file can't switch it on");
        assert!(m.get("model").is_none());
        let mut on = cur.clone();
        on.insert("location".into(), json!(true));
        assert_eq!(
            merged(&on, &o(json!({"location": false})), true)["location"],
            false,
            "but can switch it off"
        );
        on.insert("model".into(), json!("english-74"));
        assert!(for_file(&on).get("model").is_none());
    }

    #[test]
    fn speeds_and_specs() {
        assert_eq!(next_speed(1.0), 1.25);
        assert_eq!(next_speed(2.0), 0.75);
        assert_eq!(next_speed(0.75), 1.0);
        assert_eq!(speed_label(1.0), "1×");
        assert_eq!(speed_label(1.25), "1.25×");
        assert_eq!(speed_label(1.5), "1.5×");
        assert_eq!(speed(&o(json!({"speed": 3.0}))), 1.0);
        let s = spec(&o(json!({"rate": 11025, "channels": 7, "format": "nope"})));
        assert_eq!((s.format, s.rate, s.channels), (Format::M4a, 44_100, 2));
        assert!(flag(&defaults(), "transcribe_on_start"));
        assert!(!flag(&Obj::new(), "noise"));
        assert!(flag(&Obj::new(), "notify_recording"));
    }
}
