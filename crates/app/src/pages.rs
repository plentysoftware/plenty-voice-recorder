//! Voice Recorder's own Settings pages (handover §7) and what Plenty Core's shared pages need from it: the main page
//! in the family order (Plenty Connect, Other ways to sync; Your data, Backups, Recycle bin; **Voice Recorder**:
//! Recording, Transcription; Notifications; Permissions; Look and feel with Make it yours's Widgets and shortcuts
//! first; Privacy and security; Help, Send feedback, About), Recording, Transcription (with the models), Notifications
//! (each kind with a switch), Permissions, Your data's own rows, Going online and the credits.

use plenty_ui::settings::{make, App, Need, NeedGroup, Page, Row, Section, Value};
use recorder::format::{khz, Format, Quality, RATES};
use recorder::json::{self, Obj};
use recorder::models::{self as known_models, Model};

use crate::{fill, w};

/// Recording's page.
pub const RECORDING: &str = "rec_recording";
/// Transcription's page.
pub const TRANSCRIPTION: &str = "rec_transcription";
/// The version.
pub const VERSION: &str = "0.22.0";

/// What Settings' main page holds (Plenty Core builds it in the fixed order).
pub fn app() -> App {
    App {
        name: w("app_launcher_name"),
        description: w("rec_settings_header"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![make::section(
            Some(&w("rec_section_label")),
            vec![
                make::opens(&w("rec_recording_page"), "mic", RECORDING),
                make::opens(&w("rec_transcription"), "lines", TRANSCRIPTION),
            ],
        )],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-voice-recorder#help".into()),
        version: VERSION.into(),
        home_assistant: false,
        widgets: vec![
            make::action(
                &w("rec_widget_add"),
                Some(&w("rec_widget_add_info")),
                "rec_add_widget",
                None,
                false,
            ),
            make::action(
                &w("rec_shortcut_quick_home"),
                Some(&w("rec_shortcut_home_info")),
                "rec_pin_quick",
                None,
                false,
            ),
            make::action(
                &w("rec_shortcut_quick_tile"),
                Some(&w("rec_shortcut_tile_info")),
                "rec_tile_how",
                None,
                false,
            ),
        ],
        bottom_bar: true,
        // the app's file can carry a password and the Plenty Connect details
        export: Default::default(),
    }
}

/// The crates and projects About thanks (handover §4 #15, §11).
pub fn credits() -> Vec<String> {
    [
        "Slint (GPL-3.0)",
        "whisper.cpp 1.8.3 (MIT), through whisper-rs (Unlicense): speech recognition that runs on the phone",
        "FUTO's Whisper models (Apache-2.0): the transcription models",
        "LAME 4.0 (LGPL), through mp3lame-encoder (LGPL-3.0): the MP3 encoder",
        "symphonia (MPL-2.0): reading sound files",
        "md-5 (MIT or Apache-2.0)",
        "ndk (MIT or Apache-2.0)",
        "jiff (MIT or Unlicense)",
        "serde_json (MIT or Apache-2.0)",
        "zip (MIT)",
        "flate2 (MIT or Apache-2.0)",
        "sha2 and base64 (MIT or Apache-2.0)",
        "ureq and rustls (MIT or Apache-2.0)",
        "zxing-android-embedded (Apache-2.0)",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

/// What the phone allows, for Permissions.
#[derive(Debug, Clone, Copy, Default)]
pub struct Allowed {
    /// Notifications.
    pub notifications: bool,
    /// The microphone.
    pub microphone: bool,
    /// The camera.
    pub camera: bool,
    /// Location.
    pub location: bool,
}

/// The phone's microphones and effects, for Recording.
#[derive(Debug, Clone, Default)]
pub struct Mics {
    /// The kinds connected now (`builtin`, `wired`, `usb`, `bluetooth`).
    pub kinds: Vec<String>,
    /// The phone has noise reduction.
    pub noise: bool,
    /// The phone has steady volume.
    pub agc: bool,
}

/// The format choices in the picker's words ("M4A: small, plays everywhere").
pub fn format_options() -> Vec<(Value, String)> {
    recorder::format::ALL
        .iter()
        .map(|f| {
            let line = w(&format!("rec_format_{}", f.id()));
            (Value::Text(f.id().into()), format!("{}: {line}", f.label()))
        })
        .collect()
}

/// The sample rates with their words.
pub fn rate_options() -> Vec<(Value, String)> {
    RATES
        .iter()
        .map(|&r| {
            let extra = match r {
                8_000 => w("rec_rate_8"),
                16_000 => w("rec_rate_16"),
                44_100 => w("rec_rate_44"),
                48_000 => w("rec_rate_48"),
                _ => String::new(),
            };
            let words = if extra.is_empty() {
                khz(r)
            } else {
                format!("{} ({extra})", khz(r))
            };
            (Value::Int(i64::from(r)), words)
        })
        .collect()
}

/// The microphones the picker offers (Automatic first, then those connected).
pub fn mic_options(m: &Mics) -> Vec<(Value, String)> {
    recorder::settings::MICS
        .iter()
        .filter(|id| **id == recorder::settings::MIC_AUTO || m.kinds.iter().any(|k| k == *id))
        .map(|id| (Value::Text((*id).into()), w(&format!("rec_mic_{id}"))))
        .collect()
}

/// Mono or stereo.
pub fn channel_options() -> Vec<(Value, String)> {
    vec![
        (Value::Int(1), w("rec_mono_long")),
        (Value::Int(2), w("rec_stereo_long")),
    ]
}

/// High or Standard, with the bit rate.
pub fn quality_options(s: &Obj) -> Vec<(Value, String)> {
    let spec = recorder::settings::spec(s);
    [Quality::High, Quality::Standard]
        .into_iter()
        .map(|q| {
            let b = recorder::format::Spec { quality: q, ..spec }.bitrate() / 1000;
            let name = w(if q == Quality::High {
                "rec_quality_high"
            } else {
                "rec_quality_standard"
            });
            (Value::Text(q.id().into()), format!("{name} · {b} kbps"))
        })
        .collect()
}

fn recording(s: &Obj, m: &Mics) -> Page {
    let spec = recorder::settings::spec(s);
    let mut first = vec![make::choice(
        &w("rec_format"),
        Some(&w("rec_format_info")),
        "format",
        format_options(),
        Value::Text(spec.format.id().into()),
    )];
    if spec.format.has_quality() {
        first.push(make::choice(
            &w("rec_quality"),
            Some(&w("rec_quality_info")),
            "quality",
            quality_options(s),
            Value::Text(spec.quality.id().into()),
        ));
    }
    if spec.format.has_rate() {
        first.push(make::choice(
            &w("rec_rate"),
            Some(&w("rec_rate_info")),
            "rate",
            rate_options(),
            Value::Int(i64::from(spec.rate)),
        ));
        first.push(make::choice(
            &w("rec_channels"),
            Some(&w("rec_channels_info")),
            "channels",
            channel_options(),
            Value::Int(i64::from(spec.channels)),
        ));
    } else {
        first.push(make::note(&w("rec_3gp_fixed")));
    }
    first.push(make::note(&w("rec_defaults_note")));
    let mut mic = vec![make::choice(
        &w("rec_microphone"),
        Some(&w("rec_microphone_info")),
        "mic",
        mic_options(m),
        Value::Text(json::text_or(s, "mic", recorder::settings::MIC_AUTO)),
    )];
    if m.noise {
        mic.push(make::toggle(
            &w("rec_noise"),
            Some(&w("rec_noise_info")),
            "noise",
            json::flag(s, "noise"),
            None,
        ));
    }
    if m.agc {
        mic.push(make::toggle(
            &w("rec_agc"),
            Some(&w("rec_agc_info")),
            "agc",
            json::flag(s, "agc"),
            None,
        ));
    }
    let while_rec = vec![
        make::toggle(
            &w("rec_screen_on"),
            None,
            "screen_on",
            json::flag(s, "screen_on"),
            Some(&w("rec_screen_on_info")),
        ),
        make::toggle(
            &w("rec_start_now"),
            Some(&w("rec_start_now_info")),
            "start_now",
            json::flag(s, "start_now"),
            None,
        ),
        make::toggle(
            &w("rec_location_setting"),
            Some(&w("rec_location_info")),
            "location",
            json::flag(s, "location"),
            None,
        ),
    ];
    let playing = vec![make::toggle(
        &w("rec_skip_silence"),
        Some(&w("rec_skip_silence_info")),
        "skip_silence",
        json::flag(s, "skip_silence"),
        None,
    )];
    make::page(
        RECORDING,
        &w("rec_recording_page"),
        &w("rec_recording_desc"),
        vec![
            make::section(Some(&w("rec_defaults")), first),
            make::section(Some(&w("rec_microphone")), mic),
            make::section(Some(&w("rec_while_recording")), while_rec),
            make::section(Some(&w("rec_playing")), playing),
        ],
    )
}

/// The ids of the model rows (Row ids are fixed words): FUTO's three, then up to eight imported ones by place.
pub const MODEL_ROWS: [&str; 11] = [
    "model:english-39",
    "model:english-74",
    "model:english-244",
    "model:imported-0",
    "model:imported-1",
    "model:imported-2",
    "model:imported-3",
    "model:imported-4",
    "model:imported-5",
    "model:imported-6",
    "model:imported-7",
];

/// A model's state, for its row.
#[derive(Debug, Clone, Default)]
pub struct ModelState {
    /// The models on this phone.
    pub installed: Vec<Model>,
    /// The one in use.
    pub current: Option<String>,
    /// Downloading now: its id and how far (0 to 100).
    pub downloading: Option<(String, u64)>,
    /// The phone can't run transcription (the oldest 64-bit phones).
    pub old_phone: bool,
}

/// The model a row id names (FUTO's id or an imported model's), from what's installed.
pub fn model_of_row(row: &str, st: &ModelState) -> Option<String> {
    let id = row.strip_prefix("model:")?;
    if let Some(n) = id.strip_prefix("imported-") {
        let n: usize = n.parse().ok()?;
        return st
            .installed
            .iter()
            .filter(|m| m.known.is_none())
            .nth(n)
            .map(|m| m.id.clone());
    }
    Some(id.to_string())
}

fn transcription(s: &Obj, st: &ModelState) -> Page {
    let mut top = vec![
        make::toggle(
            &w("rec_transcription_setting"),
            Some(&w("rec_transcription_info")),
            "transcription",
            json::flag(s, "transcription"),
            None,
        ),
        make::toggle(
            &w("rec_transcribe_on_start"),
            Some(&w("rec_transcribe_on_start_info")),
            "transcribe_on_start",
            json::flag(s, "transcribe_on_start"),
            None,
        ),
    ];
    top.push(make::note(&if st.old_phone {
        w("rec_transcription_old_phone")
    } else if st.installed.is_empty() {
        // on this page itself: where to get one, plainly (not "in Settings, Transcription")
        w("rec_transcription_no_model_here")
    } else {
        w("rec_transcription_private")
    }));
    let mut models = Vec::new();
    for (i, k) in known_models::KNOWN.iter().enumerate() {
        let here = st.installed.iter().any(|m| m.id == k.id);
        let value = match &st.downloading {
            Some((id, pct)) if id == k.id => fill("rec_model_downloading", &[&pct.to_string()]),
            _ if here && st.current.as_deref() == Some(k.id) => w("rec_model_in_use"),
            _ if here => w("rec_model_on_phone"),
            _ => fill(
                "rec_model_download_size",
                &[&recorder_logic::models::megabytes(k.bytes)],
            ),
        };
        let name = if k.id == known_models::RECOMMENDED {
            fill("rec_model_recommended", &[k.name])
        } else {
            k.name.to_string()
        };
        let row_id = MODEL_ROWS.get(i).copied().unwrap_or("model:english-74");
        models.push(make::action(
            &name,
            Some(&w(k.about)),
            row_id,
            Some(&value),
            false,
        ));
    }
    for (n, m) in st
        .installed
        .iter()
        .filter(|m| m.known.is_none())
        .take(8)
        .enumerate()
    {
        let value = if st.current.as_deref() == Some(m.id.as_str()) {
            w("rec_model_in_use")
        } else {
            w("rec_model_on_phone")
        };
        let row_id = MODEL_ROWS.get(3 + n).copied().unwrap_or("model:imported-0");
        models.push(make::action(
            &m.name,
            Some(&w("rec_model_imported_about")),
            row_id,
            Some(&value),
            false,
        ));
    }
    models.push(make::action(
        &w("rec_model_import"),
        Some(&w("rec_model_import_info")),
        "model_import",
        None,
        false,
    ));
    models.push(make::action(
        &w("rec_model_futo"),
        Some(&w("rec_model_futo_info")),
        "model_futo",
        None,
        false,
    ));
    models.push(make::note(&w("rec_models_note")));
    make::page(
        TRANSCRIPTION,
        &w("rec_transcription"),
        &w("rec_transcription_desc"),
        vec![
            make::section(Some(&w("rec_transcription")), top),
            make::section(Some(&w("rec_models")), models),
        ],
    )
}

fn notifications(s: &Obj) -> Page {
    let rows = vec![
        make::toggle(
            &w("rec_notify_recording"),
            Some(&w("rec_notify_recording_info")),
            "notify_recording",
            json::flag(s, "notify_recording"),
            Some(&w("rec_notify_recording_line")),
        ),
        make::toggle(
            &w("rec_notify_transcribing"),
            None,
            "notify_transcribing",
            json::flag(s, "notify_transcribing"),
            Some(&w("rec_notify_transcribing_line")),
        ),
        make::toggle(
            &w("rec_notify_stopped"),
            None,
            "notify_stopped",
            json::flag(s, "notify_stopped"),
            Some(&w("rec_notify_stopped_line")),
        ),
    ];
    plenty_ui::settings::notifications(vec![make::section(None, rows)], true)
}

fn permissions(a: Allowed) -> Page {
    let needs = vec![
        Need {
            id: "notifications",
            title: w("plenty_perm_notifications"),
            why: w("rec_perm_notifications_why"),
            allowed: a.notifications,
        },
        Need {
            id: "microphone",
            title: w("rec_microphone"),
            why: w("rec_perm_microphone_why"),
            allowed: a.microphone,
        },
        Need {
            id: "camera",
            title: w("plenty_perm_camera"),
            why: w("rec_perm_camera_why"),
            allowed: a.camera,
        },
        Need {
            id: "location",
            title: w("rec_location"),
            why: w("rec_perm_location_why"),
            allowed: a.location,
        },
    ];
    let mut p = plenty_ui::settings::permissions_grouped(
        &[NeedGroup {
            label: w("app_home_name"),
            needs,
        }],
        None,
    );
    p.sections.push(make::section(
        None,
        vec![make::note(&w("rec_perm_internet_note"))],
    ));
    p
}

/// One of Voice Recorder's own pages, or one of the shared pages it fills.
pub fn page(s: &Obj, id: &str, a: Allowed, m: &Mics, st: &ModelState) -> Option<Page> {
    match id {
        RECORDING => Some(recording(s, m)),
        TRANSCRIPTION => Some(transcription(s, st)),
        plenty_ui::settings::ids::NOTIFICATIONS => Some(notifications(s)),
        plenty_ui::settings::ids::PERMISSIONS => Some(permissions(a)),
        _ => None,
    }
}

/// Your data's own part: the app's zip, recordings as sound files, Space used.
pub fn your_data(space: &[(String, String)]) -> Vec<Section> {
    let mut sp: Vec<Row> = space
        .iter()
        // plain lines: they looked tappable and did nothing (the alignment findings)
        .map(|(k, v)| make::note(&format!("{k}: {v}")))
        .collect();
    sp.insert(0, make::note(&w("rec_storage_note")));
    vec![
        make::section(
            Some(&w("rec_own_formats")),
            vec![
                make::chooser_row(
                    &w("rec_import_file"),
                    &w("rec_import_file_info"),
                    "import",
                    "rec_import_file",
                ),
                make::chooser_row(
                    &w("rec_export_all"),
                    &w("rec_export_all_info"),
                    "export",
                    "rec_export_all",
                ),
            ],
        ),
        make::section(
            Some(&w("rec_folder_section")),
            vec![
                make::action(
                    &w("rec_folder_save"),
                    Some(&w("rec_folder_save_info")),
                    "rec_folder_save",
                    None,
                    false,
                ),
                make::action(
                    &w("rec_folder_add"),
                    Some(&w("rec_folder_add_info")),
                    "rec_folder_add",
                    None,
                    false,
                ),
            ],
        ),
        make::section(Some(&w("rec_space_used")), sp),
    ]
}

/// Privacy's Going online rows (family answer 27): Plenty Connect and FUTO's downloads.
pub fn online() -> Vec<Row> {
    vec![
        make::note(&w("rec_online_connect")),
        make::note(&w("rec_online_futo")),
    ]
}

/// What this app sends, for Plenty Connect's page: (kind, words, on).
pub fn kinds(send_recordings: bool, send_settings: bool) -> Vec<(String, String, bool)> {
    vec![
        ("recordings".into(), w("rec_sync_kind"), send_recordings),
        ("settings".into(), w("rec_sync_settings"), send_settings),
    ]
}

/// Sets one of Voice Recorder's own settings from a page. None when it isn't one of them; otherwise the key.
pub fn own_key(key: &str) -> bool {
    [
        "format",
        "quality",
        "rate",
        "channels",
        "mic",
        "noise",
        "agc",
        "screen_on",
        "start_now",
        "location",
        "skip_silence",
        "transcription",
        "transcribe_on_start",
        "notify_recording",
        "notify_transcribing",
        "notify_stopped",
    ]
    .contains(&key)
}

/// A settings value as the kept settings hold it.
pub fn json_of(v: &Value) -> serde_json::Value {
    match v {
        Value::Bool(b) => serde_json::Value::Bool(*b),
        Value::Int(n) => serde_json::Value::from(*n),
        Value::Text(t) => serde_json::Value::String(t.clone()),
    }
}

/// The words for a format's short line ("M4A · 44.1 kHz · Mono").
pub fn spec_words(f: Format, rate: u32, channels: u16) -> String {
    recorder::format::Spec {
        format: f,
        rate,
        channels,
        quality: Quality::High,
    }
    .describe(&w("rec_mono"), &w("rec_stereo"))
}
