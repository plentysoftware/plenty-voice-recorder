//! Voice Recorder's screens (handover §5, §6): Recordings and Starred (grouped by day, sort, search finding words in
//! transcripts, Name it, the player card, the Record tab with the time while recording, holding it for Quick
//! record), selecting (Star, Share, Delete with Undo, ⋮ with Save to a folder), New recording (the spec for this one,
//! transcription, the big round Record button, the first recording's question), Recording (the live waveform, marks,
//! the transcript as it's said, Discard · Pause · Save, "Saved “Recording 4” · Name it"), a recording (the player
//! with speed and skip silence, markers, the description, the transcript with find, fix a word, copy, share, save as
//! a file, transcribe, the details, share and where it's kept, rename, trim or cut, delete) and Trim or cut.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use plenty_ui::share::{Place, Sheet};
use plenty_ui::waveform;
use recorder::format::{khz, Format, Quality, Spec};
use recorder::list::{self, Sort};
use recorder::recording::duration;
use recorder::transcript::{self, clock};
use recorder_logic::session::Paused;
use recorder_logic::state::{trim, Cut};
use serde_json::Value as Json;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::audio::{self, Sound};
use crate::kept::lock;
use crate::{
    ask_text, ask_ticks, choose, confirm, count, fill, floats, menu, menu_ticked, on, say,
    say_undo, show_settings, st_mut, w, AppPhone, RDetail, RLine, RRow, RecorderWindow, Tab, Ui,
};

/// What the screens remember.
#[derive(Default)]
pub(crate) struct State {
    /// Each list row's recording (None for a group label).
    ids: Vec<Option<String>>,
    /// Selected recordings.
    selected: Vec<String>,
    /// The recording open (screen 10).
    open: String,
    /// Find in the transcript: the matches and which one.
    hits: Vec<usize>,
    hit: usize,
    /// The transcript line being fixed.
    line: usize,
    /// New recording: this one's spec, microphone, transcription.
    spec: Option<Spec>,
    mic: (i32, bool),
    tr: bool,
    /// Trim: keep (or cut), from and to (ms), the length.
    keep: bool,
    from: u64,
    to: u64,
    of: u64,
    /// Where Back goes from the recording screen and New recording.
    back_to: i32,
    /// A permission asked for, and what to do when it's allowed.
    waiting: Option<String>,
    /// The details rows' meaning (for taps).
    detail_kinds: Vec<&'static str>,
    /// A recording saved without a name (Name it).
    unnamed: Option<String>,
}

fn sound(phone: &dyn AppPhone) -> Option<Arc<dyn Sound>> {
    phone.sound()
}

fn tz() -> jiff::tz::TimeZone {
    crate::zone()
}

/// The words that don't change.
pub(crate) fn words(win: &RecorderWindow, st: &mut Ui) {
    let tabs = vec![
        Tab {
            label: w("rec_tab_recordings").into(),
            icon: icon("list"),
            action: false,
        },
        Tab {
            label: w("rec_tab_record").into(),
            icon: icon("mic"),
            action: true,
        },
        Tab {
            label: w("rec_tab_starred").into(),
            icon: icon("star"),
            action: false,
        },
    ];
    win.set_tabs(ModelRc::new(VecModel::from(tabs)));
    win.set_search_hint(w("rec_search").into());
    win.set_rec_line(w("rec_tab_recording_line").into());
    win.set_n_title(w("rec_new_recording").into());
    win.set_n_name_label(w("rec_name").into());
    win.set_n_this_label(w("rec_this_recording").into());
    win.set_n_tr_label(w("rec_transcription").into());
    win.set_n_defaults(w("rec_change_defaults").into());
    win.set_n_tap(w("rec_tap_to_start").into());
    win.set_n_record(w("rec_record").into());
    win.set_l_name_hint(w("rec_name_later_hint").into());
    win.set_l_discard(w("rec_discard").into());
    win.set_l_save(w("rec_save").into());
    win.set_l_footer(w("rec_screen_off").into());
    win.set_o_tr_about(w("rec_transcript_about_title").into());
    win.set_o_tr_hint(SharedString::new());
    win.set_t_title(w("rec_trim_cut").into());
    win.set_t_trim_label(w("rec_trim").into());
    win.set_t_cut_label(w("rec_cut").into());
    win.set_t_hint(w("rec_trim_hint").into());
    win.set_t_start_here(w("rec_trim_start_here").into());
    win.set_t_play_part(w("rec_trim_play").into());
    win.set_t_end_here(w("rec_trim_end_here").into());
    win.set_le_delete(w("rec_line_delete").into());
    let _ = st;
}

fn icon(name: &str) -> slint::Image {
    plenty_ui::icons::svg(name)
        .and_then(|b| slint::Image::load_from_svg_data(b).ok())
        .unwrap_or_default()
}

// ---------------------------------------------------------------- the tabs

/// Opens a tab (0 Recordings, 2 Starred), remembering it.
pub(crate) fn go_tab(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, tab: i32) {
    let tab = if tab == 2 { 2 } else { 0 };
    let _ = st.r().set(
        "filter",
        Json::from(if tab == 2 { "starred" } else { "all" }),
    );
    win.set_tab(tab);
    st.s.selected.clear();
    win.set_selecting(false);
    show_main(win, st, phone);
    win.set_screen(0);
}

fn speed_label(sp: f32) -> String {
    recorder::settings::speed_label(sp)
}

/// The main screen's list, player card and Record tab.
pub(crate) fn show_main(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let now = phone.now();
    let h24 = st.region(phone).use_24_hour();
    let first = st.week_start(phone);
    let joined = Ui::joined(phone);
    let starred = recorder::settings::tab(&st.r().settings) == "starred";
    win.set_tab(if starred { 2 } else { 0 });
    win.set_main_title(
        w(if starred {
            "rec_starred"
        } else {
            "rec_recordings"
        })
        .into(),
    );
    let q = win.get_main_search().to_string();
    let play = audio::play_view();
    let files = st.r().files.clone();
    let (rows, ids, footer, empty) = {
        let r = st.r();
        let all = r.lib.all();
        let sort = Sort::of(&recorder::json::text_or(&r.settings, "sort", "newest"));
        let cards = list::filtered(&all, starred, &q, sort);
        let mut rows = Vec::new();
        let mut ids = Vec::new();
        let empty = if all.is_empty() {
            Some((w("rec_none"), w("rec_none_hint")))
        } else if cards.is_empty() && q.trim().is_empty() && starred {
            Some((w("rec_none_starred"), w("rec_none_starred_hint")))
        } else if cards.is_empty() {
            Some((w("rec_none_match"), String::new()))
        } else {
            None
        };
        let footer = list::footer(&all, joined);
        for (label, group) in list::grouped(cards, sort, now, &tz(), first) {
            if !label.is_empty() {
                rows.push(RRow {
                    kind: 0,
                    label: label.into(),
                    ..RRow::default()
                });
                ids.push(None);
            }
            for c in group {
                let rr = c.recording;
                let pending = audio::pending(&files, &rr.id);
                let (third, accent) = if pending > 0 {
                    (w("rec_transcribing_short") + "…", true)
                } else if let Some(m) = c.matched {
                    (format!("“{}”", m.text), false)
                } else {
                    (rr.note.lines().next().unwrap_or("").to_string(), false)
                };
                let mut line = list::card_line(rr, now, &tz(), h24);
                if rr.theirs() {
                    line.push_str(&format!(" · {}", fill("rec_theirs", &[&w("rec_someone")])));
                } else if rr.local {
                    line.push_str(&format!(" · {}", w("rec_phone_only")));
                }
                let cloud = if !joined || rr.local || rr.theirs() {
                    0
                } else if !rr.hash.is_empty() && !rr.dirty {
                    1
                } else {
                    2
                };
                let playing = play.id == rr.id && play.playing;
                rows.push(RRow {
                    kind: 1,
                    label: SharedString::new(),
                    name: rr.name.clone().into(),
                    line: line.clone().into(),
                    third: third.into(),
                    third_accent: accent,
                    playing,
                    starred: rr.starred,
                    transcript: !rr.transcript.is_empty(),
                    cloud,
                    name_it: rr.needs_name(),
                    selected: st.s.selected.contains(&rr.id),
                    spoken: format!("{}. {line}", rr.name).into(),
                });
                ids.push(Some(rr.id.clone()));
            }
        }
        (rows, ids, footer, empty)
    };
    st.s.ids = ids;
    // no recordings at all: one line and one button, no search or sort (Standard §6.2)
    win.set_nothing_yet(matches!(&empty, Some((t, _)) if *t == w("rec_none")));
    win.set_rows(ModelRc::new(VecModel::from(rows)));
    win.set_footer(footer.into());
    match empty {
        Some((t, l)) if q.trim().is_empty() || t == w("rec_none") => {
            win.set_empty_title(t.into());
            win.set_empty_line(l.into());
        }
        Some((t, _)) => {
            win.set_empty_title(SharedString::new());
            win.set_footer(t.into());
        }
        None => {
            win.set_empty_title(SharedString::new());
            win.set_empty_line(SharedString::new());
        }
    }
    win.set_select_count(fill("rec_one_selected", &[&st.s.selected.len().to_string()]).into());
    show_player_card(win, st);
    show_record_tab(win);
}

fn show_player_card(win: &RecorderWindow, st: &Ui) {
    let p = audio::play_view();
    let name = st.r().lib.get(&p.id).map(|r| r.name.clone());
    win.set_pl_shown(name.is_some());
    if let Some(n) = name {
        win.set_pl_title(n.into());
        win.set_pl_line(
            if p.fetching {
                w("rec_fetching")
            } else {
                waveform::of(p.at, p.of)
            }
            .into(),
        );
        win.set_pl_progress(waveform::fraction(p.at, p.of));
        win.set_pl_playing(p.playing);
        win.set_pl_speed(speed_label(p.speed).into());
        win.set_pl_speed_spoken(fill("rec_speed", &[&speed_label(p.speed)]).into());
    }
}

fn show_record_tab(win: &RecorderWindow) {
    let v = audio::live();
    win.set_rec_on(v.on);
    let t = waveform::clock(u64::try_from(v.ms).unwrap_or(0));
    win.set_rec_time(t.clone().into());
    win.set_rec_spoken(
        if v.on {
            fill("rec_tab_recording_spoken", &[&t])
        } else {
            w("rec_tab_record_spoken")
        }
        .into(),
    );
}

/// The 250 ms tick: the recording's time and waveform, the player's place.
pub(crate) fn fast_tick(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if let Some(s) = sound(phone) {
        if let Some(words) = audio::check_room(s.as_ref(), &st.rec) {
            say(win, Some(words));
        }
    }
    match win.get_screen() {
        0 => {
            show_player_card(win, st);
            show_record_tab(win);
            let p = audio::play_view();
            if !p.playing && win.get_pl_playing() {
                show_main(win, st, phone);
            }
        }
        10 => show_player(win, st),
        12 => show_live(win, st, phone),
        _ => {}
    }
}

fn row_id(st: &Ui, i: i32) -> Option<String> {
    usize::try_from(i)
        .ok()
        .and_then(|i| st.s.ids.get(i))
        .cloned()
        .flatten()
}

/// Plays one from the list (or pauses it), fetching it from the server first when it's only there.
fn play_from_list(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(s) = sound(phone) else { return };
    let (path, speed, skip) = {
        let r = st.r();
        (
            r.sound(id),
            recorder::settings::speed(&r.settings),
            recorder::settings::flag(&r.settings, "skip_silence"),
        )
    };
    match path {
        Some(p) => audio::play(&s, id, p, 0, speed, skip),
        None => fetch_then(win, st, phone, id, true),
    }
    show_main(win, st, phone);
}

pub(crate) fn play_row_id(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    play_from_list(win, st, phone, id);
}

/// A recording only on the server: fetched, then played (or shown).
fn fetch_then(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str, play: bool) {
    let Some(c) = phone.client() else {
        say(win, Some(w("rec_cant_fetch")));
        return;
    };
    audio::fetching(id, true);
    let rec = st.rec.clone();
    let id = id.to_string();
    let now = phone.now();
    let s = sound(phone);
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let r = {
            let mut g = lock(&rec);
            recorder_logic::connect::fetch_sound(&mut g, &crate::kept::ClientServer(&c), &id, now)
        };
        audio::fetching(&id, false);
        if r.is_ok() && play {
            if let Some(s) = s {
                let (path, speed, skip) = {
                    let g = lock(&rec);
                    (
                        g.sound(&id),
                        recorder::settings::speed(&g.settings),
                        recorder::settings::flag(&g.settings, "skip_silence"),
                    )
                };
                if let Some(p) = path {
                    audio::play(&s, &id, p, 0, speed, skip);
                }
            }
        }
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                if let Err(e) = r {
                    win.set_can_undo(false);
                    win.set_message(e.into());
                }
                win.invoke_tick();
            }
        });
    });
}

fn toggle_select(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if let Some(i) = st.s.selected.iter().position(|x| x == id) {
        st.s.selected.remove(i);
    } else {
        st.s.selected.push(id.to_string());
    }
    win.set_selecting(!st.s.selected.is_empty());
    show_main(win, st, phone);
}

/// Record tapped: New recording, or straight away with "Start recording straight away"; while recording, the
/// recording screen.
fn record_tapped(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if audio::recording() {
        open_live(win, st, phone);
        return;
    }
    if recorder::settings::flag(&st.r().settings, "start_now") {
        quick_record(win, st, phone);
    } else {
        open_new(win, st, phone);
    }
}

/// Quick record: recording at once with the Recording settings, no screen first and no name.
pub(crate) fn quick_record(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if audio::recording() {
        open_live(win, st, phone);
        return;
    }
    let Some(s) = sound(phone) else { return };
    let settings = st.r().settings.clone();
    let (spec, mic) = audio::spec_for(s.as_ref(), &settings);
    st.s.spec = Some(spec);
    st.s.mic = mic;
    st.s.tr = recorder::settings::flag(&settings, "transcription")
        && recorder::settings::flag(&settings, "transcribe_on_start")
        && has_model(st)
        && phone.can_transcribe();
    if win.get_screen() != 12 {
        st.s.back_to = 0;
    }
    begin(win, st, phone, String::new());
}

fn has_model(st: &Ui) -> bool {
    let r = st.r();
    recorder_logic::models::choice(&r.files, &r.store_dir, &r.settings).is_some()
}

/// Starts recording (after the microphone is allowed).
fn begin(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, name: String) {
    if !phone.allowed("microphone") {
        st.s.waiting = Some(format!("microphone:{name}"));
        phone.ask("microphone");
        if !phone.allowed("notifications") {
            phone.ask("notifications");
        }
        return;
    }
    let Some(s) = sound(phone) else { return };
    let Some(spec) = st.s.spec else { return };
    audio::stop_playing(&s);
    let r = audio::start(s.clone(), &st.rec, spec, st.s.mic, st.s.tr, &name);
    match r {
        Ok(()) => {
            if recorder::settings::flag(&st.r().settings, "location") && phone.allowed("location") {
                phone.location(Box::new(|place| {
                    if let Some(p) = place {
                        audio::set_place(&p);
                    }
                }));
            }
            phone.keep_screen_on(recorder::settings::flag(&st.r().settings, "screen_on"));
            win.set_l_name(name.into());
            open_live(win, st, phone);
        }
        Err(e) => say(win, Some(e)),
    }
}

/// Called when a permission was asked for while switching something on.
pub(crate) fn after_permission(_what: &str) {}

/// Back in front after Android's permission question.
pub(crate) fn permission_answered(
    win: &RecorderWindow,
    st: &Rc<RefCell<Ui>>,
    phone: &Rc<dyn AppPhone>,
) {
    let Ok(mut s) = st.try_borrow_mut() else {
        return;
    };
    let Some(waiting) = s.s.waiting.take() else {
        return;
    };
    if let Some(name) = waiting.strip_prefix("microphone:") {
        if phone.allowed("microphone") {
            begin(win, &mut s, phone.as_ref(), name.to_string());
        } else {
            say(win, Some(w("rec_needs_mic")));
        }
    }
}

// ---------------------------------------------------------------- new recording

fn open_new(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let settings = st.r().settings.clone();
    let (spec, mic) = match sound(phone) {
        Some(s) => audio::spec_for(s.as_ref(), &settings),
        None => (recorder::settings::spec(&settings), (0, false)),
    };
    st.s.spec = Some(spec);
    st.s.mic = mic;
    st.s.tr = recorder::settings::flag(&settings, "transcription")
        && recorder::settings::flag(&settings, "transcribe_on_start");
    st.s.back_to = win.get_screen();
    let next = st.r().lib.next_name(&w("rec_recording_word"));
    win.set_n_name(SharedString::new());
    win.set_n_name_hint(next.into());
    win.set_n_details_open(false);
    show_new(win, st, phone);
    win.set_screen(11);
}

/// After the first recording ever is saved, the question about transcription (it came before the recorder, so a
/// question stood between Record and recording: the click-through).
fn ask_transcription_once(win: &RecorderWindow, st: &mut Ui) {
    if recorder::settings::flag(&st.r().settings, "asked_transcription") {
        return;
    }
    let _ = st.r().set("asked_transcription", true.into());
    confirm(
        win,
        st,
        "ask_transcribe",
        &w("rec_ask_transcribe_title"),
        &w("rec_ask_transcribe_body"),
        &w("rec_ask_transcribe_yes"),
        &w("rec_ask_transcribe_no"),
        false,
    );
}

fn show_new(win: &RecorderWindow, st: &Ui, phone: &dyn AppPhone) {
    let Some(spec) = st.s.spec else { return };
    let mut rows = vec![RDetail {
        label: w("rec_format").into(),
        value: spec.format.label().into(),
        tappable: true,
    }];
    if spec.format.has_quality() {
        rows.push(RDetail {
            label: w("rec_quality").into(),
            value: format!(
                "{} · {} kbps",
                w(if spec.quality == Quality::High {
                    "rec_quality_high"
                } else {
                    "rec_quality_standard"
                }),
                spec.bitrate() / 1000
            )
            .into(),
            tappable: true,
        });
    }
    if spec.format.has_rate() {
        rows.push(RDetail {
            label: w("rec_rate").into(),
            value: khz(spec.rate).into(),
            tappable: true,
        });
        rows.push(RDetail {
            label: w("rec_channels").into(),
            value: w(if spec.channels == 2 {
                "rec_stereo"
            } else {
                "rec_mono"
            })
            .into(),
            tappable: true,
        });
    } else {
        rows.push(RDetail {
            label: w("rec_rate").into(),
            value: w("rec_3gp_fixed").into(),
            tappable: false,
        });
    }
    let mic_word = {
        let m = recorder::json::text_or(&st.r().settings, "mic", recorder::settings::MIC_AUTO);
        w(&format!("rec_mic_{m}"))
    };
    rows.push(RDetail {
        label: w("rec_microphone").into(),
        value: mic_word.into(),
        tappable: true,
    });
    let summary: Vec<String> = rows
        .iter()
        .filter(|r| r.tappable)
        .map(|r| r.value.to_string())
        .collect();
    win.set_n_summary(summary.join(" · ").into());
    win.set_n_change(w("rec_change_this").into());
    win.set_n_rows(ModelRc::new(VecModel::from(rows)));
    win.set_n_note(
        if st.s.mic.1 {
            w("rec_bluetooth_note")
        } else {
            String::new()
        }
        .into(),
    );
    let model = {
        let r = st.r();
        let installed = recorder_logic::models::installed(&r.files, &r.store_dir);
        recorder::models::current(&installed, &recorder::json::text(&r.settings, "model"))
            .map(|m| m.name.clone())
    };
    win.set_n_tr_needs(model.is_none() || !phone.can_transcribe());
    match model {
        Some(_) if !phone.can_transcribe() => {
            win.set_n_tr_title(w("rec_transcribe_this").into());
            win.set_n_tr_line(w("rec_transcription_old_phone").into());
        }
        Some(name) => {
            win.set_n_tr_title(w("rec_transcribe_this").into());
            win.set_n_tr_on(st.s.tr);
            win.set_n_tr_line(
                if st.s.tr {
                    fill("rec_transcribe_this_on", &[&name])
                } else {
                    w("rec_transcribe_this_off")
                }
                .into(),
            );
        }
        None => {
            win.set_n_tr_title(w("rec_transcribe_needs_model").into());
            win.set_n_tr_line(w("rec_transcribe_needs_model_info").into());
        }
    }
}

fn open_settings_page(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, page: &str) {
    st.nav = plenty_ui::shared::Nav::default();
    st.nav.open(page);
    show_settings(win, st, phone);
    win.set_screen(1);
}

// ---------------------------------------------------------------- recording

/// The recording screen.
pub(crate) fn open_live(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if !audio::recording() {
        go_tab(win, st, phone, win.get_tab());
        return;
    }
    if win.get_screen() != 12 && win.get_screen() != 11 {
        st.s.back_to = win.get_screen();
    }
    win.set_l_name(audio::live().name.into());
    show_live(win, st, phone);
    win.set_screen(12);
}

pub(crate) fn show_live(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let v = audio::live();
    if !v.on {
        return;
    }
    let _ = phone;
    win.set_l_time(waveform::clock(u64::try_from(v.ms).unwrap_or(0)).into());
    win.set_l_bars(floats(waveform::latest(&v.bars, 64)));
    win.set_l_paused(v.paused.is_some());
    win.set_l_status(
        w(match v.paused {
            Some(Paused::Call) => "rec_paused_call",
            Some(Paused::MicTaken) => "rec_paused_mic",
            Some(Paused::ByYou) => "rec_paused",
            None => "rec_recording",
        })
        .into(),
    );
    if let Some(spec) = v.spec {
        let mic = if st.s.mic.1 {
            w("rec_mic_bluetooth")
        } else {
            w("rec_mic_builtin")
        };
        win.set_l_spec(
            format!(
                "{} · {mic}",
                crate::pages::spec_words(spec.format, spec.rate, spec.channels)
            )
            .into(),
        );
    }
    win.set_l_mark(
        if v.marks.is_empty() {
            w("rec_mark")
        } else {
            fill("rec_mark_n", &[&v.marks.len().to_string()])
        }
        .into(),
    );
    win.set_l_pause(
        w(if v.paused.is_some() {
            "rec_carry_on"
        } else {
            "rec_pause"
        })
        .into(),
    );
    let tr_possible = has_model(st);
    win.set_l_tr_shown(tr_possible);
    win.set_l_tr_on(v.transcribing);
    win.set_l_tr_pill(
        w(if v.transcribing {
            "rec_transcribing"
        } else {
            "rec_transcribe_paused"
        })
        .into(),
    );
    let lines = st
        .r()
        .lib
        .get(&v.id)
        .map(|r| r.transcript.clone())
        .unwrap_or_default();
    win.set_l_tr_hint(
        if !v.transcribing {
            w("rec_transcript_off_hint")
        } else if lines.is_empty() {
            w("rec_transcript_hint")
        } else {
            String::new()
        }
        .into(),
    );
    win.set_l_lines(lines_model(&lines, None, &[]));
}

fn lines_model(lines: &[transcript::Line], now: Option<usize>, hits: &[usize]) -> ModelRc<RLine> {
    ModelRc::new(VecModel::from(
        lines
            .iter()
            .enumerate()
            .map(|(i, l)| RLine {
                time: clock(l.start, false).into(),
                text: l.text.clone().into(),
                now: now == Some(i),
                hit: hits.contains(&i),
            })
            .collect::<Vec<_>>(),
    ))
}

fn author(phone: &dyn AppPhone) -> String {
    phone
        .client()
        .filter(|c| c.is_joined())
        .and_then(|c| c.person_name())
        .unwrap_or_default()
}

/// The recording ended while its screen was open (Save from the notification or a widget, the phone stopping it):
/// the screen goes back to where it came from, showing what was kept.
pub(crate) fn live_over(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    phone.keep_screen_on(false);
    let back = st.s.back_to;
    if back == 10 && !st.s.open.is_empty() {
        win.set_screen(10);
    } else {
        go_tab(win, st, phone, win.get_tab());
    }
    phone.widgets_changed();
}

fn saved(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(s) = sound(phone) else { return };
    let (words, id, unnamed) = audio::save(s.as_ref(), &st.rec, &author(phone));
    phone.keep_screen_on(false);
    st.s.unnamed = if unnamed { id } else { None };
    let back = st.s.back_to;
    if back == 10 && !st.s.open.is_empty() {
        win.set_screen(10);
    } else {
        go_tab(win, st, phone, win.get_tab());
    }
    phone.run_job(crate::jobs::SYNC, true);
    phone.widgets_changed();
    if unnamed {
        st.undo = None;
        win.set_message_action(w("rec_name_it").into());
        win.set_can_undo(true);
        win.set_message(words.into());
    } else {
        say(win, Some(words));
    }
    ask_transcription_once(win, st);
}

// ---------------------------------------------------------------- a recording

/// Opens a recording (with the words already in Find when it came from a search).
pub(crate) fn open_recording(
    win: &RecorderWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    find: Option<String>,
) {
    if st.r().lib.get(id).is_none() {
        return;
    }
    st.s.open = id.to_string();
    // on a wide screen another recording opens from the list beside: where this one came back to stays the same
    if win.get_screen() != 10 {
        st.s.back_to = win.get_screen();
    }
    win.set_o_find(find.clone().unwrap_or_default().into());
    let (path, speed, skip) = {
        let r = st.r();
        (
            r.sound(id),
            recorder::settings::speed(&r.settings),
            recorder::settings::flag(&r.settings, "skip_silence"),
        )
    };
    if let (Some(s), Some(p)) = (sound(phone), path) {
        if !audio::recording() {
            audio::load(&s, id, p, speed, skip);
        }
    }
    find_changed(st, find.as_deref().unwrap_or(""));
    show_recording(win, st, phone);
    // two columns: another recording chosen from the list beside it opens at the same depth (Plenty Core 0.33.0)
    if win.get_screen() == 10 {
        win.invoke_refocus();
    }
    win.set_screen(10);
}

fn find_changed(st: &mut Ui, q: &str) {
    let lines = st
        .r()
        .lib
        .get(&st.s.open)
        .map(|r| r.transcript.clone())
        .unwrap_or_default();
    st.s.hits = if q.trim().is_empty() {
        Vec::new()
    } else {
        transcript::find_all(&lines, q)
    };
    st.s.hit = 0;
}

fn show_player(win: &RecorderWindow, st: &Ui) {
    let p = audio::play_view();
    let Some(r) = st.r().lib.get(&st.s.open).cloned() else {
        return;
    };
    let of = if p.id == r.id && p.of > 0 {
        p.of
    } else {
        u64::try_from(r.seconds).unwrap_or(0) * 1000
    };
    let at = if p.id == r.id { p.at } else { 0 };
    win.set_o_at(waveform::fraction(at, of));
    win.set_o_time_at(waveform::clock(at).into());
    win.set_o_time_of(waveform::clock(of).into());
    win.set_o_wave_spoken(
        fill(
            "rec_position_of",
            &[&waveform::clock(at), &waveform::clock(of)],
        )
        .into(),
    );
    win.set_o_playing(p.id == r.id && p.playing);
    let speed = if p.id == r.id && p.speed > 0.0 {
        p.speed
    } else {
        recorder::settings::speed(&st.r().settings)
    };
    win.set_o_speed(speed_label(speed).into());
    win.set_o_speed_spoken(fill("rec_speed", &[&speed_label(speed)]).into());
    win.set_o_skip(if p.id == r.id {
        p.skip
    } else {
        recorder::settings::flag(&st.r().settings, "skip_silence")
    });
    win.set_o_status(
        if p.id == r.id && p.fetching {
            w("rec_fetching")
        } else if p.id == r.id {
            p.problem.clone()
        } else {
            String::new()
        }
        .into(),
    );
    let now_line = if p.id == r.id && p.playing {
        recorder_logic::state::line_at(&r.transcript, i64::try_from(at).unwrap_or(0))
    } else {
        None
    };
    if win.get_o_lines().row_count_any() != r.transcript.len() || p.playing {
        win.set_o_lines(lines_model(&r.transcript, now_line, &st.s.hits));
    }
}

trait Rows {
    fn row_count_any(&self) -> usize;
}

impl Rows for ModelRc<RLine> {
    fn row_count_any(&self) -> usize {
        use slint::Model;
        self.row_count()
    }
}

pub(crate) fn show_recording(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(r) = st.r().lib.get(&st.s.open).cloned() else {
        go_tab(win, st, phone, win.get_tab());
        return;
    };
    let me = phone.client().and_then(|c| c.person_id());
    let can_edit =
        !r.theirs() || plenty_ui::share::can_edit(Some(&r.share), Some(&r.owner), me.as_deref());
    win.set_o_title(r.name.clone().into());
    win.set_o_starred(r.starred);
    win.set_o_can_edit(can_edit);
    win.set_o_can_share(!r.theirs());
    let files = st.r().files.clone();
    let of = u64::try_from(r.seconds).unwrap_or(0) * 1000;
    if let Some(s) = sound(phone) {
        let bars = audio::bars(&s, &files, &r.id, st.r().sound(&r.id)).unwrap_or_default();
        win.set_o_bars(floats(waveform::fit(&bars, 96)));
    }
    win.set_o_marks(floats(waveform::markers(&r.markers, of.max(1))));
    win.set_o_has_description(!r.note.is_empty());
    win.set_o_description(
        if !r.note.is_empty() {
            r.note.clone()
        } else if can_edit {
            w("rec_description_add")
        } else {
            w("rec_description_none")
        }
        .into(),
    );
    // the transcript
    let pending = audio::pending(&files, &r.id);
    win.set_o_tr_has(!r.transcript.is_empty());
    win.set_o_tr_working(pending > 0);
    let state = audio::worker_state();
    win.set_o_tr_status(
        if pending > 0 {
            match state {
                Some(recorder_logic::transcribe::Done::NoModel) => w("rec_transcribe_no_model"),
                Some(recorder_logic::transcribe::Done::WontLoad(e)) => e,
                _ => count("rec_transcribing_left", i64::try_from(pending).unwrap_or(0)),
            }
        } else if r.transcript.is_empty() {
            w("rec_transcript_none")
        } else {
            st.s.hits.is_empty().then(String::new).unwrap_or_default()
        }
        .into(),
    );
    win.set_o_find_count(
        if win.get_o_find().trim().is_empty() {
            String::new()
        } else if st.s.hits.is_empty() {
            w("rec_find_none")
        } else {
            fill(
                "rec_find_n_of",
                &[&(st.s.hit + 1).to_string(), &st.s.hits.len().to_string()],
            )
        }
        .into(),
    );
    win.set_o_tr_button(
        if pending > 0 {
            w("rec_transcribe_stop")
        } else if !can_edit || r.file.is_empty() && r.hash.is_empty() {
            String::new()
        } else if r.transcript.is_empty() {
            w("rec_transcribe")
        } else {
            w("rec_transcribe_again")
        }
        .into(),
    );
    win.set_o_lines(lines_model(&r.transcript, None, &st.s.hits));
    // the details
    let mut rows = Vec::new();
    let mut kinds = Vec::new();
    let mut add = |label: String, value: String, kind: &'static str| {
        rows.push(RDetail {
            tappable: !kind.is_empty(),
            label: label.into(),
            value: value.into(),
        });
        kinds.push(kind);
    };
    let codec = match r.kind() {
        Some(Format::M4a) => w("rec_codec_aac"),
        Some(Format::Wav) => w("rec_codec_pcm"),
        Some(Format::Flac) => w("rec_codec_flac"),
        Some(Format::Mp3) => w("rec_codec_mp3"),
        Some(Format::ThreeGp) => w("rec_codec_amr"),
        None => String::new(),
    };
    let label = r
        .kind()
        .map(|f| f.label().to_string())
        .unwrap_or_else(|| r.ext.to_uppercase());
    add(
        w("rec_format"),
        if codec.is_empty() {
            label
        } else {
            format!("{label} · {codec}")
        },
        "",
    );
    if r.rate > 0 {
        add(w("rec_rate"), khz(u32::try_from(r.rate).unwrap_or(0)), "");
    }
    if r.channels > 0 {
        add(
            w("rec_channels"),
            w(if r.channels == 2 {
                "rec_stereo"
            } else {
                "rec_mono"
            }),
            "",
        );
    }
    if r.bitrate > 0 {
        add(w("rec_bitrate"), format!("{} kbps", r.bitrate / 1000), "");
    }
    add(w("rec_duration"), duration(r.seconds), "");
    if r.size > 0 {
        add(
            w("rec_size"),
            recorder_logic::data::size_words(u64::try_from(r.size).unwrap_or(0)),
            "",
        );
    }
    let h24 = st.region(phone).use_24_hour();
    add(
        w("rec_created"),
        list::when(r.made, i64::MAX / 4, &tz(), h24) + &format!(", {}", time_of(r.made, h24)),
        "",
    );
    add(
        w("rec_author"),
        if r.author.is_empty() || !r.theirs() {
            w("rec_author_you")
        } else {
            r.author.clone()
        },
        "",
    );
    if !r.device.is_empty() {
        add(w("rec_recorded_on"), r.device.clone(), "");
    }
    if !r.place.is_empty() && !r.theirs() {
        add(w("rec_location"), r.place.clone(), "place");
    }
    if !r.markers.is_empty() {
        add(
            w("rec_markers"),
            count("rec_marks", i64::try_from(r.markers.len()).unwrap_or(0)),
            "markers",
        );
    }
    let kept = if r.theirs() {
        w("rec_kept_theirs")
    } else if r.local {
        w("rec_phone_only")
    } else if r.file.is_empty() {
        w("rec_on_server_only")
    } else if !r.hash.is_empty() {
        w("rec_kept_both")
    } else {
        w("rec_kept_phone")
    };
    let shared = r.share.starts_with("household") || r.share.starts_with("people");
    add(
        w("rec_kept"),
        if shared {
            format!("{kept} · {}", w("rec_shared"))
        } else {
            kept
        },
        if r.file.is_empty() { "fetch" } else { "" },
    );
    win.set_o_details(ModelRc::new(VecModel::from(rows)));
    st.s.detail_kinds = kinds;
    show_player(win, st);
    // on a wide screen the list stays beside it (tablets and sideways): kept up with a star, a new name, a delete
    if win.get_wide() {
        show_main(win, st, phone);
    }
}

fn time_of(ms: i64, h24: bool) -> String {
    let z = jiff::Timestamp::from_millisecond(ms)
        .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
        .to_zoned(tz());
    let (h, m) = (z.hour(), z.minute());
    if h24 {
        format!("{h:02}:{m:02}")
    } else {
        format!(
            "{}:{m:02} {}",
            if h % 12 == 0 { 12 } else { h % 12 },
            if h < 12 { "am" } else { "pm" }
        )
    }
}

fn open_id(st: &Ui) -> String {
    st.s.open.clone()
}

fn play_open(st: &mut Ui, phone: &dyn AppPhone, from: Option<u64>) -> bool {
    let Some(s) = sound(phone) else { return false };
    let id = open_id(st);
    let (path, speed, skip) = {
        let r = st.r();
        (
            r.sound(&id),
            recorder::settings::speed(&r.settings),
            recorder::settings::flag(&r.settings, "skip_silence"),
        )
    };
    let Some(p) = path else { return false };
    let v = audio::play_view();
    if v.id == id && v.problem.is_empty() {
        if let Some(ms) = from {
            audio::seek(&s, ms);
            if !v.playing {
                audio::toggle(&s);
            }
        } else {
            audio::toggle(&s);
        }
    } else {
        audio::play(&s, &id, p, from.unwrap_or(0), speed, skip);
    }
    true
}

fn rec_menu(win: &RecorderWindow, st: &mut Ui) {
    let Some(r) = st.r().lib.get(&st.s.open).cloned() else {
        return;
    };
    let mut items = vec![
        (w("rec_rename"), "rename".to_string(), false),
        (w("rec_description"), "describe".to_string(), false),
    ];
    if !r.theirs() {
        if !r.file.is_empty() {
            items.push((w("rec_trim_cut"), "trim".into(), false));
        }
        items.push((w("rec_where_kept"), "where".into(), false));
        items.push((w("rec_delete"), "delete".into(), true));
    }
    menu(win, st, "rec", items);
}

fn share_menu(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let mut items = vec![
        (w("rec_share_app"), "share_app".to_string(), false),
        (w("rec_send_nearby"), "share_nearby".to_string(), false),
    ];
    if Ui::joined(phone) {
        items.push((w("rec_share_people"), "share_people".into(), false));
    }
    menu(win, st, "share", items);
}

fn share_files(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, ids: &[String]) {
    let files: Vec<(PathBuf, String)> = {
        let r = st.r();
        ids.iter()
            .filter_map(|id| {
                let rr = r.lib.get(id)?;
                Some((
                    r.sound(id)?,
                    rr.kind().unwrap_or(Format::M4a).mime().to_string(),
                ))
            })
            .collect()
    };
    if files.is_empty() {
        say(win, Some(w("rec_cant_fetch")));
        return;
    }
    if let Err(e) = phone.share_paths(&files) {
        say(win, Some(e));
    }
}

/// Send to a device nearby: the recording as a copy (its zip), straight from this phone over the Wi-Fi.
fn share_nearby(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some((host, package)) = phone.nearby() else {
        say(win, Some(w("plenty_move_no_wifi")));
        return;
    };
    let mut bytes = std::io::Cursor::new(Vec::new());
    let n = recorder_logic::data::export(&st.r(), &mut bytes, Some(&[id.to_string()]), true)
        .unwrap_or(0);
    if n == 0 {
        say(win, Some(w("rec_cant_fetch")));
        return;
    }
    let name = st
        .r()
        .lib
        .get(id)
        .map(|r| r.name.clone())
        .unwrap_or_default();
    match plenty_backup::lan::send(&host, &package, &w("app_launcher_name"), bytes.into_inner()) {
        Ok((offer, sender)) => {
            if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                let buf =
                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
                win.set_qr(slint::Image::from_rgba8(buf));
            }
            win.set_qr_title(fill("rec_send_nearby_title", &[&name]).into());
            win.set_qr_label(w("rec_send_nearby").into());
            win.set_qr_hint(w("rec_nearby_hint").into());
            win.set_dialog(9);
            let w3 = win.as_weak();
            std::thread::spawn(move || {
                let sent = sender.join().unwrap_or(false);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        if win.get_dialog() == 9 {
                            win.set_dialog(0);
                        }
                        if sent {
                            win.set_message(w("plenty_move_nearby_done").into());
                        }
                    }
                });
            });
        }
        Err(_) => say(win, Some(w("plenty_move_no_wifi"))),
    }
}

fn open_share_sheet(
    win: &RecorderWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    people_only: bool,
) {
    let Some(r) = st.r().lib.get(id).cloned() else {
        return;
    };
    let me = phone
        .client()
        .and_then(|c| c.person_id())
        .unwrap_or_default();
    let people: Vec<(String, String)> = phone
        .client()
        .map(|c| c.people())
        .unwrap_or_default()
        .into_iter()
        .filter(|(p, _)| *p != me)
        .collect();
    let place = if r.local {
        Place::Device
    } else if r.share.starts_with("household") || r.share.starts_with("people") {
        Place::Family
    } else {
        Place::Account
    };
    let mut sheet = Sheet::new(
        Some(&r.share),
        place,
        &people,
        Ui::joined(phone),
        !people_only,
        true,
    );
    if people_only && place != Place::Family {
        sheet.set_place(Place::Family);
    }
    st.sharing = Some((sheet, id.to_string()));
    win.set_sh_title(
        w(if people_only {
            "rec_share_people"
        } else {
            "rec_where_kept"
        })
        .into(),
    );
    win.set_sh_rights(plenty_ui::words::word("plenty_share_rights_info").into());
    win.set_sh_off(plenty_ui::words::word("plenty_share_off").into());
    win.set_sh_view(plenty_ui::words::word("plenty_share_view").into());
    win.set_sh_edit(plenty_ui::words::word("plenty_share_edit").into());
    show_share(win, st);
    win.set_dialog(32);
}

fn show_share(win: &RecorderWindow, st: &Ui) {
    let Some((sheet, _)) = &st.sharing else {
        return;
    };
    let places: Vec<crate::SharePlace> = sheet
        .place_rows()
        .into_iter()
        .map(|p| crate::SharePlace {
            title: p.title.into(),
            info: p.info.into(),
            on: p.on,
            warn: p.warn,
        })
        .collect();
    win.set_sh_places(ModelRc::new(VecModel::from(places)));
    win.set_sh_note(sheet.family_note().unwrap_or_default().into());
    let people: Vec<crate::SharePerson> = sheet
        .people_rows()
        .into_iter()
        .map(|p| crate::SharePerson {
            name: p.name.into(),
            sub: p.sub.into(),
            right: p.right,
            allow_off: p.allow_off,
        })
        .collect();
    win.set_sh_people(ModelRc::new(VecModel::from(people)));
}

pub(crate) fn share_place(win: &RecorderWindow, st: &mut Ui, i: usize) {
    let Some((sheet, _)) = st.sharing.as_mut() else {
        return;
    };
    if let Some(p) = sheet.place_rows().get(i) {
        sheet.set_place(p.place);
    }
    show_share(win, st);
}

pub(crate) fn share_right(win: &RecorderWindow, st: &mut Ui, row: usize, right: i32) {
    if let Some((sheet, _)) = st.sharing.as_mut() {
        sheet.set_right(row, right);
    }
    show_share(win, st);
}

pub(crate) fn share_done(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((sheet, id)) = st.sharing.take() else {
        return;
    };
    let (share, place) = sheet.result();
    let share = if place == Place::Family {
        share
    } else {
        "private".to_string()
    };
    let _ = st
        .r()
        .share(&id, &share, place == Place::Device, phone.now());
    phone.run_job(crate::jobs::SYNC, true);
    crate::refresh(win, st, phone);
}

fn delete_ids(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, ids: Vec<String>) {
    if let Some(s) = sound(phone) {
        if ids.contains(&audio::play_view().id) {
            audio::stop_playing(&s);
        }
    }
    let files = st.r().files.clone();
    for id in &ids {
        audio::stop_transcribing(&files, id);
    }
    let r = st.r().delete(&ids, phone.now());
    match r {
        Ok((bin_ids, words)) if !bin_ids.is_empty() => {
            st.s.selected.clear();
            win.set_selecting(false);
            go_tab(win, st, phone, win.get_tab());
            say_undo(win, st, &words, bin_ids);
            phone.run_job(crate::jobs::SYNC, true);
            phone.widgets_changed();
        }
        Ok(_) => {}
        Err(e) => say(win, Some(e)),
    }
}

fn save_transcript_file(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, kind: &str) {
    let Some(r) = st.r().lib.get(&st.s.open).cloned() else {
        return;
    };
    let (text, ext) = match kind {
        "timed" => (transcript::timed_text(&r.transcript), "txt"),
        "srt" => (transcript::srt(&r.transcript), "srt"),
        "vtt" => (transcript::vtt(&r.transcript), "vtt"),
        _ => (transcript::text(&r.transcript), "txt"),
    };
    let name = format!("{}.{ext}", r.name.replace(['/', '\\', ':'], " "));
    let tmp = phone
        .cache()
        .unwrap_or_else(std::env::temp_dir)
        .join(format!("transcript.{ext}"));
    if std::fs::write(&tmp, text).is_ok() {
        let w3 = win.as_weak();
        phone.save_file(
            &name,
            "text/plain",
            tmp,
            Box::new(move |ok| {
                let _ = slint::invoke_from_event_loop(move || {
                    if let (Some(win), true) = (w3.upgrade(), ok) {
                        win.set_can_undo(false);
                        win.set_message(w("rec_saved").into());
                    }
                });
            }),
        );
    }
}

// ---------------------------------------------------------------- trim or cut

fn open_trim(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(r) = st.r().lib.get(&st.s.open).cloned() else {
        return;
    };
    let of = u64::try_from(r.seconds).unwrap_or(0) * 1000;
    st.s.of = of.max(1000);
    st.s.keep = true;
    st.s.from = 0;
    st.s.to = st.s.of;
    win.set_t_keep(true);
    win.set_t_name(format!("{} · {}", r.name, duration(r.seconds)).into());
    if let Some(s) = sound(phone) {
        let files = st.r().files.clone();
        let bars = audio::bars(&s, &files, &r.id, st.r().sound(&r.id)).unwrap_or_default();
        win.set_t_bars(floats(waveform::fit(&bars, 96)));
    }
    win.set_t_start(0.0);
    win.set_t_end(1.0);
    win.set_t_at(waveform::fraction(audio::play_view().at, st.s.of));
    show_trim(win, st);
    win.set_screen(13);
}

fn show_trim(win: &RecorderWindow, st: &Ui) {
    win.set_t_range(
        fill(
            "rec_trim_range",
            &[
                &clock(i64::try_from(st.s.from).unwrap_or(0), true),
                &clock(i64::try_from(st.s.to).unwrap_or(0), true),
            ],
        )
        .into(),
    );
    let cut = Cut {
        from: st.s.from as i64,
        to: st.s.to as i64,
        keep: st.s.keep,
        replace: false,
    };
    let left = waveform::clock(u64::try_from(cut.leaves(st.s.of as i64)).unwrap_or(0));
    win.set_t_result(
        fill(
            if st.s.keep {
                "rec_trim_result"
            } else {
                "rec_cut_result"
            },
            &[&left],
        )
        .into(),
    );
}

fn do_trim(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, replace: bool) {
    let Some(s) = sound(phone) else { return };
    let id = open_id(st);
    let Some(path) = st.r().sound(&id) else {
        return;
    };
    say(win, Some(w("rec_trim_working")));
    let cut = Cut {
        from: st.s.from as i64,
        to: st.s.to as i64,
        keep: st.s.keep,
        replace,
    };
    if cut.leaves(st.s.of as i64) < 1000 {
        say(win, Some(w("rec_trim_too_short")));
        return;
    }
    audio::stop_playing(&s);
    let rec = st.rec.clone();
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let result = audio::open_source(s.as_ref(), &path).and_then(|mut src| {
            let mut g = lock(&rec);
            trim(
                &mut g,
                &audio::LogicPhone(s.as_ref()),
                &id,
                src.as_mut(),
                cut,
            )
        });
        let _ = slint::invoke_from_event_loop(move || {
            let Some(win) = weak.upgrade() else { return };
            match result {
                Ok((new_id, words)) => {
                    win.set_message(words.into());
                    win.invoke_file_in(format!("trimmed:{new_id}").into());
                }
                Err(e) => win.set_message(e.into()),
            }
        });
    });
}

// ---------------------------------------------------------------- wiring

/// Back from Settings: to where Settings was opened from.
pub(crate) fn back_from_settings(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match st.s.back_to {
        11 if !audio::recording() => {
            show_new(win, st, phone);
            win.set_screen(11);
        }
        10 if !st.s.open.is_empty() => {
            show_recording(win, st, phone);
            win.set_screen(10);
        }
        _ => go_tab(win, st, phone, win.get_tab()),
    }
}

pub(crate) fn wire(win: &RecorderWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_tab_chosen, |i| {
        let mut s = st_mut!(st);
        go_tab(&win, &mut s, phone.as_ref(), i);
    });
    on!(win, st, phone, on_record_tapped, || {
        let mut s = st_mut!(st);
        record_tapped(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_record_held, || {
        let mut s = st_mut!(st);
        quick_record(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_tabs_back, || {
        let mut s = st_mut!(st);
        if !win.get_main_search().is_empty() {
            win.set_main_search(SharedString::new());
            show_main(&win, &mut s, phone.as_ref());
        } else {
            go_tab(&win, &mut s, phone.as_ref(), 0);
        }
    });
    on!(win, st, phone, on_main_searched, |_t| {
        let mut s = st_mut!(st);
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_sort_tapped, || {
        let mut s = st_mut!(st);
        let now = recorder::json::text_or(&s.r().settings, "sort", "newest");
        let items = recorder::settings::SORTS
            .iter()
            .map(|k| (w(&format!("rec_sort_{k}")), (*k).to_string()))
            .collect();
        menu_ticked(&win, &mut s, "sort", items, &now);
    });
    on!(win, st, phone, on_row_tapped, |i| {
        let mut s = st_mut!(st);
        let Some(id) = row_id(&s, i) else { return };
        if !s.s.selected.is_empty() {
            toggle_select(&win, &mut s, phone.as_ref(), &id);
            return;
        }
        let q = win.get_main_search().to_string();
        let find = s.r().lib.get(&id).and_then(|r| {
            let q = q.trim().to_lowercase();
            (!q.is_empty()
                && !r.name.to_lowercase().contains(&q)
                && !r.note.to_lowercase().contains(&q))
            .then_some(q)
        });
        open_recording(&win, &mut s, phone.as_ref(), &id, find);
    });
    on!(win, st, phone, on_row_held, |i| {
        let mut s = st_mut!(st);
        if let Some(id) = row_id(&s, i) {
            toggle_select(&win, &mut s, phone.as_ref(), &id);
        }
    });
    on!(win, st, phone, on_row_play, |i| {
        let mut s = st_mut!(st);
        if let Some(id) = row_id(&s, i) {
            play_from_list(&win, &mut s, phone.as_ref(), &id);
        }
    });
    on!(win, st, phone, on_row_name_it, |i| {
        let mut s = st_mut!(st);
        if let Some(id) = row_id(&s, i) {
            name_it(&win, &mut s, &id);
        }
    });
    on!(win, st, phone, on_select_close, || {
        let mut s = st_mut!(st);
        s.s.selected.clear();
        win.set_selecting(false);
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_select_star, || {
        let mut s = st_mut!(st);
        let ids = s.s.selected.clone();
        let all_on = ids
            .iter()
            .all(|id| s.r().lib.get(id).is_some_and(|r| r.starred));
        let _ = s.r().star(&ids, !all_on, phone.now());
        s.s.selected.clear();
        win.set_selecting(false);
        show_main(&win, &mut s, phone.as_ref());
        phone.run_job(crate::jobs::SYNC, true);
    });
    on!(win, st, phone, on_select_share, || {
        let mut s = st_mut!(st);
        let ids = s.s.selected.clone();
        if ids.len() == 1 {
            s.s.open = ids.first().cloned().unwrap_or_default();
            share_menu(&win, &mut s, phone.as_ref());
        } else {
            share_files(&win, &mut s, phone.as_ref(), &ids);
        }
    });
    on!(win, st, phone, on_select_delete, || {
        let mut s = st_mut!(st);
        let ids = s.s.selected.clone();
        delete_ids(&win, &mut s, phone.as_ref(), ids);
    });
    on!(win, st, phone, on_select_more, || {
        let mut s = st_mut!(st);
        let ids = s.s.selected.clone();
        let mut items = Vec::new();
        if ids.len() == 1 {
            let mine = ids
                .first()
                .and_then(|i| s.r().lib.get(i).map(|r| !r.theirs()))
                .unwrap_or(false);
            items.push((w("rec_selected_menu_details"), "details".to_string(), false));
            items.push((w("rec_rename"), "rename".into(), false));
            items.push((w("rec_description"), "describe".into(), false));
            if mine {
                items.push((w("rec_trim_cut"), "trim".into(), false));
                items.push((w("rec_where_kept"), "where".into(), false));
            }
        }
        items.push((w("rec_save_to_folder"), "folder".into(), false));
        menu(&win, &mut s, "selected", items);
    });
    on!(win, st, phone, on_undo, || {
        let mut s = st_mut!(st);
        if let Some(ids) = s.undo.take() {
            let _ = s.r().restore(&ids, phone.now());
            crate::refresh(&win, &mut s, phone.as_ref());
            phone.run_job(crate::jobs::SYNC, true);
            return;
        }
        if let Some(id) = s.s.unnamed.take() {
            name_it(&win, &mut s, &id);
        }
    });
    on!(win, st, phone, on_pl_back, || {
        if let Some(s) = phone.sound() {
            let v = audio::play_view();
            audio::seek(&s, waveform::moved(v.at, v.of, -1, waveform::SKIP_MS));
        }
    });
    on!(win, st, phone, on_pl_play, || {
        if let Some(s) = phone.sound() {
            audio::toggle(&s);
        }
        // shows it playing, which also starts the tick that moves the place (the card froze without this)
        if let Ok(s) = st.try_borrow() {
            show_player_card(&win, &s);
        }
    });
    on!(win, st, phone, on_pl_speed_tapped, || {
        let s = st_mut!(st);
        next_speed(&s, phone.as_ref());
        show_player_card(&win, &s);
    });
    on!(win, st, phone, on_pl_opened, || {
        let mut s = st_mut!(st);
        let id = audio::play_view().id;
        open_recording(&win, &mut s, phone.as_ref(), &id, None);
    });
    on!(win, st, phone, on_screen_back, || {
        let mut s = st_mut!(st);
        match win.get_screen() {
            12 => {
                say(&win, Some(w("rec_still_recording")));
                let back = s.s.back_to;
                if back == 10 && !s.s.open.is_empty() {
                    show_recording(&win, &mut s, phone.as_ref());
                    win.set_screen(10);
                } else {
                    go_tab(&win, &mut s, phone.as_ref(), win.get_tab());
                }
            }
            13 => {
                show_recording(&win, &mut s, phone.as_ref());
                win.set_screen(10);
            }
            _ => go_tab(&win, &mut s, phone.as_ref(), win.get_tab()),
        }
    });
    // a recording
    on!(win, st, phone, on_o_star, || {
        let mut s = st_mut!(st);
        let id = open_id(&s);
        let on = !s.r().lib.get(&id).is_some_and(|r| r.starred);
        let _ = s.r().star(&[id], on, phone.now());
        show_recording(&win, &mut s, phone.as_ref());
        phone.run_job(crate::jobs::SYNC, true);
    });
    on!(win, st, phone, on_o_share, || {
        let mut s = st_mut!(st);
        share_menu(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_o_more, || {
        let mut s = st_mut!(st);
        rec_menu(&win, &mut s);
    });
    on!(win, st, phone, on_o_seek, |f| {
        let mut s = st_mut!(st);
        let of = audio::play_view().of.max(
            u64::try_from(s.r().lib.get(&s.s.open).map(|r| r.seconds).unwrap_or(0)).unwrap_or(0)
                * 1000,
        );
        let ms = waveform::ms_at(f, of);
        if audio::play_view().id == s.s.open {
            if let Some(snd) = phone.sound() {
                audio::seek(&snd, ms);
            }
        } else {
            play_open(&mut s, phone.as_ref(), Some(ms));
        }
        show_player(&win, &s);
    });
    on!(win, st, phone, on_o_nudge, |by| {
        let s = st_mut!(st);
        if let Some(snd) = phone.sound() {
            let v = audio::play_view();
            audio::seek(
                &snd,
                waveform::moved(v.at, v.of, i64::from(by), waveform::NUDGE_MS),
            );
        }
        show_player(&win, &s);
    });
    on!(win, st, phone, on_o_back10, || {
        let s = st_mut!(st);
        if let Some(snd) = phone.sound() {
            let v = audio::play_view();
            audio::seek(&snd, waveform::moved(v.at, v.of, -1, waveform::SKIP_MS));
        }
        show_player(&win, &s);
    });
    on!(win, st, phone, on_o_forward10, || {
        let s = st_mut!(st);
        if let Some(snd) = phone.sound() {
            let v = audio::play_view();
            audio::seek(&snd, waveform::moved(v.at, v.of, 1, waveform::SKIP_MS));
        }
        show_player(&win, &s);
    });
    on!(win, st, phone, on_o_play, || {
        let mut s = st_mut!(st);
        if !play_open(&mut s, phone.as_ref(), None) {
            let id = open_id(&s);
            fetch_then(&win, &mut s, phone.as_ref(), &id, true);
        }
        show_player(&win, &s);
    });
    on!(win, st, phone, on_o_speed_tapped, || {
        let s = st_mut!(st);
        next_speed(&s, phone.as_ref());
        show_player(&win, &s);
    });
    on!(win, st, phone, on_o_skip_tapped, || {
        let s = st_mut!(st);
        let on = !win.get_o_skip();
        let _ = s.r().set("skip_silence", on.into());
        if let Some(snd) = phone.sound() {
            audio::skip(&snd, on);
        }
        show_player(&win, &s);
    });
    on!(win, st, phone, on_o_mark, || {
        let mut s = st_mut!(st);
        let id = open_id(&s);
        let at = audio::play_view().at;
        let _ = s.r().mark(&id, i64::try_from(at).unwrap_or(0), phone.now());
        say(&win, Some(fill("rec_marked_at", &[&waveform::clock(at)])));
        show_recording(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_o_description_tapped, || {
        let mut s = st_mut!(st);
        if !win.get_o_can_edit() {
            return;
        }
        let note = s
            .r()
            .lib
            .get(&s.s.open)
            .map(|r| r.note.clone())
            .unwrap_or_default();
        ask_text(
            &win,
            &mut s,
            "describe",
            &w("rec_description"),
            &w("rec_description"),
            &w("rec_note_hint"),
            &note,
            &w("rec_save"),
        );
    });
    on!(win, st, phone, on_o_find_changed, |t| {
        let mut s = st_mut!(st);
        find_changed(&mut s, &t);
        show_recording(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_o_find_step, |by| {
        let mut s = st_mut!(st);
        let n = s.s.hits.len();
        if n > 0 {
            s.s.hit = (s.s.hit + n + usize::from(by > 0) * 2 - 1) % n;
        }
        show_recording(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_o_line_time, |i| {
        let mut s = st_mut!(st);
        let start = s.r().lib.get(&s.s.open).and_then(|r| {
            r.transcript
                .get(usize::try_from(i).unwrap_or(usize::MAX))
                .map(|l| l.start)
        });
        if let Some(ms) = start {
            play_open(&mut s, phone.as_ref(), Some(u64::try_from(ms).unwrap_or(0)));
        }
    });
    on!(win, st, phone, on_o_line_tapped, |i| {
        let mut s = st_mut!(st);
        if !win.get_o_can_edit() {
            return;
        }
        let line = s.r().lib.get(&s.s.open).and_then(|r| {
            r.transcript
                .get(usize::try_from(i).unwrap_or(usize::MAX))
                .cloned()
        });
        if let Some(l) = line {
            s.s.line = usize::try_from(i).unwrap_or(0);
            win.set_le_title(fill("rec_line_title", &[&clock(l.start, false)]).into());
            win.set_le_text(l.text.into());
            win.set_dialog(40);
        }
    });
    on!(win, st, phone, on_le_save, |t| {
        let mut s = st_mut!(st);
        let (id, i) = (open_id(&s), s.s.line);
        let _ = s.r().fix_line(&id, i, &t, phone.now());
        show_recording(&win, &mut s, phone.as_ref());
        phone.run_job(crate::jobs::SYNC, true);
    });
    on!(win, st, phone, on_le_deleted, || {
        let mut s = st_mut!(st);
        let (id, i) = (open_id(&s), s.s.line);
        let _ = s.r().fix_line(&id, i, "", phone.now());
        show_recording(&win, &mut s, phone.as_ref());
        phone.run_job(crate::jobs::SYNC, true);
    });
    on!(win, st, phone, on_o_copy, || {
        let s = st_mut!(st);
        let text = s
            .r()
            .lib
            .get(&s.s.open)
            .map(|r| transcript::text(&r.transcript))
            .unwrap_or_default();
        phone.copy(&text);
        say(&win, Some(w("rec_copied")));
    });
    on!(win, st, phone, on_o_share_text, || {
        let s = st_mut!(st);
        let r = s.r().lib.get(&s.s.open).cloned();
        if let Some(r) = r {
            phone.share_text(&r.name, &transcript::text(&r.transcript));
        }
    });
    on!(win, st, phone, on_o_save_file, || {
        let mut s = st_mut!(st);
        let options = vec![
            ("txt".to_string(), w("rec_export_txt")),
            ("timed".into(), w("rec_export_timed")),
            ("srt".into(), w("rec_export_srt")),
            ("vtt".into(), w("rec_export_vtt")),
        ];
        choose(
            &win,
            &mut s,
            "transcript_file",
            &w("rec_save_file"),
            options,
            "txt",
        );
    });
    on!(win, st, phone, on_o_transcribe, || {
        let mut s = st_mut!(st);
        let id = open_id(&s);
        let files = s.r().files.clone();
        if audio::pending(&files, &id) > 0 {
            audio::stop_transcribing(&files, &id);
            show_recording(&win, &mut s, phone.as_ref());
            return;
        }
        if !phone.can_transcribe() {
            say(&win, Some(w("rec_transcription_old_phone")));
            return;
        }
        if !has_model(&s) {
            s.s.back_to = 10;
            open_settings_page(&win, &mut s, phone.as_ref(), crate::pages::TRANSCRIPTION);
            return;
        }
        let has = s.r().lib.get(&id).is_some_and(|r| !r.transcript.is_empty());
        if has {
            confirm(
                &win,
                &mut s,
                "transcribe_again",
                &w("rec_transcribe_again_title"),
                &w("rec_transcribe_again_body"),
                &w("rec_transcribe_again"),
                &w("cancel"),
                false,
            );
        } else {
            start_transcribing(&win, &mut s, phone.as_ref(), &id);
        }
    });
    on!(win, st, phone, on_o_tr_about_tapped, || {
        let mut s = st_mut!(st);
        confirm(
            &win,
            &mut s,
            "",
            &w("rec_transcript_about_title"),
            &w("rec_transcript_about"),
            &w("ok"),
            "",
            false,
        );
    });
    on!(win, st, phone, on_o_detail_tapped, |i| {
        let mut s = st_mut!(st);
        let kind =
            s.s.detail_kinds
                .get(usize::try_from(i).unwrap_or(usize::MAX))
                .copied()
                .unwrap_or("");
        let id = open_id(&s);
        match kind {
            "place" => {
                let place = s
                    .r()
                    .lib
                    .get(&id)
                    .map(|r| r.place.clone())
                    .unwrap_or_default();
                if !phone.open_map(&place) {
                    say(&win, Some(w("rec_no_map_app")));
                }
            }
            "markers" => {
                let marks = s
                    .r()
                    .lib
                    .get(&id)
                    .map(|r| r.markers.clone())
                    .unwrap_or_default();
                let mut items: Vec<(String, String, bool)> = marks
                    .iter()
                    .map(|m| {
                        (
                            fill("rec_marker_at", &[&clock(*m, false)]),
                            format!("m:{m}"),
                            false,
                        )
                    })
                    .collect();
                if win.get_o_can_edit() {
                    items.push((w("rec_markers_remove"), "off".into(), true));
                }
                menu(&win, &mut s, "markers", items);
            }
            "fetch" => fetch_then(&win, &mut s, phone.as_ref(), &id, true),
            _ => {}
        }
    });
    // new recording
    on!(win, st, phone, on_n_row_tapped, |i| {
        let mut s = st_mut!(st);
        let Some(spec) = s.s.spec else { return };
        let label = win.get_n_rows();
        use slint::Model;
        let Some(row) = label.row_data(usize::try_from(i).unwrap_or(usize::MAX)) else {
            return;
        };
        let l = row.label.to_string();
        let settings = s.r().settings.clone();
        let opts = |v: Vec<(plenty_ui::settings::Value, String)>| -> Vec<(String, String)> {
            v.into_iter()
                .map(|(k, n)| {
                    let k = match k {
                        plenty_ui::settings::Value::Int(n) => n.to_string(),
                        plenty_ui::settings::Value::Text(t) => t,
                        plenty_ui::settings::Value::Bool(b) => b.to_string(),
                    };
                    (k, n)
                })
                .collect()
        };
        if l == w("rec_format") {
            choose(
                &win,
                &mut s,
                "n_format",
                &l,
                opts(crate::pages::format_options()),
                spec.format.id(),
            );
        } else if l == w("rec_quality") {
            choose(
                &win,
                &mut s,
                "n_quality",
                &l,
                opts(crate::pages::quality_options(&settings)),
                spec.quality.id(),
            );
        } else if l == w("rec_rate") {
            choose(
                &win,
                &mut s,
                "n_rate",
                &l,
                opts(crate::pages::rate_options()),
                &spec.rate.to_string(),
            );
        } else if l == w("rec_channels") {
            choose(
                &win,
                &mut s,
                "n_channels",
                &l,
                opts(crate::pages::channel_options()),
                &spec.channels.to_string(),
            );
        } else if l == w("rec_microphone") {
            let m = crate::mics(phone.as_ref());
            let now = recorder::json::text_or(&settings, "mic", recorder::settings::MIC_AUTO);
            choose(
                &win,
                &mut s,
                "n_mic",
                &l,
                opts(crate::pages::mic_options(&m)),
                &now,
            );
        }
    });
    on!(win, st, phone, on_n_tr_toggled, |on| {
        let mut s = st_mut!(st);
        s.s.tr = on;
        show_new(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_n_tr_setup, || {
        let mut s = st_mut!(st);
        s.s.back_to = 11;
        open_settings_page(&win, &mut s, phone.as_ref(), crate::pages::TRANSCRIPTION);
    });
    on!(win, st, phone, on_n_defaults_tapped, || {
        let mut s = st_mut!(st);
        s.s.back_to = 11;
        open_settings_page(&win, &mut s, phone.as_ref(), crate::pages::RECORDING);
    });
    on!(win, st, phone, on_n_start, || {
        let mut s = st_mut!(st);
        let name = win.get_n_name().to_string();
        s.s.back_to = 0;
        if s.s.tr && (!has_model(&s) || !phone.can_transcribe()) {
            s.s.tr = false;
        }
        begin(&win, &mut s, phone.as_ref(), name);
    });
    // recording
    on!(win, st, phone, on_l_name_edited, |t| {
        audio::set_name(&t);
    });
    on!(win, st, phone, on_l_mark_tapped, || {
        let mut s = st_mut!(st);
        if let Some(ms) = audio::mark() {
            say(
                &win,
                Some(fill(
                    "rec_marked_at",
                    &[&waveform::clock(u64::try_from(ms).unwrap_or(0))],
                )),
            );
        }
        show_live(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_l_tr_tapped, || {
        let mut s = st_mut!(st);
        if let Some(snd) = phone.sound() {
            let on = !audio::live().transcribing;
            audio::set_transcribing(snd.as_ref(), &s.rec, on);
        }
        show_live(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_l_pause_tapped, || {
        let mut s = st_mut!(st);
        if let Some(snd) = phone.sound() {
            if audio::live().paused.is_some() {
                audio::resume(snd.as_ref(), &s.rec);
            } else {
                audio::pause(snd.as_ref(), &s.rec, Paused::ByYou);
            }
        }
        show_live(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_l_save_tapped, || {
        let mut s = st_mut!(st);
        audio::set_name(&win.get_l_name());
        saved(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_l_discard_tapped, || {
        let mut s = st_mut!(st);
        confirm(
            &win,
            &mut s,
            "discard",
            &w("rec_discard_title"),
            &w("rec_discard_sure"),
            &w("rec_discard"),
            &w("rec_keep_recording"),
            true,
        );
    });
    // trim
    on!(win, st, phone, on_t_kind, |keep| {
        let mut s = st_mut!(st);
        s.s.keep = keep;
        win.set_t_keep(keep);
        show_trim(&win, &s);
    });
    on!(win, st, phone, on_t_moved, || {
        let mut s = st_mut!(st);
        s.s.from = waveform::ms_at(win.get_t_start(), s.s.of);
        s.s.to = waveform::ms_at(win.get_t_end(), s.s.of);
        show_trim(&win, &s);
    });
    on!(win, st, phone, on_t_start_tapped, || {
        let mut s = st_mut!(st);
        let at = audio::play_view().at.min(s.s.to);
        s.s.from = at;
        win.set_t_start(waveform::fraction(at, s.s.of));
        show_trim(&win, &s);
    });
    on!(win, st, phone, on_t_end_tapped, || {
        let mut s = st_mut!(st);
        let at = audio::play_view().at.max(s.s.from);
        s.s.to = at;
        win.set_t_end(waveform::fraction(at, s.s.of));
        show_trim(&win, &s);
    });
    on!(win, st, phone, on_t_play_tapped, || {
        let mut s = st_mut!(st);
        let from = s.s.from;
        play_open(&mut s, phone.as_ref(), Some(from));
    });
    on!(win, st, phone, on_t_seek, |f| {
        let s = st_mut!(st);
        if let Some(snd) = phone.sound() {
            audio::seek(&snd, waveform::ms_at(f, s.s.of));
        }
    });
    on!(win, st, phone, on_t_save, || {
        let mut s = st_mut!(st);
        let options = vec![
            (
                "copy".to_string(),
                format!("{}: {}", w("rec_trim_as_copy"), w("rec_trim_as_copy_info")),
            ),
            (
                "replace".into(),
                format!("{}: {}", w("rec_trim_replace"), w("rec_trim_replace_info")),
            ),
        ];
        choose(
            &win,
            &mut s,
            "trim_how",
            &w("rec_trim_save"),
            options,
            "copy",
        );
    });
}

fn next_speed(st: &Ui, phone: &dyn AppPhone) {
    let now = audio::play_view();
    let cur = if now.speed > 0.0 {
        now.speed
    } else {
        recorder::settings::speed(&st.r().settings)
    };
    let next = recorder::settings::next_speed(cur);
    let _ = st.r().set("speed", Json::from(f64::from(next)));
    if let Some(s) = phone.sound() {
        audio::speed(&s, next);
    }
}

fn name_it(win: &RecorderWindow, st: &mut Ui, id: &str) {
    let r = st.r().lib.get(id).cloned();
    let Some(r) = r else { return };
    st.s.open = id.to_string();
    let now = if r.needs_name() {
        String::new()
    } else {
        r.name.clone()
    };
    ask_text(
        win,
        st,
        "rename",
        &w("rec_rename"),
        &w("rec_name"),
        &r.name,
        &now,
        &w("rec_save"),
    );
}

fn start_transcribing(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(s) = sound(phone) else { return };
    audio::transcribe_later(s, st.rec.clone(), id.to_string());
    say(win, Some(w("rec_transcribing_reading")));
    show_recording(win, st, phone);
}

/// A menu item picked.
pub(crate) fn menu_picked(
    win: &RecorderWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) {
    match (what, v) {
        ("sort", k) => {
            let _ = st.r().set("sort", Json::from(k));
            show_main(win, st, phone);
        }
        ("selected", "details") => {
            let id = st.s.selected.first().cloned().unwrap_or_default();
            st.s.selected.clear();
            win.set_selecting(false);
            open_recording(win, st, phone, &id, None);
        }
        ("selected", "folder") => {
            let ids = st.s.selected.clone();
            st.s.selected.clear();
            win.set_selecting(false);
            save_to_folder(win, st, phone, Some(ids));
        }
        ("selected", other) => {
            st.s.open = st.s.selected.first().cloned().unwrap_or_default();
            st.s.selected.clear();
            win.set_selecting(false);
            show_main(win, st, phone);
            menu_picked(win, st, phone, "rec", other);
        }
        ("rec", "rename") => {
            let id = open_id(st);
            name_it(win, st, &id);
        }
        ("rec", "describe") => {
            let note = st
                .r()
                .lib
                .get(&st.s.open)
                .map(|r| r.note.clone())
                .unwrap_or_default();
            ask_text(
                win,
                st,
                "describe",
                &w("rec_description"),
                &w("rec_description"),
                &w("rec_note_hint"),
                &note,
                &w("rec_save"),
            );
        }
        ("rec", "trim") => open_trim(win, st, phone),
        ("rec", "where") => {
            let id = open_id(st);
            open_share_sheet(win, st, phone, &id, false);
        }
        ("rec", "delete") => {
            let id = open_id(st);
            delete_ids(win, st, phone, vec![id]);
        }
        ("share", "share_app") => {
            let id = open_id(st);
            share_files(win, st, phone, &[id]);
        }
        ("share", "share_nearby") => {
            let id = open_id(st);
            share_nearby(win, st, phone, &id);
        }
        ("share", "share_people") => {
            let id = open_id(st);
            open_share_sheet(win, st, phone, &id, true);
        }
        ("model", v) => model_menu(win, st, phone, v),
        ("markers", "off") => {
            let id = open_id(st);
            let _ = st.r().markers_off(&id, phone.now());
            show_recording(win, st, phone);
        }
        ("markers", m) => {
            if let Some(ms) = m.strip_prefix("m:").and_then(|x| x.parse::<u64>().ok()) {
                play_open(st, phone, Some(ms));
            }
        }
        _ => {}
    }
}

/// A choice made.
pub(crate) fn chose(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, v: &str) {
    let Some(mut spec) = st.s.spec else {
        match what {
            "transcript_file" => save_transcript_file(win, st, phone, v),
            "trim_how" => do_trim(win, st, phone, v == "replace"),
            "widget" if !phone.add_widget(v) => say(win, Some(w("rec_widget_by_hand"))),
            _ => {}
        }
        return;
    };
    match what {
        "n_format" => spec.format = Format::of(v),
        "n_quality" => spec.quality = Quality::of(v),
        "n_rate" => spec.rate = v.parse().unwrap_or(spec.rate),
        "n_channels" => spec.channels = v.parse().unwrap_or(spec.channels),
        "n_mic" => {
            let mut s2 = st.r().settings.clone();
            s2.insert("mic".into(), Json::from(v));
            if let Some(snd) = sound(phone) {
                let (sp, mic) = audio::spec_for(snd.as_ref(), &s2);
                spec = Spec {
                    format: spec.format,
                    quality: spec.quality,
                    ..sp
                };
                st.s.mic = mic;
            }
        }
        "transcript_file" => {
            save_transcript_file(win, st, phone, v);
            return;
        }
        "trim_how" => {
            do_trim(win, st, phone, v == "replace");
            return;
        }
        "widget" => {
            if !phone.add_widget(v) {
                say(win, Some(w("rec_widget_by_hand")));
            }
            return;
        }
        _ => return,
    }
    if spec.format == Format::ThreeGp {
        spec.rate = 16_000;
        spec.channels = 1;
    }
    st.s.spec = Some(spec.effective(48_000, 2));
    show_new(win, st, phone);
}

/// A confirm answered yes.
pub(crate) fn confirmed(
    win: &RecorderWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
) -> bool {
    match what {
        "discard" => {
            if let Some(s) = sound(phone) {
                audio::discard(s.as_ref());
            }
            phone.keep_screen_on(false);
            go_tab(win, st, phone, win.get_tab());
            true
        }
        "ask_transcribe" => {
            let _ = st.r().set("transcription", true.into());
            st.s.back_to = win.get_screen();
            open_settings_page(win, st, phone, crate::pages::TRANSCRIPTION);
            true
        }
        "transcribe_again" => {
            let id = open_id(st);
            let _ = st.r().clear_transcript(&id, phone.now());
            start_transcribing(win, st, phone, &id);
            true
        }
        "model_download" => {
            download_model(win, st, phone);
            true
        }
        "model_stop" => {
            st.download_stop
                .store(true, std::sync::atomic::Ordering::SeqCst);
            true
        }
        "model_delete" => {
            let id = std::mem::take(&mut st.s.waiting).unwrap_or_default();
            let (files, store) = {
                let r = st.r();
                (r.files.clone(), r.store_dir.clone())
            };
            recorder_logic::models::delete(&files, &store, id.trim_start_matches("model:"));
            show_settings(win, st, phone);
            true
        }
        _ => false,
    }
}

/// A confirm answered no.
pub(crate) fn confirm_cancelled(
    _win: &RecorderWindow,
    _st: &mut Ui,
    _phone: &dyn AppPhone,
    what: &str,
) -> bool {
    what == "ask_transcribe" || what == "discard"
}

/// Words given: true keeps the dialog open.
pub(crate) fn text_done(
    win: &RecorderWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) -> bool {
    let id = open_id(st);
    match what {
        "rename" => {
            if text.trim().is_empty() {
                return true;
            }
            let _ = st.r().rename(&id, text, phone.now());
        }
        "describe" => {
            let _ = st.r().describe(&id, text, phone.now());
        }
        _ => return false,
    }
    phone.run_job(crate::jobs::SYNC, true);
    win.set_dialog(0);
    crate::refresh(win, st, phone);
    false
}

/// Tick boxes given (Choose what to export).
pub(crate) fn ticks_done(
    win: &RecorderWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    ticks: &[bool],
) {
    if what != "export" {
        return;
    }
    if ticks.first().copied().unwrap_or(false) {
        export_all(win, st, phone);
    } else if ticks.get(1).copied().unwrap_or(false) {
        let text = recorder_logic::data::settings_file(&st.r());
        let tmp = phone
            .cache()
            .unwrap_or_else(std::env::temp_dir)
            .join("plenty-voice-recorder-settings.json");
        if std::fs::write(&tmp, text).is_ok() {
            phone.save_file(
                "plenty-voice-recorder-settings.json",
                "application/json",
                tmp,
                Box::new(|_| {}),
            );
        }
    }
}

fn export_all(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    export_or_ask(win, st, phone, false);
}

/// Export everything, saved (or shared): with Lock exports and backups on (the privacy round), a password first.
fn export_or_ask(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, share: bool) {
    if plenty_shell::privacy_round::lock_exports() {
        st.pass_for = if share { "lock:share" } else { "lock:save" }.into();
        crate::ask_password(
            win,
            &w("plenty_protect_title"),
            &w("plenty_protect_body"),
            &w("ok"),
        );
        return;
    }
    export_out(win, st, phone, share, None);
}

/// The app's zip made, locked in the age format when a password is given, then saved where the person picks (or
/// shared).
pub(crate) fn export_out(
    win: &RecorderWindow,
    st: &Ui,
    phone: &dyn AppPhone,
    share: bool,
    password: Option<&str>,
) {
    let mut name = recorder_logic::data::export_name(phone.now(), &tz());
    let tmp = phone.cache().unwrap_or_else(std::env::temp_dir).join(&name);
    let made = std::fs::File::create(&tmp)
        .map_err(|_| w("plenty_move_failed"))
        .and_then(|f| recorder_logic::data::export(&st.r(), f, None, false));
    let made = match (made, password) {
        (Ok(_), Some(p)) => {
            let locked = plenty_shell::privacy_round::lock_file(&tmp, p);
            if locked.is_ok() {
                name = plenty_privacy::lock::locked_name(&name);
            }
            locked
        }
        (Ok(_), None) => Ok(tmp),
        (Err(e), _) => Err(e),
    };
    let mime = if password.is_some() {
        "application/octet-stream"
    } else {
        "application/zip"
    };
    match made {
        Ok(path) if share => {
            if let Err(e) = phone.share_paths(&[(path, mime.into())]) {
                say(win, Some(e));
            }
        }
        Ok(path) => {
            let w3 = win.as_weak();
            phone.save_file(
                &name,
                mime,
                path,
                Box::new(move |ok| {
                    let _ = slint::invoke_from_event_loop(move || {
                        if let (Some(win), true) = (w3.upgrade(), ok) {
                            win.set_can_undo(false);
                            win.set_message(w("plenty_settings_saved").into());
                        }
                    });
                }),
            );
        }
        Err(e) => say(win, Some(e)),
    }
}

/// Folder adapters for Your data.
struct OutFolder(Box<dyn plenty_sync::phone::folder::Folder>);

impl recorder_logic::data::FolderOut for OutFolder {
    fn create(
        &self,
        dir: &str,
        name: &str,
        _mime: &str,
    ) -> std::io::Result<Box<dyn std::io::Write>> {
        self.0.write(Some(dir), name)
    }
}

struct InFolder(Box<dyn plenty_sync::phone::folder::Folder>);

impl recorder_logic::data::FolderIn for InFolder {
    fn list(&self) -> Vec<(String, u64, i64)> {
        self.0
            .list(None)
            .map(|l| l.into_iter().map(|f| (f.name, f.len, f.modified)).collect())
            .unwrap_or_default()
    }
    fn open(&self, name: &str) -> std::io::Result<Box<dyn std::io::Read>> {
        self.0.read(None, name)
    }
}

fn save_to_folder(
    win: &RecorderWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    ids: Option<Vec<String>>,
) {
    let rec = st.rec.clone();
    let weak = win.as_weak();
    let tag = match &ids {
        Some(list) => format!("folder_save:{}", list.join(",")),
        None => "folder_save:".to_string(),
    };
    say(win, Some(w("rec_folder_saving")));
    let _ = rec;
    phone.pick_folder(Box::new(move |tree| {
        let Some(tree) = tree else { return };
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                win.invoke_file_in(format!("{tag}|{tree}").into());
            }
        });
    }));
}

/// A file, folder or code handed back from a picker.
pub(crate) fn file_in(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str) {
    if let Some(id) = tag.strip_prefix("trimmed:") {
        if let Some(s) = sound(phone) {
            let files = st.r().files.clone();
            audio::forget_bars(&files, id);
            let _ = s;
        }
        phone.run_job(crate::jobs::SYNC, true);
        open_recording(win, st, phone, id, None);
        return;
    }
    if let Some(code) = tag.strip_prefix("move:").filter(|c| !c.is_empty()) {
        let Some(offer) = plenty_backup::lan::Offer::parse(code) else {
            say(win, Some(w("plenty_connect_bad_link")));
            return;
        };
        let dest = phone
            .cache()
            .unwrap_or_else(std::env::temp_dir)
            .join("transfer.zip");
        let weak = win.as_weak();
        std::thread::spawn(move || {
            let ok = std::fs::File::create(&dest)
                .ok()
                .is_some_and(|mut f| plenty_backup::lan::receive(&offer, &mut f).is_ok());
            let _ = slint::invoke_from_event_loop(move || {
                if let (Some(win), true) = (weak.upgrade(), ok) {
                    win.invoke_file_in(format!("import:{}", dest.to_string_lossy()).into());
                }
            });
        });
        return;
    }
    if let Some(rest) = tag.strip_prefix("folder_save:") {
        let (ids, tree) = rest.split_once('|').unwrap_or((rest, ""));
        let ids: Option<Vec<String>> =
            (!ids.is_empty()).then(|| ids.split(',').map(str::to_string).collect());
        let Some(folder) = phone.folder(tree) else {
            say(win, Some(w("rec_folder_cant")));
            return;
        };
        let r = recorder_logic::data::save_to_folder(
            &st.r(),
            &OutFolder(folder),
            ids.as_deref(),
            0,
            phone.now(),
            &tz(),
        );
        say(win, Some(r.unwrap_or_else(|e| e)));
        return;
    }
    if let Some(tree) = tag.strip_prefix("folder_add:") {
        let Some(folder) = phone.folder(tree) else {
            say(win, Some(w("rec_folder_cant")));
            return;
        };
        let Some(s) = sound(phone) else { return };
        let r = {
            let mut g = st.r();
            recorder_logic::data::add_from_folder(
                &mut g,
                &audio::LogicPhone(s.as_ref()),
                &InFolder(folder),
                &|p| audio::seconds_of(s.as_ref(), p),
            )
        };
        say(win, Some(r.unwrap_or_else(|e| e)));
        phone.run_job(crate::jobs::SYNC, true);
        return;
    }
    if let Some(rest) = tag.strip_prefix("model:") {
        let (path, name) = rest.split_once('|').unwrap_or((rest, ""));
        let r = {
            let g = st.r();
            std::fs::File::open(path)
                .map_err(|_| w("rec_model_cant_read"))
                .and_then(|mut f| {
                    recorder_logic::models::import(
                        &g.files,
                        &g.store_dir,
                        &mut f,
                        name,
                        phone.now(),
                    )
                })
        };
        let _ = std::fs::remove_file(path);
        match r {
            Ok(id) => {
                let _ = st.r().set("model", Json::from(id));
                say(win, Some(w("rec_model_imported")));
                audio::wake_worker();
            }
            Err(e) => say(win, Some(e)),
        }
        show_settings(win, st, phone);
        return;
    }
    let (first, path) = match tag.strip_prefix("first:") {
        Some(p) => (true, p),
        None => (false, tag.strip_prefix("import:").unwrap_or("")),
    };
    if path.is_empty() {
        return;
    }
    let Some(s) = sound(phone) else { return };
    let r = std::fs::File::open(path)
        .map_err(|_| w("rec_not_backup"))
        .and_then(|f| {
            let mut g = st.r();
            recorder_logic::data::import(&mut g, &audio::LogicPhone(s.as_ref()), f, &|p| {
                audio::seconds_of(s.as_ref(), p)
            })
        });
    let _ = std::fs::remove_file(path);
    if first && r.is_ok() {
        let mut u = st.ui();
        u.welcomed = true;
        u.save();
    }
    if first {
        go_tab(win, st, phone, 0);
    }
    say(win, Some(r.unwrap_or_else(|e| e)));
    phone.run_job(crate::jobs::SYNC, true);
}

/// Voice Recorder's own Settings rows.
pub(crate) fn settings_action(
    win: &RecorderWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
) -> bool {
    if id.starts_with("model:") {
        let state = crate::model_state(st, phone);
        let Some(model) = crate::pages::model_of_row(id, &state) else {
            return true;
        };
        let here = state.installed.iter().any(|m| m.id == model);
        if here {
            st.s.waiting = Some(model.clone());
            let bytes = {
                let r = st.r();
                std::fs::metadata(
                    recorder_logic::models::dir(&r.files).join(format!("{model}.bin")),
                )
                .map(|m| m.len())
                .unwrap_or(0)
            };
            let items = vec![
                (w("rec_model_use"), format!("use:{model}"), false),
                (
                    format!(
                        "{} ({})",
                        w("rec_model_delete"),
                        fill(
                            "rec_model_delete_info",
                            &[&recorder_logic::models::megabytes(bytes)]
                        )
                    ),
                    format!("del:{model}"),
                    true,
                ),
            ];
            menu(win, st, "model", items);
            return true;
        }
        if lock(&st.downloading).is_some() {
            let busy =
                lock(&st.downloading).as_ref().map(|(i, _)| i.clone()) == Some(model.clone());
            if busy {
                confirm(
                    win,
                    st,
                    "model_stop",
                    &w("rec_model_stop"),
                    &w("rec_model_stop_q"),
                    &w("rec_model_stop"),
                    &w("cancel"),
                    true,
                );
            } else {
                say(win, Some(w("rec_model_busy")));
            }
            return true;
        }
        if let Some(k) = recorder::models::known(&model) {
            st.s.waiting = Some(model.clone());
            confirm(
                win,
                st,
                "model_download",
                &fill("rec_model_download_title", &[k.name]),
                &fill(
                    "rec_model_download_body",
                    &[&recorder_logic::models::megabytes(k.bytes)],
                ),
                &w("rec_model_download"),
                &w("cancel"),
                false,
            );
        }
        return true;
    }
    match id {
        "model_import" => {
            let weak = win.as_weak();
            phone.pick_file(
                "*/*",
                Box::new(move |got| {
                    let Some((path, name)) = got else { return };
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(win) = weak.upgrade() {
                            win.invoke_file_in(
                                format!("model:{}|{name}", path.to_string_lossy()).into(),
                            );
                        }
                    });
                }),
            );
            say(win, Some(w("rec_model_importing")));
        }
        "model_futo" => phone.open_link(recorder::models::FUTO_PAGE),
        "rec_add_widget" => {
            let options = vec![
                ("quick".to_string(), w("rec_widget_quick")),
                ("record".into(), w("rec_widget_record")),
                ("recent".into(), w("rec_widget_recent")),
            ];
            choose(win, st, "widget", &w("rec_widget_add"), options, "quick");
        }
        "rec_pin_quick" => {
            if !phone.pin_quick() {
                say(win, Some(w("rec_shortcut_home_unsupported")));
            }
        }
        "rec_tile_how" => confirm(
            win,
            st,
            "",
            &w("rec_shortcut_quick_tile"),
            &w("rec_shortcut_tile_how"),
            &w("ok"),
            "",
            false,
        ),
        "rec_import_file" => {
            let weak = win.as_weak();
            phone.pick_file(
                "application/zip",
                Box::new(move |got| {
                    let Some((path, _)) = got else { return };
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(win) = weak.upgrade() {
                            win.invoke_file_in(format!("import:{}", path.to_string_lossy()).into());
                        }
                    });
                }),
            );
        }
        "rec_export_all" | "move_save" => export_all(win, st, phone),
        "move_share" => export_or_ask(win, st, phone, true),
        "move_nearby" => {
            let Some((host, package)) = phone.nearby() else {
                say(win, Some(w("plenty_move_no_wifi")));
                return true;
            };
            if recorder_logic::data::recordings_bytes(&st.r()) > 1_000_000_000 {
                say(win, Some(w("plenty_move_failed")));
                return true;
            }
            let mut bytes = std::io::Cursor::new(Vec::new());
            if recorder_logic::data::export(&st.r(), &mut bytes, None, false).is_err() {
                say(win, Some(w("plenty_move_failed")));
                return true;
            }
            match plenty_backup::lan::send(
                &host,
                &package,
                &w("app_launcher_name"),
                bytes.into_inner(),
            ) {
                Ok((offer, sender)) => {
                    if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                            &px, wd, ht,
                        );
                        win.set_qr(slint::Image::from_rgba8(buf));
                    }
                    win.set_qr_title(w("plenty_move_nearby").into());
                    win.set_qr_label(w("plenty_move_nearby_qr").into());
                    win.set_qr_hint(
                        fill("plenty_move_nearby_hint", &[&w("app_launcher_name")]).into(),
                    );
                    win.set_dialog(9);
                    let w3 = win.as_weak();
                    std::thread::spawn(move || {
                        let sent = sender.join().unwrap_or(false);
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(win) = w3.upgrade() {
                                if win.get_dialog() == 9 {
                                    win.set_dialog(0);
                                }
                                if sent {
                                    win.set_message(w("plenty_move_nearby_done").into());
                                }
                            }
                        });
                    });
                }
                Err(_) => say(win, Some(w("plenty_move_no_wifi"))),
            }
        }
        "move_scan" => {
            let w3 = win.as_weak();
            crate::with_camera(
                phone,
                Box::new(move |phone: &dyn AppPhone| {
                    phone.scan_code(
                        &w("plenty_scan_receive_prompt"),
                        Box::new(move |code| {
                            let Some(code) = code else { return };
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(win) = w3.upgrade() {
                                    win.invoke_file_in(format!("move:{code}").into());
                                }
                            });
                        }),
                    );
                }),
            );
        }
        "choose_export" => {
            let line = recorder_logic::data::recordings_line(&st.r());
            let ticks = vec![
                (format!("{} ({line})", w("rec_recordings")), true, true),
                (
                    plenty_ui::words::word("plenty_settings").to_string(),
                    true,
                    true,
                ),
            ];
            ask_ticks(
                win,
                st,
                "export",
                plenty_ui::words::word("plenty_data_choose_export"),
                "",
                ticks,
                &w("rec_save"),
            );
        }
        "choose_import" | "move_from_file" => {
            let weak = win.as_weak();
            phone.pick_file(
                "*/*",
                Box::new(move |got| {
                    let Some((path, _)) = got else { return };
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(win) = weak.upgrade() {
                            win.invoke_file_in(format!("import:{}", path.to_string_lossy()).into());
                        }
                    });
                }),
            );
        }
        "rec_folder_save" => save_to_folder(win, st, phone, None),
        "rec_folder_add" => {
            let weak = win.as_weak();
            phone.pick_folder(Box::new(move |tree| {
                let Some(tree) = tree else { return };
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.invoke_file_in(format!("folder_add:{tree}").into());
                    }
                });
            }));
            say(win, Some(w("rec_folder_adding")));
        }
        "whats_stored" => {
            let body = {
                let r = st.r();
                let all = r.lib.all();
                let transcribed = all.iter().filter(|x| !x.transcript.is_empty()).count();
                let models = recorder_logic::models::installed(&r.files, &r.store_dir).len();
                fill(
                    "rec_whats_stored",
                    &[
                        &all.len().to_string(),
                        &transcribed.to_string(),
                        &r.bin.entries.len().to_string(),
                        &models.to_string(),
                    ],
                )
            };
            confirm(
                win,
                st,
                "",
                &w("plenty_whats_stored"),
                &body,
                &w("ok"),
                "",
                false,
            );
        }
        "rec_space_row" => {}
        _ => return false,
    }
    true
}

/// The model menu and download confirm (from `crate::confirmed` and menus).
pub(crate) fn model_menu(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, v: &str) {
    if let Some(id) = v.strip_prefix("use:") {
        let _ = st.r().set("model", Json::from(id));
        audio::wake_worker();
        show_settings(win, st, phone);
    } else if let Some(id) = v.strip_prefix("del:") {
        st.s.waiting = Some(id.to_string());
        confirm(
            win,
            st,
            "model_delete",
            &w("rec_model_delete"),
            &fill("rec_model_delete_info", &[""]),
            &w("rec_model_delete"),
            &w("cancel"),
            true,
        );
    }
}

/// Downloads a model away from the screen, its progress on the Transcription page.
pub(crate) fn download_model(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(id) = st.s.waiting.take() else {
        return;
    };
    let files = st.r().files.clone();
    let downloading = st.downloading.clone();
    let stop = st.download_stop.clone();
    stop.store(false, std::sync::atomic::Ordering::SeqCst);
    *lock(&downloading) = Some((
        id.clone(),
        recorder_logic::models::partial(&files, &id) * 100
            / recorder::models::known(&id)
                .map(|k| k.bytes)
                .unwrap_or(1)
                .max(1),
    ));
    let free = sound(phone).map(|s| s.free()).unwrap_or(u64::MAX);
    let weak = win.as_weak();
    let rec = st.rec.clone();
    std::thread::spawn(move || {
        let http = plenty_sync::http::UreqHttp::new();
        let mut last = 0u64;
        let d2 = downloading.clone();
        let r = recorder_logic::models::download(&http, &files, &id, free, &stop, &mut |n, of| {
            let pct = n * 100 / of.max(1);
            if pct != last {
                last = pct;
                *lock(&d2) = Some((id.clone(), pct));
                crate::kept::refresh_ui();
            }
        });
        *lock(&downloading) = None;
        if r.is_ok() {
            let mut g = lock(&rec);
            if recorder::json::text(&g.settings, "model").is_empty() {
                let _ = g.set("model", Json::from(id.clone()));
            }
            audio::wake_worker();
        }
        let name = recorder::models::known(&id).map(|k| k.name).unwrap_or("");
        let words = match r {
            Ok(()) => fill("rec_model_ready", &[name]),
            Err(e) => e,
        };
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                win.set_can_undo(false);
                win.set_message(words.into());
                win.invoke_tick();
            }
        });
    });
    show_settings(win, st, phone);
}
