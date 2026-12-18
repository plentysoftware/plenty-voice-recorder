//! Plenty Voice Recorder in Rust (design handover 1.2.0): the screens wired to Voice Recorder's logic
//! (`recorder-logic`), the engine (`recorder`) and Plenty Core's pieces (`plenty-ui`, `plenty-shell`, `plenty-sync`,
//! `plenty-audio`, `plenty-transcribe`). What's kept is shared with the shell's hooks (`kept`); the phone is reached
//! only through [`AppPhone`] and the sound halves through [`audio::Sound`].
//!
//! - this file: the phone, Settings, the dialogs, Plenty Connect, App lock and the start;
//! - [`screens`]: Recordings and Starred, selecting, the player card, New recording, Recording, a recording, Trim;
//! - [`audio`]: the recording, the player, transcription's worker and the waveforms, away from the screen;
//! - [`pages`]: Voice Recorder's own Settings pages.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use plenty_ui::region::Region;
use plenty_ui::settings::{ids, Page, Row, SyncNow, Value};
use plenty_ui::shared::{Ctx, Nav, Tapped};
use recorder_logic::state::Rec;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

// Slint's generated code isn't held to the app's lints
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
    // Join Plenty Connect's one flow (Plenty Core 0.33.0): join_open, join_back, join_close
    plenty_ui::join_glue!(RecorderWindow);
}
pub use ui::*;

plenty_ui::slint_glue!(RecorderWindow, app_icon);
plenty_ui::colour_glue!(RecorderWindow, 6);
plenty_ui::lock_glue!(RecorderWindow);

#[cfg(target_os = "android")]
mod android;
pub mod audio;
pub mod kept;
mod othersync;
pub mod pages;
mod screens;

use kept::{lock, UiState};

/// The app colour (handover §3).
pub const BAR: u32 = 0x8C1D2C;
/// The accent.
pub const ACCENT: u32 = 0xFF5A4E;
/// The app's name in backups and the Keystore key.
pub const APP: &str = "recorder";

/// The background jobs.
pub mod jobs {
    /// Plenty Connect, then other devices, then a backup when one is due.
    pub const SYNC: &str = "rec_sync";
    /// Other devices and the folder.
    pub const OTHER: &str = "rec_other";
    /// A backup.
    pub const BACKUP: &str = "rec_backup";
    /// Drawing the widgets.
    pub const WIDGETS: &str = "rec_widgets";
}

/// Voice Recorder's own icons: none beyond Plenty Core's.
fn app_icon(_name: &str) -> Option<&'static [u8]> {
    None
}

/// The app's own icon, for the Settings main page's header card.
const APP_ICON: &[u8] = include_bytes!("../../../docs/icon.svg");

/// A word: Voice Recorder's own, or Plenty Core's shared one.
pub fn w(key: &str) -> String {
    if recorder::words::has(key) {
        recorder::words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}

/// A word with its blanks filled.
pub fn fill(key: &str, args: &[&str]) -> String {
    if recorder::words::has(key) {
        recorder::words::fill(key, args)
    } else {
        plenty_ui::words::fill(key, args)
    }
}

/// A word with a count ("3 recordings").
pub fn count(key: &str, n: i64) -> String {
    recorder::words::count(key, n)
}

/// A file picked: its address, name and size.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Picked {
    /// The phone's address for it.
    pub address: String,
    /// Its name.
    pub name: String,
}

/// A picked address or scanned code, or None.
pub type GotText = Box<dyn FnOnce(Option<String>) + Send>;

/// A file picked: where it was copied (the cache) and its name, or None.
pub type GotFile = Box<dyn FnOnce(Option<(PathBuf, String)>) + Send>;

/// What the screens need from the phone (the shell on Android).
pub trait AppPhone {
    /// Now, ms.
    fn now(&self) -> i64 {
        now_ms()
    }
    /// The phone's time zone.
    fn zone(&self) -> String {
        "UTC".into()
    }
    /// The phone's country.
    fn country(&self) -> String {
        "AU".into()
    }
    /// The phone's 24-hour clock.
    fn phone_24(&self) -> Option<bool> {
        None
    }
    /// A line in the log (no personal details).
    fn log(&self, _line: &str) {}
    /// The sound halves (None on a computer).
    fn sound(&self) -> Option<Arc<dyn audio::Sound>> {
        None
    }
    /// Runs a background job now.
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a background job later.
    fn run_later(&self, _job: &str, _secs: i64) {}
    /// Runs a background job every so often (0: never).
    fn every(&self, _job: &str, _minutes: i64) {}
    /// The widgets drawn again.
    fn widgets_changed(&self) {}
    /// Opens a link.
    fn open_link(&self, _url: &str) {}
    /// Join Plenty Connect's phone side (Plenty Core 0.33.0's `ShellJoin`): `join` is the app's own join, given a
    /// link and whether to join straight away; `syncs` what the app syncs, for "Use Plenty Connect?". None off a
    /// phone.
    fn join_host(
        &self,
        _app: &str,
        _syncs: Vec<String>,
        _join: Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>>,
    ) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        None
    }
    /// Send feedback's details: the app's version, Android's and the phone's model, as the form shows them.
    fn feedback_details(&self) -> String {
        String::new()
    }
    /// Is this app genuine? (Some(true): signed with the Plenty app key alone; None when the phone didn't say.)
    fn genuine(&self) -> Option<bool> {
        None
    }
    /// One of Android's own settings pages.
    fn open_system(&self, _page: &str) {}
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Starts noticing screenshot tries.
    fn watch_screenshots(&self) {}
    /// A screenshot was tried since last asked.
    fn screenshot_tried(&self) -> bool {
        false
    }
    /// The phone can say when a screenshot is tried.
    fn can_notice_screenshots(&self) -> bool {
        false
    }
    /// The first day of the week from the phone's calendar.
    fn first_day(&self, _country: Option<&str>) -> Option<i32> {
        None
    }
    /// Android's version.
    fn android(&self) -> String {
        String::new()
    }
    /// Copies text.
    fn copy(&self, _text: &str) {}
    /// Android's share sheet with words.
    fn share_text(&self, _title: &str, _words: &str) {}
    /// Android's share sheet with files on this phone: (path, type) each.
    fn share_paths(&self, _files: &[(PathBuf, String)]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Saves a file where the person picks, copied from `from`; `then` hears whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _from: PathBuf,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// Picks a file of this type: where it is (copied into the cache), and its name.
    fn pick_file(&self, _mime: &str, then: GotFile) {
        then(None);
    }
    /// Picks a folder (kept across restarts): its address.
    fn pick_folder(&self, then: GotText) {
        then(None);
    }
    /// A picked folder, to read and write.
    fn folder(&self, _tree: &str) -> Option<Box<dyn plenty_sync::phone::folder::Folder>> {
        None
    }
    /// Scans a QR code with the camera.
    fn scan_code(&self, _prompt: &str, then: GotText) {
        then(None);
    }
    /// Android's fingerprint prompt for App lock: 1 recognised, 0 cancelled, -1 none set up.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        then(-1);
    }
    /// Asks for a permission (`notifications`, `camera`, `microphone`, `location`).
    fn ask(&self, _permission: &str) {}
    /// Whether a permission is allowed.
    fn allowed(&self, _permission: &str) -> bool {
        false
    }
    /// One rough location fix ("lat,lon"), or None.
    fn location(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Asks the home screen to place a widget (`quick`, `record`, `recent`); false when it can't.
    fn add_widget(&self, _kind: &str) -> bool {
        false
    }
    /// Asks the home screen to pin Quick record; false when it can't.
    fn pin_quick(&self) -> bool {
        false
    }
    /// Android handed the open app a new intent since this was last asked: where it asks to open.
    fn new_opening(&self) -> Option<Option<String>> {
        None
    }
    /// The backup password is set.
    fn has_backup_password(&self) -> bool {
        false
    }
    /// Sets (or with None clears) the backup password.
    fn set_backup_password(&self, _password: Option<&str>) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// The backup password.
    fn backup_password(&self) -> Option<String> {
        None
    }
    /// This phone's Wi-Fi address and the app's package, for sending over the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    /// This phone's name.
    fn device_name(&self) -> String {
        "Phone".into()
    }
    /// Plenty Connect's client (None on a computer).
    fn client(&self) -> Option<Arc<plenty_sync::Client>> {
        None
    }
    /// A join link from another joined Plenty app here.
    fn code_from(&self, _package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        Err(w("plenty_connect_bad_link"))
    }
    /// Other ways to sync's place.
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        None
    }
    /// One sync with your other devices and the folder, away from the screen.
    fn other_sync(
        &self,
        _listen_ms: i64,
        _manual: bool,
        then: Box<dyn FnOnce(plenty_sync::phone::runner::Ran) + Send>,
    ) {
        then(plenty_sync::phone::runner::Ran::default());
    }
    /// Pairs with another device.
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, plenty_sync::phone::runner::PairProblem>) + Send>,
    ) {
        then(Err(plenty_sync::phone::runner::PairProblem::NoWifi));
    }
    /// Pairings in the sister apps here that this one hasn't got.
    fn pair_offers(
        &self,
        _mine: Vec<String>,
        then: Box<dyn FnOnce(Vec<plenty_sync::family::PairOffer>) + Send>,
    ) {
        then(Vec::new());
    }
    /// The other Plenty apps here that use the pairing `id`.
    fn pair_used_by(&self, _id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        then(Vec::new());
    }
    /// Unpairs `id` in every Plenty app here.
    fn unpair_everywhere(&self, _id: String) {}
    /// Stops syncing through the folder.
    fn stop_folder(&self) {}
    /// Another app's name, from its package.
    fn app_label(&self, _package: &str) -> Option<String> {
        None
    }
    /// Keeps the screen on (the recording screen) or lets it go.
    fn keep_screen_on(&self, _on: bool) {}
    /// Opens a maps app at "lat,lon"; false when there's none.
    fn open_map(&self, _place: &str) -> bool {
        false
    }
    /// The cache folder.
    fn cache(&self) -> Option<PathBuf> {
        Some(std::env::temp_dir())
    }
    /// The phone's processor can run transcription (ARMv8.2's dot product on arm64).
    fn can_transcribe(&self) -> bool {
        true
    }
    /// Writes a backup (the zip at `from`) into a picked folder, locked with the backup password as it goes: the
    /// newest `keep` stay.
    fn backup_into(
        &self,
        _tree: &str,
        _from: &std::path::Path,
        _local: &str,
        _keep: usize,
    ) -> Result<(), String> {
        Err(w("plenty_backups_nowhere"))
    }
}

/// Shows a QR code to scan (pairing), with Done to close it.
fn show_code(win: &RecorderWindow, title: &str, link: &str, hint: &str) {
    win.set_so_title(title.into());
    let qr = plenty_ui::qr::rgba(link, 6);
    win.set_so_has_code(qr.is_some());
    if let Some((wd, ht, px)) = qr {
        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
        win.set_so_code(slint::Image::from_rgba8(buf));
    }
    win.set_so_code_label(w("plenty_sync_pair_title").into());
    win.set_so_line(hint.into());
    win.set_so_another(w("plenty_done").into());
    win.set_so_done(w("cancel").into());
    win.set_dialog(13);
}

/// What's on screen besides what's kept.
pub(crate) struct Ui {
    pub(crate) rec: Arc<Mutex<Rec>>,
    pub(crate) us: Arc<Mutex<UiState>>,
    pub(crate) nav: Nav,
    pub(crate) s: screens::State,
    /// Recordings moved to the bin, for Undo (their bin ids).
    pub(crate) undo: Option<Vec<String>>,
    pub(crate) undo_words: String,
    pub(crate) choosing: Option<(String, Vec<String>)>,
    pub(crate) confirming: Option<String>,
    pub(crate) text_for: String,
    pub(crate) ticks_for: String,
    pub(crate) menu_for: String,
    pub(crate) menu_values: Vec<String>,
    pub(crate) country: String,
    pub(crate) ss_back: i32,
    pub(crate) join_link: Option<plenty_sync::link::JoinLink>,
    pub(crate) pass_for: String,
    pub(crate) sync_now: SyncNow,
    pub(crate) welcome: Option<(String, plenty_sync::family::Status)>,
    pub(crate) first_day: std::cell::Cell<Option<i32>>,
    pub(crate) sharing: Option<(plenty_ui::share::Sheet, String)>,
    pub(crate) downloading: Arc<Mutex<Option<(String, u64)>>>,
    pub(crate) download_stop: Arc<std::sync::atomic::AtomicBool>,
    /// Is this app genuine? (the app's signature against the Plenty app key), asked once at start.
    pub(crate) genuine: Option<bool>,
}

impl Ui {
    pub(crate) fn r(&self) -> std::sync::MutexGuard<'_, Rec> {
        lock(&self.rec)
    }

    pub(crate) fn ui(&self) -> std::sync::MutexGuard<'_, UiState> {
        lock(&self.us)
    }

    /// The privacy round's pieces Voice Recorder turns on (Plenty Core 0.33.0's `privacy_round`): offline mode, a
    /// proxy or Tor for the speech models, What this app sent, Share privately and plain file names (it shares
    /// recordings and transcripts), Lock exports, and Is this app genuine? in About.
    fn privacy(&self) -> plenty_ui::privacy::Privacy {
        let now = now_ms();
        let offset = zone()
            .to_offset(jiff::Timestamp::from_millisecond(now).unwrap_or_default())
            .seconds();
        plenty_shell::privacy_round::privacy(pieces(), self.genuine, now, i64::from(offset) * 1000)
    }

    pub(crate) fn region(&self, phone: &dyn AppPhone) -> Region {
        let r = Region::new(
            self.ui().shared.region.clone(),
            &self.country,
            None,
            phone.phone_24(),
        );
        let day = if r.follows_phone() {
            phone.first_day(None)
        } else {
            phone.first_day(Some(r.country()))
        };
        let r = r.with_phone_first_day(day);
        self.first_day.set(Some(r.defaults().first_day));
        r
    }

    pub(crate) fn week_start(&self, phone: &dyn AppPhone) -> jiff::civil::Weekday {
        use jiff::civil::Weekday::*;
        match self.region(phone).first_day() {
            1 => Sunday,
            2 => Monday,
            3 => Tuesday,
            4 => Wednesday,
            5 => Thursday,
            6 => Friday,
            _ => Saturday,
        }
    }

    pub(crate) fn joined(phone: &dyn AppPhone) -> bool {
        phone.client().is_some_and(|c| c.is_joined())
    }

    fn ctx(&self) -> Ctx {
        let u = self.ui();
        let space: Vec<(String, String)> = recorder_logic::data::space(&self.r())
            .into_iter()
            .map(|(k, b)| {
                (
                    w(k),
                    if b == 0 {
                        w("rec_space_nothing")
                    } else {
                        recorder_logic::data::size_words(b)
                    },
                )
            })
            .collect();
        Ctx {
            app: pages::app(),
            bar: BAR,
            accent: ACCENT,
            phone_country: self.country.clone(),
            today: today(),
            licence: "GPL-3.0-only".into(),
            credits: pages::credits(),
            internet: true,
            your_data: pages::your_data(&space),
            lock: (u.lock.on, u.lock.after_ms),
            online: pages::online(),
            phone_first_day: self.first_day.get(),
            privacy: self.privacy(),
        }
    }
}

/// The privacy round's pieces Voice Recorder shows (Settings › Privacy and security, and what `privacy_round` acts on).
pub(crate) fn pieces() -> plenty_ui::privacy::Pieces {
    plenty_ui::privacy::Pieces {
        lock_exports: true,
        ..plenty_shell::privacy_round::online_pieces(true)
    }
}

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

static ZONE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

fn today() -> (i32, u32, u32) {
    let d = jiff::Timestamp::from_millisecond(now_ms())
        .map(|t| t.to_zoned(zone()).date())
        .unwrap_or_default();
    (i32::from(d.year()), d.month() as u32, d.day() as u32)
}

pub(crate) fn zone() -> jiff::tz::TimeZone {
    ZONE.get()
        .and_then(|z| jiff::tz::TimeZone::get(z).ok())
        .unwrap_or(jiff::tz::TimeZone::UTC)
}

fn local_stamp() -> String {
    let d = jiff::Timestamp::from_millisecond(now_ms())
        .map(|t| t.to_zoned(zone()).datetime())
        .unwrap_or_default();
    format!(
        "{:04}-{:02}-{:02}-{:02}{:02}",
        d.year(),
        d.month(),
        d.day(),
        d.hour(),
        d.minute()
    )
}

pub(crate) fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        v.into_iter().map(SharedString::from).collect::<Vec<_>>(),
    ))
}

pub(crate) fn floats(v: Vec<f32>) -> ModelRc<f32> {
    ModelRc::new(VecModel::from(v))
}

/// A message at the foot (no Undo).
pub(crate) fn say(win: &RecorderWindow, text: Option<String>) {
    if let Some(t) = text.filter(|t| !t.is_empty()) {
        win.set_can_undo(false);
        win.set_message(t.into());
    }
}

/// "Moved to the bin" with Undo; the first time, the bin explains itself first.
pub(crate) fn say_undo(win: &RecorderWindow, st: &mut Ui, text: &str, bin_ids: Vec<String>) {
    st.undo = Some(bin_ids);
    let told = st.ui().told_bin;
    if !told {
        {
            let mut u = st.ui();
            u.told_bin = true;
            u.save();
        }
        st.undo_words = text.to_string();
        let bw = plenty_ui::bin::words();
        confirm(
            win,
            st,
            "bin_told",
            &bw.title,
            &bw.explain,
            &w("plenty_got_it"),
            "",
            false,
        );
        return;
    }
    win.set_message_action(w("rec_undo").into());
    win.set_can_undo(true);
    win.set_message(text.into());
}

/// Opens a menu of (words, value, red) for `what`.
pub(crate) fn menu(
    win: &RecorderWindow,
    st: &mut Ui,
    what: &str,
    items: Vec<(String, String, bool)>,
) {
    let m: Vec<MenuItem> = items
        .iter()
        .map(|(t, _, danger)| MenuItem {
            title: t.clone().into(),
            line: SharedString::new(),
            ticked: false,
            danger: *danger,
        })
        .collect();
    st.menu_for = what.into();
    st.menu_values = items.into_iter().map(|(_, v, _)| v).collect();
    win.set_menu_items(ModelRc::new(VecModel::from(m)));
    win.set_menu_at_action(false);
    win.set_menu(1);
}

/// A menu with one item ticked (Sort).
pub(crate) fn menu_ticked(
    win: &RecorderWindow,
    st: &mut Ui,
    what: &str,
    items: Vec<(String, String)>,
    ticked: &str,
) {
    let m: Vec<MenuItem> = items
        .iter()
        .map(|(t, v)| MenuItem {
            title: t.clone().into(),
            line: SharedString::new(),
            ticked: v == ticked,
            danger: false,
        })
        .collect();
    st.menu_for = what.into();
    st.menu_values = items.into_iter().map(|(_, v)| v).collect();
    win.set_menu_items(ModelRc::new(VecModel::from(m)));
    win.set_menu_at_action(false);
    win.set_menu(1);
}

/// A choice dialog of (value, words) for `what`, with `now` chosen.
pub(crate) fn choose(
    win: &RecorderWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    options: Vec<(String, String)>,
    now: &str,
) {
    win.set_choice_title(title.into());
    win.set_choice_index(options.iter().position(|(v, _)| v == now).unwrap_or(0) as i32);
    win.set_choice_options(strings(options.iter().map(|(_, n)| n.clone()).collect()));
    st.choosing = Some((what.into(), options.into_iter().map(|(v, _)| v).collect()));
    win.set_dialog(1);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn confirm(
    win: &RecorderWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    button: &str,
    cancel: &str,
    danger: bool,
) {
    st.confirming = Some(what.into());
    win.set_confirm_title(title.into());
    win.set_confirm_body(body.into());
    win.set_confirm_button(button.into());
    win.set_confirm_cancel(cancel.into());
    win.set_confirm_other(SharedString::new());
    win.set_confirm_danger(danger);
    win.set_dialog(5);
}

/// A line of words asked for in a Plenty dialog.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ask_text(
    win: &RecorderWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    label: &str,
    hint: &str,
    now: &str,
    main: &str,
) {
    st.text_for = what.into();
    win.set_text_title(title.into());
    win.set_text_body(SharedString::new());
    win.set_text_label(label.into());
    win.set_text_hint(hint.into());
    win.set_text_text(now.into());
    win.set_text_two(false);
    win.set_text_problem(SharedString::new());
    win.set_text_main(main.into());
    win.set_text_cancel(w("cancel").into());
    win.set_text_decimal(false);
    win.set_dialog(22);
}

/// Tick boxes in a Plenty dialog: (words, on, can change).
#[allow(clippy::too_many_arguments)]
pub(crate) fn ask_ticks(
    win: &RecorderWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    ticks: Vec<(String, bool, bool)>,
    main: &str,
) {
    st.ticks_for = what.into();
    win.set_tk_title(title.into());
    win.set_tk_body(body.into());
    win.set_tk_main(main.into());
    win.set_tk_other(SharedString::new());
    let rows: Vec<RTick> = ticks
        .into_iter()
        .map(|(l, on, enabled)| RTick {
            label: l.into(),
            on,
            enabled,
        })
        .collect();
    win.set_tk_ticks(ModelRc::new(VecModel::from(rows)));
    win.set_dialog(30);
}

pub(crate) fn ticks_now(win: &RecorderWindow) -> Vec<bool> {
    use slint::Model;
    win.get_tk_ticks().iter().map(|t| t.on).collect()
}

// ---------------------------------------------------------------- Settings

fn allowed(phone: &dyn AppPhone) -> pages::Allowed {
    pages::Allowed {
        notifications: phone.allowed("notifications"),
        microphone: phone.allowed("microphone"),
        camera: phone.allowed("camera"),
        location: phone.allowed("location"),
    }
}

pub(crate) fn mics(phone: &dyn AppPhone) -> pages::Mics {
    match phone.sound() {
        Some(s) => {
            let (noise, agc) = s.effects();
            pages::Mics {
                kinds: s.mics().into_iter().map(|(k, _, _, _)| k).collect(),
                noise,
                agc,
            }
        }
        None => pages::Mics::default(),
    }
}

pub(crate) fn model_state(st: &Ui, phone: &dyn AppPhone) -> pages::ModelState {
    let r = st.r();
    let installed = recorder_logic::models::installed(&r.files, &r.store_dir);
    let picked = recorder::json::text(&r.settings, "model");
    let current = recorder::models::current(&installed, &picked).map(|m| m.id.clone());
    pages::ModelState {
        installed,
        current,
        downloading: lock(&st.downloading).clone(),
        old_phone: !phone.can_transcribe(),
    }
}

/// The pages Voice Recorder fills, or None for Plenty Core to build.
fn own_page(st: &Ui, phone: &dyn AppPhone, id: &str) -> Option<Page> {
    let client = phone.client();
    let joined = client.as_ref().is_some_and(|c| c.is_joined());
    {
        let settings = st.r().settings.clone();
        if let Some(p) = pages::page(
            &settings,
            id,
            allowed(phone),
            &mics(phone),
            &model_state(st, phone),
        ) {
            return Some(p);
        }
    }
    if let Some(p) = othersync::page(st, phone, id) {
        return Some(p);
    }
    let u = st.ui();
    match id {
        // Privacy and security is Plenty Core's own (with the privacy round's rows, from Ctx)
        ids::BACKUPS => {
            let o = &u.own;
            let keep = plenty_backup::schedule::default_keep(
                plenty_backup::schedule::Every::from_name(&o.backup_every),
                o.backup_keep,
            );
            let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
                folder: o.backup_folder.as_deref().map(othersync::folder_name),
                every: o.backup_every.clone(),
                password: phone.has_backup_password(),
                joined,
                to_connect: o.backup_to_connect,
                last: o.backup_last,
                now: phone.now(),
                problem: o.backup_problem.clone(),
                keep,
            });
            p.sections.push(plenty_ui::settings::make::section(
                None,
                vec![plenty_ui::settings::make::note(&w(
                    "plenty_core_backups_connect_info",
                ))],
            ));
            Some(p)
        }
        ids::CONNECT => {
            let c = client.as_ref();
            let welcome = if joined {
                None
            } else {
                st.welcome.as_ref().map(|(_, s)| {
                    (
                        s.person.clone().unwrap_or_default(),
                        s.house.clone().unwrap_or_default(),
                    )
                })
            };
            Some(plenty_ui::settings::connect(
                &plenty_ui::settings::Connect {
                    description: None,
                    note: None,
                    joined,
                    needs_rejoin: c.is_some_and(|c| c.needs_rejoin()),
                    server: c.and_then(|c| c.server_name()),
                    person: c.and_then(|c| c.person_name()),
                    device: c.and_then(|c| c.device_name()),
                    home: c.and_then(|c| c.home()),
                    away: c.and_then(|c| c.away()),
                    encrypted: match c {
                        Some(c) if c.needs_rejoin() => plenty_ui::settings::Encrypted::Rejoin,
                        Some(c) if c.is_key_checked() => plenty_ui::settings::Encrypted::Yes,
                        Some(c) if c.is_encrypted() => plenty_ui::settings::Encrypted::Unchecked,
                        _ => plenty_ui::settings::Encrypted::No,
                    },
                    last_sync: u.own.last_sync,
                    now: phone.now(),
                    last_problem: u.own.last_problem.clone(),
                    sync_now: st.sync_now.clone(),
                    waiting_for: None,
                    every: u.own.sync_minutes,
                    kinds: pages::kinds(u.own.send_recordings, u.own.send_settings),
                    stays_here: Vec::new(),
                    welcome_back: welcome,
                },
            ))
        }
        _ => None,
    }
}

pub(crate) fn show_settings(win: &RecorderWindow, st: &Ui, phone: &dyn AppPhone) {
    let _ = st.region(phone);
    let cx = st.ctx();
    let (page, ic) = {
        let s = st.ui().shared.clone();
        let own = |id: &str| own_page(st, phone, id);
        (
            st.nav.page(&s, &cx, &own),
            st.nav.header_icon(&s, &cx, &own),
        )
    };
    win.set_settings_title(page.title.clone().into());
    win.set_settings_header(
        if st.nav.query.trim().is_empty() {
            if st.nav.stack.is_empty() {
                w("rec_section_label")
            } else {
                page.title.clone()
            }
        } else {
            String::new()
        }
        .into(),
    );
    win.set_settings_line(page.description.clone().into());
    let (img, has, is_app) = settings_header_icon(&ic, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&page));
}

fn show_bin(win: &RecorderWindow, st: &Ui, phone: &dyn AppPhone) {
    let now = phone.now();
    let r = st.region(phone);
    let offset = zone()
        .to_offset(jiff::Timestamp::from_millisecond(now).unwrap_or(jiff::Timestamp::UNIX_EPOCH))
        .seconds()
        / 60;
    let items: Vec<BinItem> = st
        .r()
        .bin
        .entries
        .iter()
        .map(|b| BinItem {
            title: b.title.clone().into(),
            line: format!(
                "{} · {}",
                b.detail,
                plenty_ui::bin::line(
                    b.at,
                    now,
                    i64::from(offset),
                    &r.date_format(),
                    r.use_24_hour()
                )
            )
            .into(),
        })
        .collect();
    win.set_bin_items(ModelRc::new(VecModel::from(items)));
    let bw = plenty_ui::bin::words();
    win.set_bin_title(bw.title.into());
    win.set_bin_explain(bw.explain.into());
    win.set_bin_nothing(bw.nothing.into());
    win.set_bin_empty_label(bw.empty.into());
    win.set_bin_restore(bw.restore.into());
    win.set_bin_use(st.ui().shared.use_bin);
    win.set_bin_use_label(bw.use_label.into());
    win.set_bin_use_info(bw.use_info.into());
    win.set_bin_export_label(bw.export.into());
}

pub(crate) fn apply_look(win: &RecorderWindow, st: &Ui) {
    let u = st.ui();
    let c = &u.shared.choices;
    apply_theme(win, c, true, BAR, ACCENT);
    win.set_long_messages(c.long_messages);
    win.set_tab_labels(c.tab_labels == 0);
}

/// A Settings value: What this app sends, Plenty Connect's or Backups' choices, Voice Recorder's own, or a shared one.
fn set_value(
    win: &RecorderWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    key: &str,
    v: &Value,
    row: Option<&Row>,
) {
    if let Some(kind) = row.and_then(Row::sends_kind) {
        let mut u = st.ui();
        let on = matches!(v, Value::Bool(true));
        if kind == "settings" {
            u.own.send_settings = on;
        } else {
            u.own.send_recordings = on;
        }
        u.save();
        phone.run_job(jobs::SYNC, true);
        return;
    }
    {
        let mut u = st.ui();
        let mut done = true;
        match (key, v) {
            ("sync_minutes", Value::Int(m)) => {
                u.own.sync_minutes = *m;
                phone.every(jobs::SYNC, *m);
            }
            ("every", Value::Text(e)) => {
                u.own.backup_every = e.clone();
                phone.every(jobs::BACKUP, if e == "OFF" { 0 } else { 360 });
            }
            ("keep", Value::Int(n)) => u.own.backup_keep = usize::try_from(*n).ok(),
            ("to_connect", Value::Bool(on)) => u.own.backup_to_connect = *on,
            ("unlock_timeout_duration_ms", Value::Int(ms)) => u.lock.after_ms = (*ms).max(0),
            _ => done = false,
        }
        if done {
            u.save();
            return;
        }
    }
    if key == "plenty_backup_password" {
        if matches!(v, Value::Bool(true)) {
            st.pass_for = "backup_password".into();
            ask_password(
                win,
                &w("plenty_backup_password"),
                &w("plenty_backup_password_info"),
                &w("ok"),
            );
        } else {
            let _ = phone.set_backup_password(None);
        }
        return;
    }
    if pages::own_key(key) {
        // location: asked for as it's switched on; refused, it stays off
        if key == "location" && matches!(v, Value::Bool(true)) && !phone.allowed("location") {
            phone.ask("location");
            screens::after_permission("location");
        }
        if key == "transcription" && matches!(v, Value::Bool(true)) {
            let _ = st.r().set("asked_transcription", true.into());
        }
        let _ = st.r().set(key, pages::json_of(v));
        phone.run_job(jobs::SYNC, true);
        return;
    }
    let changed = {
        let mut u = st.ui();
        let c = u.shared.set(key, v);
        if c && key == "plenty_secure_screen" {
            u.shared.screenshots_asked = true;
        }
        if c {
            u.save();
        }
        c
    };
    if changed {
        if key == "plenty_offline" || key == "plenty_proxy" {
            let problem = plenty_shell::privacy_round::apply(&st.ui().shared);
            if problem.is_some() {
                say(win, problem);
            }
        }
        if key == "plenty_share_privately"
            || key == "plenty_plain_names"
            || key == "plenty_lock_exports"
        {
            let _ = plenty_shell::privacy_round::apply(&st.ui().shared);
        }
        if key == "plenty_secure_screen" {
            phone.secure_screen(st.ui().shared.hide_screens);
        }
        if key == "plenty_widget_style" || key == "plenty_bar_color" || key == "plenty_accent_color"
        {
            phone.widgets_changed();
        }
        apply_look(win, st);
    }
}

pub(crate) fn ask_password(win: &RecorderWindow, title: &str, body: &str, main: &str) {
    win.set_pw_title(title.into());
    win.set_pw_body(body.into());
    win.set_pw_label(w("plenty_protect_password").into());
    win.set_pw_problem(SharedString::new());
    win.set_pw_main(main.into());
    win.set_pw_cancel(w("cancel").into());
    win.set_pw_text(SharedString::new());
    win.set_dialog(14);
}

/// What the app does as it's left (false) and comes back (true).
type Life = RefCell<Option<Box<dyn Fn(bool)>>>;

/// Back up now (and the scheduled one): the app's zip into the folder, locked with the backup password as it goes.
pub fn back_up(
    phone: &dyn AppPhone,
    rec: &Arc<Mutex<Rec>>,
    us: &Arc<Mutex<UiState>>,
) -> Result<(), String> {
    let (folder, keep) = {
        let u = lock(us);
        let keep = plenty_backup::schedule::default_keep(
            plenty_backup::schedule::Every::from_name(&u.own.backup_every),
            u.own.backup_keep,
        );
        (u.own.backup_folder.clone(), keep)
    };
    let Some(tree) = folder else {
        return Err(w("plenty_backups_nowhere"));
    };
    let tmp = phone
        .cache()
        .unwrap_or_else(std::env::temp_dir)
        .join("rec-backup.zip");
    let made = recorder_logic::data::backup_to(&lock(rec), &tmp);
    let result = made.and_then(|_| phone.backup_into(&tree, &tmp, &local_stamp(), keep));
    let _ = std::fs::remove_file(&tmp);
    let mut u = lock(us);
    match &result {
        Ok(()) => {
            u.own.backup_last = phone.now();
            u.own.backup_problem = None;
        }
        Err(e) => u.own.backup_problem = Some(e.clone()),
    }
    u.save();
    result
}

/// Whether a scheduled backup is due.
pub fn backup_due(us: &Arc<Mutex<UiState>>, now: i64) -> bool {
    let u = lock(us);
    u.own.backup_folder.is_some()
        && plenty_backup::schedule::due(
            plenty_backup::schedule::Every::from_name(&u.own.backup_every),
            u.own.backup_last,
            now,
        )
}

// ---------------------------------------------------------------- Plenty Connect

fn show_join(
    win: &RecorderWindow,
    link: &plenty_sync::link::JoinLink,
    person: Option<&str>,
    state: &plenty_ui::join::State,
) {
    let v = plenty_ui::join::view(
        link.home.as_deref(),
        link.away.as_deref(),
        link.fingerprint.is_some(),
        person,
        state,
    );
    win.set_j_bar(w("plenty_connect").into());
    win.set_j_title(v.title.into());
    win.set_j_house(v.house.into());
    win.set_j_text(v.text.into());
    win.set_j_home_label(v.home.0.into());
    win.set_j_home(v.home.1.into());
    win.set_j_away_label(v.away.0.into());
    win.set_j_away(v.away.1.into());
    win.set_j_checked(v.checked_line.into());
    win.set_j_hint(v.name_hint.into());
    win.set_j_note(v.name_note.into());
    win.set_j_locked(v.locked_name.is_some());
    if let Some(n) = v.locked_name {
        win.set_j_name(n.into());
    }
    win.set_j_show_name(v.show_name);
    win.set_j_button(v.button.into());
    win.set_j_enabled(v.enabled);
    win.set_j_busy(matches!(
        state,
        plenty_ui::join::State::Joining | plenty_ui::join::State::Checking
    ));
    win.set_j_status(v.status.into());
}

/// Join Plenty Connect (Plenty Core 0.33.0's one flow), from first open and Settings › Plenty Connect: "Use Plenty
/// Connect?" when another Plenty app here is joined, else Scan the QR code and Paste a join link. What it reads comes
/// to the app's own join screen; "Yes, use Plenty Connect" joins straight away.
pub(crate) fn open_join(win: &RecorderWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    let syncs = vec![w("rec_sync_kind")];
    let weak = win.as_weak();
    let st2 = st.clone();
    let phone2 = phone.clone();
    let join_fn: Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>> =
        Box::new(move |link, now| {
            let Some(win) = weak.upgrade() else {
                return Ok(());
            };
            if now {
                if let Ok(mut s) = st2.try_borrow_mut() {
                    s.join_link = Some(link.clone());
                }
                let first = st2.try_borrow().map(|s| !s.ui().welcomed).unwrap_or(false);
                join(&win, phone2.as_ref(), link, None, first);
            } else if let Ok(mut s) = st2.try_borrow_mut() {
                show_join_link(&win, &mut s, phone2.as_ref(), link);
            }
            Ok(())
        });
    if let Some(host) = phone.join_host(&w("app_home_name"), syncs, join_fn) {
        join_open(win, host);
    }
}

/// Help: Voice Recorder's own questions, then the family's (Plenty Core 0.33.0's HelpScreen), with More help on the
/// web (plentysoftware.org, never GitHub) and Send feedback.
pub(crate) fn open_help(win: &RecorderWindow) {
    let own: Vec<(String, String)> = (1..=HELP_QUESTIONS)
        .map(|i| (w(&format!("rec_help_q{i}")), w(&format!("rec_help_a{i}"))))
        .collect();
    let items: Vec<HelpItem> = plenty_ui::help::items(&own)
        .into_iter()
        .map(|(q, a)| HelpItem {
            question: q.into(),
            answer: a.into(),
        })
        .collect();
    win.set_help_items(ModelRc::new(VecModel::from(items)));
    win.set_screen(30);
}

/// How many of Voice Recorder's own questions Help has (`rec_help_q1`…).
const HELP_QUESTIONS: usize = 8;

fn start_join(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let Some(link) = plenty_sync::link::JoinLink::read(text) else {
        say(win, Some(w("plenty_connect_bad_link")));
        return;
    };
    show_join_link(win, st, phone, link);
}

/// The join screen for a link (scanned, pasted or opened from outside), the household's name fetched away from the
/// screen.
fn show_join_link(
    win: &RecorderWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    link: plenty_sync::link::JoinLink,
) {
    st.join_link = Some(link.clone());
    show_join(win, &link, None, &plenty_ui::join::State::Checking);
    win.set_screen(7);
    let Some(c) = phone.client() else { return };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let preview = c.preview(&link).ok().flatten();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                let person = preview.as_ref().and_then(|v| v.person.clone());
                show_join(
                    &win,
                    &link,
                    person.as_deref(),
                    &plenty_ui::join::State::Ready {
                        house: preview.map(|v| v.house),
                    },
                );
            }
        });
    });
}

fn join(
    win: &RecorderWindow,
    phone: &dyn AppPhone,
    link: plenty_sync::link::JoinLink,
    name: Option<String>,
    first_open: bool,
) {
    let Some(c) = phone.client() else {
        say(win, Some(w("plenty_move_failed")));
        return;
    };
    let device = phone.device_name();
    let weak = win.as_weak();
    let shown_link = link.clone();
    std::thread::spawn(move || {
        let result = c
            .join(&link, &device, name.as_deref())
            .and_then(|_| c.hello())
            .map(|_| c.server_name().unwrap_or_default())
            .map_err(|e| e.message);
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                let state = match result {
                    Ok(house) => {
                        win.invoke_synced();
                        plenty_ui::join::State::Joined { house }
                    }
                    Err(e) => plenty_ui::join::State::Failed(e),
                };
                if first_open {
                    win.set_screen(7);
                }
                show_join(&win, &shown_link, None, &state);
            }
        });
    });
}

// ---------------------------------------------------------------- start

macro_rules! on {
    ($win:ident, $st:ident, $phone:ident, $set:ident, || $body:block) => {
        on!($win, $st, $phone, $set, | | $body)
    };
    ($win:ident, $st:ident, $phone:ident, $set:ident, |$($arg:pat_param),*| $body:block) => {{
        let w2 = $win.as_weak();
        let $st = $st.clone();
        let $phone = $phone.clone();
        $win.$set(move |$($arg),*| {
            let Some($win) = w2.upgrade() else { return };
            let _ = (&$win, &$st, &$phone);
            $body
        });
    }};
}
pub(crate) use on;

/// Borrows what's on screen for a callback, or does nothing when something else has it borrowed (never a double
/// borrow: that crashed Budget's Back).
macro_rules! st_mut {
    ($st:ident) => {
        match $st.try_borrow_mut() {
            Ok(s) => s,
            Err(_) => return,
        }
    };
}
pub(crate) use st_mut;

thread_local! {
    static LIFE: Life = const { RefCell::new(None) };
    static AFTER_CAMERA: RefCell<Option<CameraStep>> = const { RefCell::new(None) };
}

/// A step that needs the camera.
pub(crate) type CameraStep = Box<dyn FnOnce(&dyn AppPhone)>;

pub(crate) fn with_camera(phone: &dyn AppPhone, go: CameraStep) {
    if phone.allowed("camera") {
        go(phone);
        return;
    }
    AFTER_CAMERA.with(|a| *a.borrow_mut() = Some(go));
    phone.ask("camera");
}

fn camera_answered(phone: &dyn AppPhone) {
    let Some(go) = AFTER_CAMERA.with(|a| a.borrow_mut().take()) else {
        return;
    };
    if phone.allowed("camera") {
        go(phone);
    }
}

/// Android's Stop (false) and Start (true).
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn lifecycle(back: bool) {
    LIFE.with(|l| {
        if let Some(f) = l.borrow().as_ref() {
            f(back);
        }
    });
}

/// Where Android's app-settings button opens the app.
pub const SETTINGS_PLACE: &str = "settings";
/// Where a `plentyconnect://join` link opens the app: this, then the link.
pub const JOIN_PLACE: &str = "join_link:";
/// Quick record (the shortcuts, the tile, the widgets): recording straight away.
pub const QUICK_PLACE: &str = "record";
/// The recording screen (the notification).
pub const RECORDING_PLACE: &str = "recording";
/// One recording (`recording:<id>`, the Recent recordings widget).
pub const ONE_PLACE: &str = "recording:";
/// Play one in the app's player (`play:<id>`).
pub const PLAY_PLACE: &str = "play:";

fn open_at(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, place: &str) {
    if let Some(id) = place.strip_prefix(ONE_PLACE) {
        screens::open_recording(win, st, phone, id, None);
        return;
    }
    if let Some(id) = place.strip_prefix(PLAY_PLACE) {
        screens::go_tab(win, st, phone, 0);
        screens::play_row_id(win, st, phone, id);
        return;
    }
    match place {
        QUICK_PLACE | "quick" | "record-pinned" => screens::quick_record(win, st, phone),
        RECORDING_PLACE => screens::open_live(win, st, phone),
        SETTINGS_PLACE => {
            st.nav = Nav::default();
            show_settings(win, st, phone);
            win.set_screen(1);
        }
        _ => {}
    }
}

/// Runs the app in `win`. `files`: the app's files folder (None on a computer); `opened_at`: where it was opened.
pub fn run(
    win: &RecorderWindow,
    files_dir: Option<PathBuf>,
    phone: Rc<dyn AppPhone>,
    opened_at: Option<String>,
) {
    phone.log("start");
    let _ = ZONE.set(phone.zone());
    let rec = kept::rec(files_dir.as_deref(), phone.now());
    let us = kept::ui(files_dir.as_deref());
    let st = Rc::new(RefCell::new(Ui {
        rec: rec.clone(),
        us: us.clone(),
        nav: Nav::default(),
        s: screens::State::default(),
        undo: None,
        undo_words: String::new(),
        choosing: None,
        confirming: None,
        text_for: String::new(),
        ticks_for: String::new(),
        menu_for: String::new(),
        menu_values: Vec::new(),
        country: phone.country(),
        ss_back: 0,
        join_link: None,
        pass_for: String::new(),
        sync_now: SyncNow::Idle,
        welcome: None,
        first_day: std::cell::Cell::new(None),
        sharing: None,
        downloading: Arc::new(Mutex::new(None)),
        download_stop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        genuine: phone.genuine(),
    }));
    if let Some(sound) = phone.sound() {
        if !audio::recording() {
            let s2 = sound.clone();
            let _ = lock(&rec).tidy(&audio::LogicPhone(sound.as_ref()), &|p| {
                audio::seconds_of(s2.as_ref(), p)
            });
        }
        audio::start_worker(sound, rec.clone(), phone.can_transcribe());
    }
    let first = !lock(&us).welcomed;
    {
        let s = st.borrow();
        apply_look(win, &s);
        if Ui::joined(phone.as_ref()) {
            phone.every(jobs::SYNC, s.ui().own.sync_minutes);
            phone.run_job(jobs::SYNC, true);
        }
        if s.ui().own.backup_every != "OFF" {
            phone.every(jobs::BACKUP, 360);
        }
    }
    words(win, &mut st.borrow_mut());
    phone.watch_screenshots();
    if st.borrow().ui().shared.hide_screens {
        phone.secure_screen(true);
    }
    welcome_words(win);
    if first {
        // "Use Plenty Connect?" is Join Plenty Connect's own first page now (Plenty Core 0.33.0)
        win.set_screen(2);
    } else {
        let mut s = st.borrow_mut();
        screens::go_tab(win, &mut s, phone.as_ref(), 0);
    }
    wire(win, &st, &phone);
    othersync::set_screen(win, &st, &phone);
    othersync::schedule(phone.as_ref(), st.borrow().ui().own.sync_minutes);
    handle_opened(
        win,
        &mut st.borrow_mut(),
        phone.as_ref(),
        opened_at.as_deref(),
        first,
    );
    let lk = st.borrow().ui().lock.clone();
    if lk.locks(now_ms()) {
        open_lock(win, plenty_ui::lock::Purpose::Open, &lk);
    }
}

/// First open's one screen (handover §5.8).
fn welcome_words(win: &RecorderWindow) {
    let fo = plenty_ui::first_open::one_screen_join(&w("app_launcher_name"), &w("rec_first_open"));
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_tagline(SharedString::new());
    win.set_fo_main(fo.main.into());
    win.set_fo_second(fo.second.into());
    win.set_fo_third(fo.third.into());
    win.set_fo_link(fo.link.into());
}

fn handle_opened(
    win: &RecorderWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    opened_at: Option<&str>,
    first: bool,
) {
    if let Some(link) = opened_at.and_then(|p| p.strip_prefix(JOIN_PLACE)) {
        start_join(win, st, phone, link);
    } else if let Some(place) = opened_at {
        if !first || place == QUICK_PLACE || place == RECORDING_PLACE {
            open_at(win, st, phone, place);
        }
    }
}

fn opened_again(win: &RecorderWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    let Some(opened) = phone.new_opening() else {
        return;
    };
    let Ok(mut s) = st.try_borrow_mut() else {
        return;
    };
    let first = !s.ui().welcomed;
    handle_opened(win, &mut s, phone.as_ref(), opened.as_deref(), first);
}

fn words(win: &RecorderWindow, st: &mut Ui) {
    win.set_w_settings(w("rec_settings").into());
    win.set_w_more(w("rec_more").into());
    win.set_w_back(w("plenty_core_back").into());
    win.set_w_close(w("plenty_core_close").into());
    win.set_w_sort(w("rec_sort").into());
    win.set_w_use(w("ok").into());
    win.set_w_save(w("rec_save").into());
    win.set_w_done(w("plenty_done").into());
    win.set_w_cancel(w("cancel").into());
    win.set_w_delete(w("rec_delete").into());
    win.set_w_stop_selecting(w("plenty_core_close").into());
    win.set_w_star(w("rec_star").into());
    win.set_w_share(w("rec_share").into());
    win.set_w_name_it(w("rec_name_it").into());
    win.set_w_back_10(w("rec_back_10").into());
    win.set_w_forward_10(w("rec_forward_10").into());
    win.set_w_play(w("rec_play").into());
    win.set_w_pause(w("rec_pause").into());
    win.set_w_mark(w("rec_mark").into());
    win.set_w_skip(w("rec_skip_silence").into());
    win.set_w_copy(w("rec_copy").into());
    win.set_w_save_file(w("rec_save_file").into());
    win.set_w_transcript(w("rec_transcript").into());
    win.set_w_description(w("rec_description").into());
    win.set_w_details(w("rec_details").into());
    win.set_w_find(w("rec_find_in_transcript").into());
    win.set_w_previous(w("plenty_core_earlier").into());
    win.set_w_next(w("plenty_core_later").into());
    win.set_confirm_cancel(w("cancel").into());
    win.set_qr_done(w("plenty_done").into());
    win.set_ss_title(w("plenty_core_screenshots_blocked_title").into());
    win.set_ss_body(
        fill(
            "plenty_core_screenshots_blocked_body",
            &[&w("app_launcher_name")],
        )
        .into(),
    );
    win.set_ss_question(
        fill(
            "plenty_core_screenshots_allow_title",
            &[&w("app_launcher_name")],
        )
        .into(),
    );
    win.set_ss_question_body(w("plenty_core_screenshots_allow_body").into());
    win.set_ss_allow(w("plenty_core_screenshots_allow").into());
    win.set_ss_keep_off(w("plenty_core_screenshots_keep_off").into());
    screens::words(win, st);
}

/// Shows whatever's on screen again (after a hook, a sync, coming back).
pub(crate) fn refresh(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match win.get_screen() {
        0 => screens::show_main(win, st, phone),
        1 => show_settings(win, st, phone),
        10 => screens::show_recording(win, st, phone),
        12 if audio::live().on => screens::show_live(win, st, phone),
        12 => screens::live_over(win, st, phone),
        _ => {}
    }
}

fn wire(win: &RecorderWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    screens::wire(win, st, phone);
    wire_dialogs(win, st, phone);
    wire_settings(win, st, phone);
    wire_start(win, st, phone);
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        kept::on_hooked(Box::new(move || {
            let Some(win) = w2.upgrade() else { return };
            let Ok(mut s) = st2.try_borrow_mut() else {
                return;
            };
            if s.sync_now == SyncNow::Syncing {
                let problem = s.ui().own.last_problem.clone();
                s.sync_now = match problem {
                    Some(p) => SyncNow::Failed(p),
                    None => SyncNow::Synced,
                };
            }
            if win.get_dialog() == 0 && win.get_menu() == 0 {
                refresh(&win, &mut s, phone2.as_ref());
            }
        }));
    }
}

fn wire_dialogs(win: &RecorderWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_dialog_back, || {
        let d = win.get_dialog();
        let mut s = st_mut!(st);
        if d == 13 {
            othersync::code_closed();
        }
        if d == 5 {
            let was = s.confirming.take();
            othersync::cancelled(was.as_deref());
        }
        if d == 1 {
            s.choosing = None;
        }
        win.set_dialog(0);
    });
    on!(win, st, phone, on_menu_picked, |i| {
        win.set_menu(0);
        let mut s = st_mut!(st);
        let what = std::mem::take(&mut s.menu_for);
        let values = std::mem::take(&mut s.menu_values);
        let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() else {
            return;
        };
        screens::menu_picked(&win, &mut s, phone.as_ref(), &what, &v);
    });
    on!(win, st, phone, on_chose, |i| {
        let mut s = st_mut!(st);
        if let Some((what, values)) = s.choosing.take() {
            let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() else {
                return;
            };
            if !othersync::chose(&win, &mut s, phone.as_ref(), &what, &v) {
                screens::chose(&win, &mut s, phone.as_ref(), &what, &v);
            }
            return;
        }
        let picked = s.nav.chose(usize::try_from(i).ok());
        if let Some((key, v)) = picked {
            set_value(&win, &mut s, phone.as_ref(), &key, &v, None);
            show_settings(&win, &s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_confirmed, || {
        let mut s = st_mut!(st);
        let what = s.confirming.take().unwrap_or_default();
        confirmed(&win, &mut s, phone.as_ref(), &what);
    });
    on!(win, st, phone, on_confirm_cancelled, || {
        let mut s = st_mut!(st);
        let was = s.confirming.take();
        if was.as_deref() == Some("bin_told") {
            confirmed(&win, &mut s, phone.as_ref(), "bin_told");
            return;
        }
        if let Some(what) = was.as_deref() {
            if screens::confirm_cancelled(&win, &mut s, phone.as_ref(), what) {
                return;
            }
        }
        othersync::cancelled(was.as_deref());
    });
    on!(win, st, phone, on_confirm_other_tapped, || {});
    on!(win, st, phone, on_text_done, |text| {
        let mut s = st_mut!(st);
        let what = std::mem::take(&mut s.text_for);
        if !screens::text_done(&win, &mut s, phone.as_ref(), &what, &text) {
            win.set_dialog(0);
        }
    });
    on!(win, st, phone, on_text_cancelled, || {
        st_mut!(st).text_for.clear();
    });
    on!(win, st, phone, on_tk_toggled, |i| {
        use slint::Model;
        let ticks = win.get_tk_ticks();
        if let Some(mut t) = ticks.row_data(usize::try_from(i).unwrap_or(usize::MAX)) {
            if t.enabled {
                t.on = !t.on;
                ticks.set_row_data(usize::try_from(i).unwrap_or(0), t);
            }
        }
    });
    on!(win, st, phone, on_tk_done, || {
        let mut s = st_mut!(st);
        let what = std::mem::take(&mut s.ticks_for);
        let ticks = ticks_now(&win);
        win.set_dialog(0);
        screens::ticks_done(&win, &mut s, phone.as_ref(), &what, &ticks);
    });
    on!(win, st, phone, on_tk_other_tapped, || {});
    on!(win, st, phone, on_tp_stepped, |_p, _by| {});
    on!(win, st, phone, on_tp_half, |_pm| {});
    on!(win, st, phone, on_tp_use, || {});
    on!(win, st, phone, on_tp_other_pressed, || {});
    on!(win, st, phone, on_dp_stepped, |_p, _by| {});
    on!(win, st, phone, on_dp_use, || {});
    on!(win, st, phone, on_so_another_way, || {
        win.set_dialog(0);
        othersync::code_closed();
    });
    on!(win, st, phone, on_so_closed, || {
        othersync::code_closed();
    });
    on!(win, st, phone, on_pw_done, |text| {
        let s = st_mut!(st);
        let what = s.pass_for.clone();
        if let Some(kind) = what.strip_prefix("lock:") {
            // Lock exports and backups: the export locked with this password (the age format)
            if text.trim().is_empty() {
                return;
            }
            win.set_dialog(0);
            screens::export_out(
                &win,
                &s,
                phone.as_ref(),
                kind == "share",
                Some(text.as_str()),
            );
        } else if what == "folder_pw" {
            if text.trim().is_empty() {
                return;
            }
            win.set_dialog(0);
            othersync::folder_password(&win, &s, phone.as_ref(), &text);
        } else if what == "backup_password" {
            if text.trim().is_empty() {
                return;
            }
            win.set_dialog(0);
            let r = phone.set_backup_password(Some(&text));
            say(
                &win,
                Some(r.map(|_| w("plenty_settings_saved")).unwrap_or_else(|e| e)),
            );
            show_settings(&win, &s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_pw_cancelled, || {});
    on!(win, st, phone, on_sh_place, |i| {
        let mut s = st_mut!(st);
        screens::share_place(&win, &mut s, usize::try_from(i).unwrap_or(0));
    });
    on!(win, st, phone, on_sh_right, |r, v| {
        let mut s = st_mut!(st);
        screens::share_right(&win, &mut s, usize::try_from(r).unwrap_or(0), v);
    });
    on!(win, st, phone, on_sh_done, || {
        let mut s = st_mut!(st);
        screens::share_done(&win, &mut s, phone.as_ref());
    });
}

fn confirmed(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    if othersync::confirmed(win, st, phone, what) || screens::confirmed(win, st, phone, what) {
        return;
    }
    match what {
        "bin_told" => {
            let words = std::mem::take(&mut st.undo_words);
            win.set_message_action(w("rec_undo").into());
            win.set_can_undo(true);
            win.set_message(words.into());
        }
        "leave" | "leave_all" => {
            let Some(c) = phone.client() else { return };
            let all = what == "leave_all";
            let rec = st.rec.clone();
            let weak = win.as_weak();
            let now = phone.now();
            std::thread::spawn(move || {
                let r = c.leave(all).map_err(|e| e.message);
                if r.is_ok() {
                    recorder_logic::connect::left(&mut lock(&rec), now);
                }
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_message(
                            r.map(|_| w("plenty_connect_left_keep"))
                                .unwrap_or_else(|e| e)
                                .into(),
                        );
                        win.invoke_tick();
                    }
                });
            });
            phone.every(jobs::SYNC, 0);
        }
        "bin_off" => {
            {
                let mut u = st.ui();
                u.shared.use_bin = false;
                u.save();
            }
            show_bin(win, st, phone);
        }
        "empty_bin" => {
            let _ = st.r().empty_bin(phone.now(), true);
            show_bin(win, st, phone);
        }
        "" => {}
        other => {
            let app = st.ctx().app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

fn do_action(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, d: plenty_ui::actions::Do) {
    use plenty_ui::actions::{Do, System};
    match d {
        Do::Open(url) => phone.open_link(&url),
        Do::Copy(text) => {
            phone.copy(&text);
            say(win, Some(w("plenty_crash_copied")));
        }
        Do::System(s) => phone.open_system(match s {
            System::Accessibility => "accessibility",
            System::Notifications => "notifications",
            System::AppDetails => "app",
        }),
        Do::Confirm {
            title,
            body,
            button,
            danger,
            then,
        } => {
            confirm(win, st, &then, &title, &body, &button, &w("cancel"), danger);
        }
        // Help and Send feedback: the app's own pages (Plenty Core 0.33.0's HelpScreen and FeedbackScreen)
        Do::Help => open_help(win),
        Do::Feedback => {
            win.set_feedback_details(phone.feedback_details().into());
            win.set_feedback_from(win.get_screen());
            win.set_screen(31);
        }
        Do::ResetSettings => {
            let _ = recorder_logic::data::reset_settings(&mut st.r());
            apply_look(win, st);
            show_settings(win, st, phone);
        }
    }
}

fn settings_action(win: &RecorderWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if othersync::action(win, st, phone, id) || screens::settings_action(win, st, phone, id) {
        return;
    }
    match id {
        plenty_ui::privacy::CLEAR_SENT => {
            let _ = plenty_shell::privacy_round::action(id);
            show_settings(win, st, phone);
        }
        "connect_this" => {
            if let Some((pkg, _)) = st.welcome.clone() {
                match phone.code_from(&pkg) {
                    Ok(link) => join(win, phone, link, None, false),
                    Err(e) => say(win, Some(e)),
                }
            }
        }
        "sync_now" => {
            st.sync_now = SyncNow::Syncing;
            phone.run_job(jobs::SYNC, true);
        }
        "leave" => confirm(
            win,
            st,
            "leave",
            &w("plenty_connect_leave"),
            &w("plenty_connect_leave_one_confirm").replace("%1$s", &w("plenty_connect")),
            &w("plenty_connect_leave"),
            &w("cancel"),
            true,
        ),
        "leave_all" => confirm(
            win,
            st,
            "leave_all",
            &w("plenty_connect_leave_all"),
            &w("plenty_connect_leave_all_info"),
            &w("plenty_connect_leave_all"),
            &w("cancel"),
            true,
        ),
        "backup_folder" => {
            let us = st.us.clone();
            let w3 = win.as_weak();
            phone.pick_folder(Box::new(move |tree| {
                let Some(tree) = tree else { return };
                {
                    let mut u = lock(&us);
                    u.own.backup_folder = Some(tree);
                    if u.own.backup_every == "OFF" {
                        u.own.backup_every = "DAILY".into();
                    }
                    u.save();
                }
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        win.invoke_tick();
                    }
                });
            }));
            phone.every(jobs::BACKUP, 360);
        }
        "backup_now" => {
            let r = back_up(phone, &st.rec, &st.us);
            say(
                win,
                Some(r.map(|_| w("plenty_backups_done")).unwrap_or_else(|e| e)),
            );
        }
        "notifications" => {
            if phone.allowed("notifications") {
                phone.open_system("notifications");
            } else {
                phone.ask("notifications");
            }
        }
        "camera" | "microphone" | "location" => {
            if phone.allowed(id) {
                phone.open_system("app");
            } else {
                phone.ask(id);
            }
        }
        "android_permissions" => phone.open_system("app"),
        "app_lock" => {
            let lk = st.ui().lock.clone();
            let purpose = if lk.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            open_lock(win, purpose, &lk);
        }
        "bin" => {
            show_bin(win, st, phone);
            win.set_screen(5);
        }
        other => {
            let app = st.ctx().app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

fn wire_settings(win: &RecorderWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_open_settings, || {
        let mut s = st_mut!(st);
        s.nav = Nav::default();
        show_settings(&win, &s, phone.as_ref());
        win.set_screen(1);
    });
    on!(win, st, phone, on_settings_back, || {
        let mut s = st_mut!(st);
        if s.nav.back() {
            show_settings(&win, &s, phone.as_ref());
        } else {
            screens::back_from_settings(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_settings_searched, |q| {
        let mut s = st_mut!(st);
        s.nav.query = q.to_string();
        show_settings(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_settings_toggled, |sec, r, _on| {
        let mut s = st_mut!(st);
        let cx = s.ctx();
        let row = {
            let sh = s.ui().shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        if let Some(row) = row {
            if let Tapped::Set(k, v) = s.nav.tap(&row) {
                set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row));
            }
        }
        show_settings(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_settings_tapped, |sec, r| {
        let mut s = st_mut!(st);
        let cx = s.ctx();
        let row = {
            let sh = s.ui().shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        let Some(row) = row else { return };
        match s.nav.tap(&row) {
            Tapped::Opened => {
                let privacy = s.nav.stack.last().map(String::as_str) == Some(ids::PRIVACY);
                if privacy
                    && s.ui().shared.ask_about_screenshots()
                    && !phone.can_notice_screenshots()
                {
                    s.ss_back = 1;
                    win.set_screen(9);
                }
            }
            Tapped::Choose {
                title,
                options,
                chosen,
            } => {
                win.set_choice_title(title.into());
                win.set_choice_index(chosen as i32);
                win.set_choice_options(strings(options));
                win.set_dialog(1);
            }
            Tapped::Set(k, v) => set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row)),
            Tapped::Action(id) => {
                if !othersync::row_action(&win, &mut s, phone.as_ref(), &id, r as usize) {
                    settings_action(&win, &mut s, phone.as_ref(), &id)
                }
            }
            // Transfer between devices' buttons and What's stored (Plenty Core 0.32.0): answered as they were before
            Tapped::Move(m) => settings_action(&win, &mut s, phone.as_ref(), m.id()),
            Tapped::Open(url) => phone.open_link(&url),
            // Settings › Plenty Connect's Join Plenty Connect: the one join flow (Plenty Core 0.33.0)
            Tapped::Join => {
                drop(s);
                open_join(&win, &st, &phone);
                return;
            }
            Tapped::Colour => {
                if let Row::Colour {
                    title,
                    key,
                    palette,
                    chosen,
                    ..
                } = row.base().clone()
                {
                    open_colour(&win, &title, key, &palette, chosen);
                }
            }
            Tapped::Nothing => {}
        }
        if win.get_screen() == 1 && win.get_dialog() == 0 {
            show_settings(&win, &s, phone.as_ref());
        }
    });
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        wire_colour(win, move |key, c| {
            if let Some(win) = w2.upgrade() {
                let Ok(mut s) = st2.try_borrow_mut() else {
                    return;
                };
                set_value(
                    &win,
                    &mut s,
                    phone2.as_ref(),
                    key,
                    &Value::Int(i64::from(c)),
                    None,
                );
                show_settings(&win, &s, phone2.as_ref());
            }
        });
    }
    on!(win, st, phone, on_bin_restored, |i| {
        let s = st_mut!(st);
        let id = s
            .r()
            .bin
            .entries
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .map(|b| b.id.clone());
        if let Some(id) = id {
            let back = s.r().restore(&[id], phone.now()).unwrap_or_default();
            if back.is_empty() {
                say(&win, Some(w("plenty_bin_restore_failed")));
            }
        }
        show_bin(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_bin_emptied, || {
        let mut s = st_mut!(st);
        confirm(
            &win,
            &mut s,
            "empty_bin",
            &w("plenty_bin_empty"),
            &w("plenty_bin_empty_sure"),
            &w("plenty_bin_empty"),
            &w("cancel"),
            true,
        );
    });
    on!(win, st, phone, on_bin_use_toggled, |on| {
        let mut s = st_mut!(st);
        if on {
            {
                let mut u = s.ui();
                u.shared.use_bin = true;
                u.save();
            }
            show_bin(&win, &s, phone.as_ref());
        } else {
            let (title, body, button, cancel) = plenty_ui::bin::turn_off();
            confirm(
                &win, &mut s, "bin_off", &title, &body, &button, &cancel, true,
            );
            win.set_bin_use(true);
        }
    });
    on!(win, st, phone, on_bin_export, || {
        let s = st_mut!(st);
        let text = s.r().bin.to_json().to_string();
        let tmp = phone
            .cache()
            .unwrap_or_else(std::env::temp_dir)
            .join("plenty-voice-recorder-bin.json");
        if std::fs::write(&tmp, text).is_ok() {
            phone.save_file(
                "plenty-voice-recorder-bin.json",
                "application/json",
                tmp,
                Box::new(|_| {}),
            );
        }
    });
    on!(win, st, phone, on_file_in, |tag| {
        let mut s = st_mut!(st);
        let tag = tag.to_string();
        if let Some(code) = tag.strip_prefix("join:") {
            start_join(&win, &mut s, phone.as_ref(), code);
            return;
        }
        screens::file_in(&win, &mut s, phone.as_ref(), &tag);
    });
}

fn wire_start(win: &RecorderWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_fo_start, || {
        let mut s = st_mut!(st);
        {
            let mut u = s.ui();
            u.welcomed = true;
            u.save();
        }
        screens::go_tab(&win, &mut s, phone.as_ref(), 0);
    });
    on!(win, st, phone, on_fo_backup, || {
        let w3 = win.as_weak();
        phone.pick_file(
            "*/*",
            Box::new(move |got| {
                if let Some((path, _)) = got {
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(win) = w3.upgrade() {
                            win.invoke_file_in(format!("first:{}", path.to_string_lossy()).into());
                        }
                    });
                }
            }),
        );
    });
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        win.on_fo_join(move || {
            if let Some(win) = w2.upgrade() {
                open_join(&win, &st2, &phone2);
            }
        });
    }
    on!(win, st, phone, on_fo_link_pressed, || {
        phone.open_link(plenty_ui::first_open::PRIVACY_URL);
    });
    // Help's More help on the web, and Send feedback's Email it and Report on GitHub (Plenty Core 0.33.0)
    on!(win, st, phone, on_help_web, || {
        let app = st.borrow().ctx().app;
        if let Some(plenty_ui::actions::Do::Open(url)) =
            plenty_ui::actions::action("help_web", &app, &phone.android())
        {
            phone.open_link(&url);
        }
    });
    on!(
        win,
        st,
        phone,
        on_feedback_send,
        |email, message, details| {
            let app = st.borrow().ctx().app;
            let form = plenty_ui::feedback::Form::new(&app, &phone.feedback_details());
            let link = if email {
                form.email(message.as_str(), details)
            } else {
                form.github(message.as_str(), details)
            };
            match link {
                Some(l) => phone.open_link(&l),
                None => say(&win, Some(w("plenty_core_feedback_empty"))),
            }
        }
    );
    on!(win, st, phone, on_join_back, || {
        let mut s = st_mut!(st);
        let welcomed = s.ui().welcomed;
        if welcomed {
            s.nav = Nav::default();
            s.nav.open(ids::CONNECT);
            show_settings(&win, &s, phone.as_ref());
            win.set_screen(1);
        } else {
            win.set_screen(2);
        }
    });
    on!(win, st, phone, on_join_pressed, || {
        let mut s = st_mut!(st);
        let Some(link) = s.join_link.clone() else {
            return;
        };
        if win.get_j_button() == plenty_ui::words::word("plenty_got_it") {
            let welcomed = s.ui().welcomed;
            if welcomed {
                s.nav = Nav::default();
                s.nav.open(ids::CONNECT);
                show_settings(&win, &s, phone.as_ref());
                win.set_screen(1);
            } else {
                {
                    let mut u = s.ui();
                    u.welcomed = true;
                    u.save();
                }
                screens::go_tab(&win, &mut s, phone.as_ref(), 0);
            }
            return;
        }
        let name = win.get_j_name().trim().to_string();
        let given = if win.get_j_locked() || name.is_empty() {
            None
        } else {
            Some(name)
        };
        show_join(&win, &link, None, &plenty_ui::join::State::Joining);
        join(&win, phone.as_ref(), link, given, false);
    });
    on!(win, st, phone, on_synced, || {
        let s = st_mut!(st);
        let m = s.ui().own.sync_minutes;
        phone.every(jobs::SYNC, m);
        phone.run_job(jobs::SYNC, true);
    });
    on!(win, st, phone, on_tick, || {
        if let Ok(mut s) = st.try_borrow_mut() {
            if win.get_menu() == 0 && win.get_dialog() == 0 {
                refresh(&win, &mut s, phone.as_ref());
            }
        }
    });
    on!(win, st, phone, on_fast_tick, || {
        if let Ok(mut s) = st.try_borrow_mut() {
            screens::fast_tick(&win, &mut s, phone.as_ref());
        }
    });
    // App lock
    {
        let st_get = st.clone();
        let st_put = st.clone();
        let w2 = win.as_weak();
        let phone2 = phone.clone();
        let phone3 = phone.clone();
        wire_lock(
            win,
            move || st_get.borrow().ui().lock.clone(),
            move |lk, outcome| {
                let Ok(s) = st_put.try_borrow() else { return };
                {
                    let mut u = s.ui();
                    u.lock = lk;
                    u.save();
                }
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == 1 {
                        show_settings(&win, &s, phone3.as_ref());
                    }
                }
            },
            move |then| phone2.ask_fingerprint(Box::new(move |a| then(a == 1))),
        );
    }
    {
        let w2 = win.as_weak();
        let st_life = st.clone();
        let phone2 = phone.clone();
        LIFE.with(|l| {
            *l.borrow_mut() = Some(Box::new(move |back| {
                let Some(win) = w2.upgrade() else { return };
                let now = now_ms();
                let Ok(mut s) = st_life.try_borrow_mut() else {
                    return;
                };
                if back {
                    let lk = s.ui().lock.clone();
                    if !win.get_lock_shown() && lk.locks(now) {
                        open_lock(&win, plenty_ui::lock::Purpose::Open, &lk);
                        return;
                    }
                    if win.get_dialog() == 0 && win.get_menu() == 0 {
                        refresh(&win, &mut s, phone2.as_ref());
                    }
                    drop(s);
                    camera_answered(phone2.as_ref());
                    screens::permission_answered(&win, &st_life, &phone2);
                    opened_again(&win, &st_life, &phone2);
                } else if !win.get_lock_shown() {
                    let mut u = s.ui();
                    u.lock.left(now);
                    u.save();
                }
            }));
        });
    }
    on!(win, st, phone, on_check_screenshot, || {
        let ask = st.borrow().ui().shared.ask_about_screenshots();
        if !ask || !phone.screenshot_tried() {
            return;
        }
        let Ok(mut s) = st.try_borrow_mut() else {
            return;
        };
        s.ss_back = win.get_screen();
        win.set_screen(9);
    });
    for allow in [true, false] {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        let answer = move || {
            let Some(win) = w2.upgrade() else { return };
            let Ok(s) = st.try_borrow() else { return };
            let hide = {
                let mut u = s.ui();
                u.shared.answer_screenshots(allow);
                u.save();
                u.shared.hide_screens
            };
            phone.secure_screen(hide);
            win.set_screen(s.ss_back);
            if s.ss_back == 1 {
                show_settings(&win, &s, phone.as_ref());
            }
        };
        if allow {
            win.on_ss_allowed(answer);
        } else {
            win.on_ss_kept_off(answer);
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    /// Every word the app asks for by name is there (Voice Recorder's own, or Plenty Core's).
    #[test]
    fn every_word_asked_for_is_there() {
        let sources = [
            include_str!("lib.rs"),
            include_str!("screens.rs"),
            include_str!("pages.rs"),
            include_str!("audio.rs"),
            include_str!("othersync.rs"),
        ];
        let mut missing = Vec::new();
        for src in sources {
            for part in src
                .split("w(\"")
                .skip(1)
                .chain(src.split("fill(\"").skip(1))
            {
                let Some(end) = part.find('"') else { continue };
                let key = &part[..end];
                if key.contains('{') || key.is_empty() {
                    continue;
                }
                if !recorder::words::has(key) && !plenty_ui::words::has(key) {
                    missing.push(key.to_string());
                }
            }
        }
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "missing words: {missing:?}");
    }

    #[test]
    fn the_settings_pages_build() {
        let s = recorder::settings::defaults();
        let st = crate::pages::ModelState::default();
        for id in [
            crate::pages::RECORDING,
            crate::pages::TRANSCRIPTION,
            plenty_ui::settings::ids::NOTIFICATIONS,
            plenty_ui::settings::ids::PERMISSIONS,
        ] {
            let p = crate::pages::page(
                &s,
                id,
                crate::pages::Allowed::default(),
                &crate::pages::Mics::default(),
                &st,
            )
            .unwrap();
            assert!(!p.sections.is_empty(), "{id}");
        }
        let m = plenty_ui::settings::main(&crate::pages::app());
        assert!(!m.sections.is_empty());
    }
}
