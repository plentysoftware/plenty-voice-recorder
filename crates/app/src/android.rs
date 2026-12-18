//! On Android: the app's start, the shell's hooks (the recording's notification buttons, Android's recording and
//! playing events, the three widgets, background jobs, the family door) and the phone's side of [`crate::AppPhone`]
//! and [`crate::audio::Sound`], all through Plenty Core's shell.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::calendar_bridge::Zone as _;
use plenty_sync::{AppInfo, Client, SystemClock};
use recorder::format::Format;

use crate::audio::{self, MicAsk, Notice, Sound, Speaker};
use crate::kept::{self, lock};
use crate::{jobs, w, RecorderWindow};

static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();

/// 0.20.3's channels, ids kept: While recording, Transcribing; and When a recording stops by itself.
const CH_RECORDING: &str = "recording";
const CH_TRANSCRIBING: &str = "transcribing";
const TRANSCRIBING_NOTE: i32 = 0x504c54;
const STOPPED_NOTE: i32 = 0x504c55;
const MIC: &str = "android.permission.RECORD_AUDIO";
const FINE: &str = "android.permission.ACCESS_FINE_LOCATION";
const COARSE: &str = "android.permission.ACCESS_COARSE_LOCATION";

/// The widgets' providers (0.20.3 had none; new class names).
const W_QUICK: &str = "org.plentysoftware.recorder.QuickRecordWidget";
const W_RECORD: &str = "org.plentysoftware.recorder.RecordWidget";
const W_RECENT: &str = "org.plentysoftware.recorder.RecentWidget";

fn now() -> i64 {
    crate::now_ms()
}

/// The client: its details in a plenty-store in the app's own folder (`connect`), signing with the Keystore key
/// 0.20.3 made (`plenty-connect-recorder`), so a joined phone stays joined.
fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            if let Some(dir) = files.parent() {
                let left = plenty_store::takeover::read_left(dir, &["plenty_connect"]);
                if let Some(old) = left.prefs.get("plenty_connect") {
                    let old: std::collections::BTreeMap<String, serde_json::Value> =
                        old.iter().map(|(k, v)| (k.clone(), v.plain())).collect();
                    let n = plenty_sync::client::take_over(store.as_ref(), &old).unwrap_or(0);
                    p.log(&format!("connect: took over {n} details"));
                }
            }
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(crate::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: crate::APP.into(),
                version: crate::pages::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

fn channels(p: &ShellPhone) {
    use plenty_shell::notify::{make_channel, Channel, Importance};
    let _ = make_channel(
        p,
        &Channel {
            sound: false,
            vibrate: false,
            ..Channel::new(
                CH_TRANSCRIBING,
                &w("rec_transcribe_channel"),
                Importance::Low,
            )
        },
    );
}

/// The shell's phone.
#[derive(Clone, Copy)]
struct Android(&'static ShellPhone);

fn random_id() -> String {
    use std::io::Read;
    let mut b = [0u8; 16];
    let _ = std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b));
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    )
}

struct Out(plenty_shell::audio::Output);

impl Speaker for Out {
    fn write(&self, pcm: &[i16], wait: Duration) -> Result<usize, String> {
        self.0.write(pcm, wait)
    }
    fn start(&self) {
        let _ = self.0.start();
    }
    fn pause(&self) {
        let _ = self.0.pause();
    }
}

impl Sound for Android {
    fn start_mic(&self, ask: MicAsk, mut each: audio::Each) -> Result<(), String> {
        let _ = plenty_shell::audio::watch_recording(self.0, true);
        plenty_shell::audio::start_mic(
            self.0,
            plenty_shell::audio::MicSpec {
                rate: ask.rate,
                channels: ask.channels,
                device: ask.device,
                call: ask.call,
                noise: ask.noise,
                agc: ask.agc,
            },
            move |pcm| each(pcm),
        )
    }
    fn pause_mic(&self, on: bool) {
        let _ = plenty_shell::audio::pause_mic(self.0, on);
    }
    fn stop_mic(&self) {
        let _ = plenty_shell::audio::stop_mic(self.0);
        let _ = plenty_shell::audio::watch_recording(self.0, false);
    }
    fn show(&self, n: &Notice) -> Result<(), String> {
        plenty_shell::audio::show(
            self.0,
            &plenty_shell::audio::RecordingNotice {
                channel: CH_RECORDING.into(),
                channel_name: w("rec_channel"),
                quiet: n.quiet,
                title: n.title.clone(),
                text: n.text.clone(),
                since_ms: n.since_ms,
                buttons: n.buttons.clone(),
                open: crate::RECORDING_PLACE.into(),
            },
        )
    }
    fn hide(&self) {
        let _ = plenty_shell::audio::stop(self.0);
    }
    fn mics(&self) -> Vec<(String, i32, u32, u16)> {
        plenty_shell::audio::mics(self.0)
            .into_iter()
            .map(|m| {
                let (rate, ch) = m.most();
                (m.kind.id().to_string(), m.id, rate, ch)
            })
            .collect()
    }
    fn effects(&self) -> (bool, bool) {
        let e = plenty_shell::audio::effects(self.0);
        (e.noise, e.agc)
    }
    fn bluetooth(&self, device: i32, on: bool) {
        let _ = plenty_shell::audio::bluetooth(self.0, device, on);
    }
    fn in_call(&self) -> bool {
        plenty_shell::audio::in_call(self.0)
    }
    fn speaker(&self, rate: u32, channels: u16) -> Result<Box<dyn Speaker>, String> {
        Ok(Box::new(Out(plenty_shell::audio::Output::open(
            rate, channels,
        )?)))
    }
    fn playing(&self, on: bool) {
        let _ = plenty_shell::audio::playing(self.0, on);
    }
    fn decode(&self, path: &Path) -> Result<(Vec<i16>, u32, u16), String> {
        let mut all = Vec::new();
        let mut spec = (16_000, 1);
        plenty_shell::codec::decode(path, |p, r, c| {
            all.extend_from_slice(p);
            spec = (r, c);
            all.len() < 1_500_000_000
        })
        .map_err(|e| e.to_string())?;
        Ok((all, spec.0, spec.1))
    }
    fn writer(
        &self,
        path: &Path,
        format: Format,
        rate: u32,
        channels: u16,
        bitrate: u32,
    ) -> Result<Box<dyn plenty_audio::SoundWriter>, String> {
        use plenty_shell::codec::{Container, PlatformWriter, MIME_AAC, MIME_AMR_WB};
        let w = match format {
            Format::ThreeGp => {
                PlatformWriter::create(path, Container::ThreeGpp, MIME_AMR_WB, 16_000, 1, 23_850)
            }
            _ => PlatformWriter::create(path, Container::Mp4, MIME_AAC, rate, channels, bitrate),
        };
        Ok(Box::new(w.map_err(|e| e.to_string())?))
    }
    fn free(&self) -> u64 {
        self.0
            .files()
            .and_then(|f| rustix::fs::statvfs(&f).ok())
            .map(|s| s.f_bavail.saturating_mul(s.f_frsize))
            .unwrap_or(u64::MAX)
    }
    fn now(&self) -> i64 {
        now()
    }
    fn new_id(&self) -> String {
        random_id()
    }
    fn model(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn transcribing(&self, left: Option<usize>) {
        match left {
            Some(n) => {
                channels(self.0);
                let note = plenty_shell::notify::Notice {
                    id: TRANSCRIBING_NOTE,
                    channel: CH_TRANSCRIBING.into(),
                    title: w("rec_transcribing"),
                    text: crate::count("rec_transcribing_left", i64::try_from(n).unwrap_or(0)),
                    actions: vec![("rec-stop-transcribing".into(), w("rec_transcribe_stop"))],
                    ongoing: true,
                    silent: true,
                    ..plenty_shell::notify::Notice::default()
                };
                let _ = plenty_shell::notify::show_notice(self.0, &note);
            }
            None => {
                let _ = plenty_shell::notify::cancel(self.0, TRANSCRIBING_NOTE);
            }
        }
    }
    fn stopped_by_itself(&self, words: &str) {
        let note = plenty_shell::notify::Notice {
            id: STOPPED_NOTE,
            channel: CH_RECORDING.into(),
            title: w("rec_saved"),
            text: words.to_string(),
            ..plenty_shell::notify::Notice::default()
        };
        let _ = plenty_shell::notify::show_notice(self.0, &note);
    }
    fn widgets(&self) {
        for p in [W_QUICK, W_RECORD, W_RECENT] {
            let _ = plenty_shell::widget::refresh(self.0, p);
        }
    }
    fn engine(&self) -> Box<dyn plenty_transcribe::runner::Engine + Send> {
        Box::new(plenty_transcribe::whisper::Whisper::default())
    }
}

impl crate::AppPhone for Android {
    fn zone(&self) -> String {
        plenty_shell::zone::PhoneZone::new(self.0).id()
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn phone_24(&self) -> Option<bool> {
        Some(plenty_shell::phone::uses_24_hour(self.0))
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
    fn sound(&self) -> Option<Arc<dyn Sound>> {
        Some(Arc::new(*self))
    }
    fn run_job(&self, job: &str, network: bool) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(0),
            network,
        );
    }
    fn run_later(&self, job: &str, secs: i64) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(secs.max(0)),
            false,
        );
    }
    fn every(&self, job: &str, minutes: i64) {
        let name = format!("{job}_every");
        if minutes > 0 {
            let _ = plenty_shell::background::schedule(
                self.0,
                &name,
                plenty_shell::background::When::Every(minutes.max(15)),
                job == jobs::SYNC,
            );
        } else {
            let _ = plenty_shell::background::cancel(self.0, &name);
        }
    }
    fn widgets_changed(&self) {
        Sound::widgets(self);
    }
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn genuine(&self) -> Option<bool> {
        plenty_shell::privacy_round::genuine(self.0)
    }
    fn join_host(
        &self,
        app: &str,
        syncs: Vec<String>,
        join: Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>>,
    ) -> Option<std::rc::Rc<dyn plenty_ui::join_start::Host>> {
        let p: &'static ShellPhone = self.0;
        Some(std::rc::Rc::new(
            plenty_shell::join::ShellJoin::new(
                p,
                app,
                move || client(p).is_some_and(|c| c.is_joined() && !c.needs_rejoin()),
                join,
            )
            .with_syncs(syncs),
        ))
    }
    fn feedback_details(&self) -> String {
        let a = plenty_shell::crash::about(self.0);
        plenty_ui::feedback::details(
            &a.name,
            Some(&a.version),
            None,
            &a.android,
            a.api,
            &a.maker,
            &a.model,
        )
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn watch_screenshots(&self) {
        let _ = plenty_shell::files::watch_screenshots(self.0);
    }
    fn screenshot_tried(&self) -> bool {
        plenty_shell::files::screenshot_tried(self.0)
    }
    fn can_notice_screenshots(&self) -> bool {
        plenty_shell::files::can_notice_screenshots(self.0)
    }
    fn first_day(&self, country: Option<&str>) -> Option<i32> {
        plenty_shell::phone::first_day(self.0, country)
    }
    fn android(&self) -> String {
        format!("API {}", plenty_shell::phone::sdk(self.0))
    }
    fn copy(&self, text: &str) {
        let _ = plenty_shell::files::copy_text(self.0, "Plenty Voice Recorder", text);
    }
    fn share_text(&self, title: &str, words: &str) {
        let _ = plenty_shell::files::share_text(self.0, title, words);
    }
    fn share_paths(&self, files: &[(PathBuf, String)]) -> Result<(), String> {
        let mut paths = Vec::new();
        for (path, mime) in files {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let shared = plenty_shell::files::shared_file(self.0, &name)
                .ok_or_else(|| w("plenty_move_failed"))?;
            std::fs::copy(path, &shared).map_err(|_| w("plenty_move_failed"))?;
            paths.push((shared, mime.clone()));
        }
        plenty_shell::files::share_files(self.0, &paths, "Plenty Voice Recorder")
    }
    fn save_file(&self, name: &str, mime: &str, from: PathBuf, then: Box<dyn FnOnce(bool) + Send>) {
        let p = self.0;
        let pick = plenty_shell::files::Pick::Create(mime.into(), name.into());
        let _ = plenty_shell::files::pick(p, &pick, move |got| {
            let ok = got.is_some_and(|address| {
                std::fs::File::open(&from)
                    .ok()
                    .and_then(|mut f| {
                        let mut out = plenty_shell::files::open_write(p, &address).ok()?;
                        std::io::copy(&mut f, &mut out).ok()
                    })
                    .is_some()
            });
            let _ = std::fs::remove_file(&from);
            then(ok);
        });
    }
    fn pick_file(&self, mime: &str, then: crate::GotFile) {
        let p = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::Open(mime.into()),
            move |got| {
                let r = got.and_then(|address| {
                    let name = plenty_shell::files::display_name(p, &address)
                        .unwrap_or_else(|| plenty_shell::inbound::name_from_address(&address));
                    let dest = p.cache()?.join(format!("picked-{}", now()));
                    let mut input = plenty_shell::files::open_read(p, &address).ok()?;
                    let mut out = std::fs::File::create(&dest).ok()?;
                    std::io::copy(&mut input, &mut out).ok()?;
                    Some((dest, name))
                });
                then(r);
            },
        );
    }
    fn pick_folder(&self, then: crate::GotText) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, then);
    }
    fn folder(&self, tree: &str) -> Option<Box<dyn plenty_sync::phone::folder::Folder>> {
        Some(Box::new(plenty_shell::files::TreeFolder::new(self.0, tree)))
    }
    fn scan_code(&self, prompt: &str, then: crate::GotText) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(match a {
                plenty_shell::biometric::Answer::Yes => 1,
                plenty_shell::biometric::Answer::No => 0,
                plenty_shell::biometric::Answer::NotHere => -1,
            });
        });
    }
    fn ask(&self, permission: &str) {
        let list: &[&str] = match permission {
            "notifications" => &[plenty_shell::permission::NOTIFICATIONS],
            "camera" => &[plenty_shell::permission::CAMERA],
            "microphone" => &[MIC],
            "location" => &[COARSE, FINE],
            _ => return,
        };
        let _ = plenty_shell::permission::ask(self.0, list);
    }
    fn allowed(&self, permission: &str) -> bool {
        let p = match permission {
            "notifications" => plenty_shell::permission::NOTIFICATIONS,
            "camera" => plenty_shell::permission::CAMERA,
            "microphone" => MIC,
            "location" => COARSE,
            _ => return false,
        };
        plenty_shell::permission::has(self.0, p)
    }
    fn location(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let p = self.0;
        std::thread::spawn(move || {
            let pos = plenty_shell::location::recent(p, plenty_shell::location::RECENT)
                .or_else(|| plenty_shell::location::current(p, plenty_shell::location::WAIT));
            then(pos.map(|x| format!("{:.5},{:.5}", x.lat, x.lon)));
        });
    }
    fn add_widget(&self, kind: &str) -> bool {
        let class = match kind {
            "record" => W_RECORD,
            "recent" => W_RECENT,
            _ => W_QUICK,
        };
        plenty_shell::widget::can_pin(self.0) && plenty_shell::widget::request_pin(self.0, class)
    }
    fn pin_quick(&self) -> bool {
        let s = plenty_shell::shortcut::Shortcut::new(
            "record-pinned",
            &w("rec_quick_record"),
            crate::QUICK_PLACE,
        )
        .icon(plenty_shell::shortcut::ShortcutIcon::Drawable(
            "rec_shortcut".into(),
        ));
        plenty_shell::shortcut::pin(self.0, &s)
    }
    fn new_opening(&self) -> Option<Option<String>> {
        plenty_shell::widget::took_new_intent(self.0).then(|| opened_place(self.0))
    }
    fn has_backup_password(&self) -> bool {
        plenty_shell::secret::has_backup_password(self.0)
    }
    fn set_backup_password(&self, password: Option<&str>) -> Result<(), String> {
        plenty_shell::secret::set_backup_password(self.0, password)
    }
    fn backup_password(&self) -> Option<String> {
        plenty_shell::secret::backup_password(self.0)
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn device_name(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn code_from(&self, package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        let answer = plenty_shell::family::ask(self.0, package, "code", None, None);
        plenty_sync::family::code_from(answer.as_ref())
    }
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        sync_keep(self.0)
    }
    fn other_sync(
        &self,
        listen_ms: i64,
        manual: bool,
        then: Box<dyn FnOnce(plenty_sync::phone::runner::Ran) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(other_sync_here(p, listen_ms, manual)));
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: Arc<AtomicBool>,
        then: Box<dyn FnOnce(Result<String, plenty_sync::phone::runner::PairProblem>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(PairProblem::NoWifi));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let r = match scanned {
                Some(text) => pair_scan(
                    &keep,
                    recorder_logic::devices::APP,
                    &name,
                    &wifi,
                    &text,
                    &ask,
                    &now,
                ),
                None => pair_show(
                    &keep,
                    recorder_logic::devices::APP,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            then(r);
        });
    }
    fn pair_offers(
        &self,
        mine: Vec<String>,
        then: Box<dyn FnOnce(Vec<plenty_sync::family::PairOffer>) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_offers(p, &mine)));
    }
    fn pair_used_by(&self, id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_used_by(p, &id)));
    }
    fn unpair_everywhere(&self, id: String) {
        let p = self.0;
        std::thread::spawn(move || plenty_shell::family::unpair_everywhere(p, &id));
    }
    fn stop_folder(&self) {
        if let Some(keep) = sync_keep(self.0) {
            let tree = keep.status().folder;
            let folder = tree
                .as_deref()
                .map(|t| plenty_shell::files::TreeFolder::new(self.0, t));
            plenty_sync::phone::runner::stop_folder(
                &keep,
                recorder_logic::devices::APP,
                folder
                    .as_ref()
                    .map(|f| f as &dyn plenty_sync::phone::folder::Folder),
            );
        }
    }
    fn app_label(&self, package: &str) -> Option<String> {
        plenty_shell::family::app_label(self.0, package)
    }
    fn keep_screen_on(&self, on: bool) {
        let _ = plenty_shell::screen::keep_on(self.0, on);
    }
    fn open_map(&self, place: &str) -> bool {
        plenty_shell::files::open_link(self.0, &format!("geo:{place}?q={place}")).is_ok()
    }
    fn cache(&self) -> Option<PathBuf> {
        self.0.cache()
    }
    fn can_transcribe(&self) -> bool {
        let cpu = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        recorder_logic::models::phone_can_transcribe(std::env::consts::ARCH, &cpu)
    }
    fn backup_into(&self, tree: &str, from: &Path, local: &str, keep: usize) -> Result<(), String> {
        backup_into(self.0, tree, from, local, keep)
    }
}

fn backup_into(
    p: &ShellPhone,
    tree: &str,
    from: &Path,
    local: &str,
    keep: usize,
) -> Result<(), String> {
    use plenty_sync::phone::folder::Folder;
    let folder = plenty_shell::files::TreeFolder::new(p, tree);
    let password = plenty_shell::secret::backup_password(p);
    let mut name = plenty_backup::schedule::name_for(crate::APP, "backup.zip", local);
    if password.is_some() {
        name.push_str(plenty_backup::schedule::LOCKED);
    }
    let mut input = std::fs::File::open(from).map_err(|_| w("plenty_move_failed"))?;
    let mut out = folder
        .write(None, &name)
        .map_err(|_| w("plenty_move_failed"))?;
    match password {
        Some(pw) => {
            plenty_backup::schedule::lock(&pw, &mut input, &mut out).map_err(|e| e.to_string())?
        }
        None => {
            std::io::copy(&mut input, &mut out).map_err(|_| w("plenty_move_failed"))?;
        }
    }
    let _ = out.flush();
    drop(out);
    if let Ok(names) = folder.list(None) {
        let names: Vec<String> = names.into_iter().map(|f| f.name).collect();
        for old in plenty_backup::schedule::to_remove(&names, crate::APP, keep) {
            let _ = folder.remove(None, &old);
        }
    }
    Ok(())
}

use std::io::Write as _;

/// Other ways to sync's place (0.20.3's `<no-backup>/plenty_sync`), made once.
fn sync_keep(p: &ShellPhone) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: OnceLock<Arc<plenty_sync::phone::keep::Keep>> = OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    if !keep.has_status() {
        let xml = p
            .files()
            .and_then(|f| {
                f.parent()
                    .map(|d| d.join("shared_prefs/plenty_connect_othersync.xml"))
            })
            .and_then(|f| std::fs::read_to_string(f).ok());
        let prefs: serde_json::Map<String, serde_json::Value> = xml
            .and_then(|x| plenty_store::takeover::read_prefs(&x).ok())
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
            .unwrap_or_default();
        keep.take_over(&prefs);
    }
    Some(KEEP.get_or_init(|| Arc::new(keep)).clone())
}

fn other_sync_here(
    p: &'static ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
        return plenty_sync::phone::runner::Ran::default();
    };
    let rec = kept::rec(p.files().as_deref(), now());
    let open = |tree: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder + '_>> {
        Some(Box::new(plenty_shell::files::TreeFolder::new(p, tree)))
    };
    let password = || plenty_shell::secret::backup_password(p);
    let name = plenty_shell::phone::device_name(p);
    let (ran, changed, deleted) = recorder_logic::devices::run(
        &rec,
        now(),
        &random_id,
        &keep,
        &wifi,
        &open,
        &password,
        &name,
        listen_ms,
        manual,
    );
    if !deleted.is_empty() {
        let files = lock(&rec).files.clone();
        for id in &deleted {
            audio::stop_transcribing(&files, id);
        }
    }
    if changed {
        if client(p).is_some_and(|c| c.is_joined()) {
            crate::AppPhone::run_job(&Android(p), jobs::SYNC, true);
        }
        kept::refresh_ui();
    }
    ran
}

/// The background jobs: a sync (Plenty Connect, then your other devices and the folder), a backup when one is due,
/// drawing the widgets.
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    use crate::AppPhone;
    let Some(p) = stat(p) else { return false };
    let rec = kept::rec(p.files().as_deref(), now());
    let us = kept::ui(p.files().as_deref());
    let phone = Android(p);
    if job == jobs::WIDGETS {
        Sound::widgets(&phone);
        return true;
    }
    if job.starts_with(jobs::SYNC) {
        if let Some(c) = client(p).filter(|c| c.is_joined()) {
            kept::sync(&audio::LogicPhone(&phone), &c, &rec, &us);
        }
        if sync_keep(p).is_some_and(|keep| keep.is_set_up(now())) {
            other_sync_here(p, plenty_sync::phone::runner::QUICK_MS, false);
        }
        if crate::backup_due(&us, now()) {
            let _ = crate::back_up(&phone, &rec, &us);
        }
        Sound::widgets(&phone);
        kept::refresh_ui();
    } else if job.starts_with(jobs::BACKUP) {
        if crate::backup_due(&us, now()) {
            let _ = crate::back_up(&phone, &rec, &us);
        }
    } else if job == jobs::OTHER {
        other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
        if let Some(keep) = sync_keep(p) {
            if keep.is_set_up(now()) {
                let minutes = lock(&us).own.sync_minutes;
                let ms = plenty_sync::phone::runner::delay_to_slot(now(), minutes.max(15));
                phone.run_later(jobs::OTHER, ms / 1000);
            }
        }
        kept::refresh_ui();
    }
    true
}

/// The recording's buttons (Pause or Carry on, Mark, Save) and Transcribing's Stop, without opening the app.
fn notification_hook(action: &str, _note: i32, p: &ShellPhone) {
    let Some(p) = stat(p) else { return };
    let rec = kept::rec(p.files().as_deref(), now());
    audio::button(&Android(p), &rec, action);
}

/// Android's events: a call, the microphone taken, the app closing mid-recording, headphones unplugged.
fn on_audio_event(p: &'static ShellPhone, e: plenty_shell::audio::Event) {
    use plenty_shell::audio::Event;
    let rec = kept::rec(p.files().as_deref(), now());
    let phone = Android(p);
    let word = match e {
        Event::Call => "call",
        Event::CallOver => "call-over",
        Event::MicTaken => "mic-taken",
        Event::MicFree => "mic-free",
        Event::Closing => "closing",
        Event::MicFailed | Event::NoForeground => "mic-failed",
        Event::FocusLost | Event::Noisy => {
            let s: Arc<dyn Sound> = Arc::new(phone);
            audio::pause_playing(&s);
            kept::refresh_ui();
            return;
        }
        Event::FocusBack => return,
    };
    audio::event(&phone, &rec, word);
}

/// The three widgets: Quick record, Record (the time while recording), Recent recordings.
fn widget_hook(
    widget: i32,
    tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    let p = stat(p)?;
    use plenty_shell::widget::{Backdrop, WidgetRow, WidgetView};
    let phone = Android(p);
    let rec = kept::rec(p.files().as_deref(), now());
    let us = kept::ui(p.files().as_deref());
    if let Some(key) = tap {
        match key {
            "pause" => audio::pause(&phone, &rec, recorder_logic::session::Paused::ByYou),
            "resume" => audio::resume(&phone, &rec),
            "save" => {
                audio::save(&phone, &rec, "");
            }
            _ => {}
        }
        kept::refresh_ui();
    }
    let style = lock(&us).shared.choices.widget_style;
    let backdrop = match style {
        1 => Backdrop::Light,
        2 => Backdrop::Dark,
        _ => Backdrop::App(crate::BAR),
    };
    let (bg, fg) = (backdrop.background(), backdrop.text());
    let v = audio::live();
    let time = plenty_ui::waveform::clock(u64::try_from(v.ms).unwrap_or(0));
    let provider = plenty_shell::widget::provider_of(p, widget).unwrap_or_default();
    let view = if provider == W_QUICK {
        let mut wv = WidgetView::new("rec_widget_quick")
            .background("root", bg)
            .open("button", crate::QUICK_PLACE);
        if v.on {
            wv = wv
                .shown("dot", true)
                .live_clock("time", v.since, v.paused.is_none())
                .shown("time", true)
                .tap("button", "save")
                .spoken(
                    "button",
                    &crate::fill("rec_widget_recording_spoken", &[&time]),
                );
        } else {
            wv = wv
                .shown("dot", false)
                .shown("time", false)
                .spoken("button", &w("rec_quick_record"));
        }
        wv
    } else if provider == W_RECORD {
        let mut wv = WidgetView::new("rec_widget_record")
            .background("root", bg)
            .text_colour("title", fg)
            .text_colour("line", fg);
        if v.on {
            wv = wv
                .text(
                    "title",
                    &w(if v.paused.is_some() {
                        "rec_widget_paused"
                    } else {
                        "rec_recording"
                    }),
                )
                .live_clock("time", v.since, v.paused.is_none())
                .shown("time", true)
                .shown("line", false)
                .shown("ready", false)
                .shown("live", true)
                .text(
                    "pause",
                    &w(if v.paused.is_some() {
                        "rec_carry_on"
                    } else {
                        "rec_pause"
                    }),
                )
                .tap(
                    "pause",
                    if v.paused.is_some() {
                        "resume"
                    } else {
                        "pause"
                    },
                )
                .text("save", &w("rec_save"))
                .tap("save", "save")
                .open("time", crate::RECORDING_PLACE);
        } else {
            let last = lock(&rec)
                .lib
                .all()
                .first()
                .map(|r| (r.name.clone(), recorder::recording::duration(r.seconds)));
            wv = wv
                .text("title", &w("rec_widget_record"))
                .text(
                    "line",
                    &last
                        .map(|(n, d)| crate::fill("rec_widget_last", &[&n, &d]))
                        .unwrap_or_default(),
                )
                .shown("time", false)
                .shown("line", true)
                .shown("ready", true)
                .shown("live", false)
                .open("ready", crate::QUICK_PLACE)
                .open("title", "")
                .spoken("ready", &w("rec_quick_record"));
        }
        wv
    } else {
        let tz = crate::zone();
        let now_ms = now();
        let rows: Vec<WidgetRow> = lock(&rec)
            .lib
            .all()
            .iter()
            .take(12)
            .map(|r| {
                WidgetRow::new()
                    .text("name", &r.name)
                    .text(
                        "line",
                        &recorder::list::card_line(
                            r,
                            now_ms,
                            &tz,
                            plenty_shell::phone::uses_24_hour(p),
                        ),
                    )
                    .text_colour("name", fg)
                    .text_colour("line", fg)
                    .open("play", &format!("{}{}", crate::PLAY_PLACE, r.id))
                    .spoken("play", &crate::fill("rec_play_named", &[&r.name]))
                    .open("name", &format!("{}{}", crate::ONE_PLACE, r.id))
            })
            .collect();
        WidgetView::new("rec_widget_recent")
            .background("root", bg)
            .text("title", &w("rec_recordings"))
            .text_colour("title", fg)
            .open("quick", crate::QUICK_PLACE)
            .spoken("quick", &w("rec_quick_record"))
            .rows("list", "rec_widget_recent_row", rows)
            .empty("list", "empty")
            .text("empty", &w("rec_none"))
    };
    Some(view)
}

/// The family door: other Plenty apps here ask whether it's joined, ask it to sync, for a join code, to join or leave.
struct Door(&'static ShellPhone);

impl plenty_sync::family::Door for Door {
    fn status(&self) -> plenty_sync::family::Status {
        let c = client(self.0);
        let us = kept::ui(self.0.files().as_deref());
        let u = lock(&us);
        plenty_sync::family::Status {
            joined: c.as_ref().is_some_and(|c| c.is_joined()),
            server: c.as_ref().and_then(|c| c.server_id()),
            house: c.as_ref().and_then(|c| c.server_name()),
            person: c.as_ref().and_then(|c| c.person_name()),
            device: c.as_ref().and_then(|c| c.device_name()),
            last_sync: u.own.last_sync,
            problem: u.own.last_problem.clone(),
            can: Vec::new(),
            group: plenty_shell::phone::group(self.0),
        }
    }
    fn can_sync_now(&self) -> bool {
        true
    }
    fn sync(&self, _resync: bool) {
        crate::AppPhone::run_job(&Android(self.0), jobs::SYNC, true);
    }
    fn code(&self, app: &str) -> Result<Option<String>, String> {
        let c = client(self.0).ok_or_else(|| "not joined".to_string())?;
        let codes = c.join_codes(&[app]).map_err(|e| e.message)?;
        Ok(codes.into_iter().find(|(a, _)| a == app).map(|(_, l)| l))
    }
    fn join(
        &self,
        link: &plenty_sync::link::JoinLink,
        device: &str,
        interval: Option<i32>,
    ) -> Result<(), String> {
        let c = client(self.0).ok_or_else(|| "no client".to_string())?;
        let name = if device.is_empty() {
            plenty_shell::phone::device_name(self.0)
        } else {
            device.to_string()
        };
        c.join(link, &name, None).map_err(|e| e.message)?;
        if let Some(m) = interval {
            self.interval(m);
        }
        crate::AppPhone::run_job(&Android(self.0), jobs::SYNC, true);
        Ok(())
    }
    fn leave(&self) {
        if let Some(c) = client(self.0) {
            let _ = c.leave(false);
        }
        let rec = kept::rec(self.0.files().as_deref(), now());
        recorder_logic::connect::left(&mut lock(&rec), now());
        kept::refresh_ui();
    }
    fn pairings(&self) -> Vec<plenty_sync::family::Pairing> {
        sync_keep(self.0)
            .map(|k| plenty_sync::phone::runner::pairings(&k, now()))
            .unwrap_or_default()
    }
    fn unpair(&self, id: &str) -> bool {
        sync_keep(self.0)
            .and_then(|k| k.remove_pair(id, true, now()))
            .is_some()
    }
    fn interval(&self, minutes: i32) {
        let us = kept::ui(self.0.files().as_deref());
        let mut u = lock(&us);
        u.own.sync_minutes = i64::from(minutes);
        u.save();
        crate::AppPhone::every(&Android(self.0), jobs::SYNC, i64::from(minutes));
    }
}

fn opened_place(phone: &ShellPhone) -> Option<String> {
    plenty_shell::widget::opened_at(phone, &[])
        .or_else(|| {
            plenty_shell::widget::opened_link(phone, "plentyconnect")
                .map(|l| format!("{}{l}", crate::JOIN_PLACE))
        })
        .or_else(|| {
            (plenty_shell::widget::opened_action(phone).as_deref()
                == Some(plenty_shell::widget::SETTINGS_ACTION))
            .then(|| crate::SETTINGS_PLACE.to_string())
        })
}

fn door_hook(p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    Some(Box::new(Door(stat(p)?)))
}

static SCREEN_PHONE: OnceLock<&'static ShellPhone> = OnceLock::new();
static HOOK_PHONE: OnceLock<ShellPhone> = OnceLock::new();

/// The phone for the whole process: the screen's when the app is open, else one made once from a hook's.
fn stat(p: &ShellPhone) -> Option<&'static ShellPhone> {
    if let Some(s) = SCREEN_PHONE.get() {
        return Some(*s);
    }
    if let Some(h) = HOOK_PHONE.get() {
        return Some(h);
    }
    let made = p.without_screen().ok()?;
    Some(HOOK_PHONE.get_or_init(|| made))
}

static EVENTS_SET: Mutex<bool> = Mutex::new(false);

fn listen(p: &'static ShellPhone) {
    let mut set = lock(&EVENTS_SET);
    if !*set {
        plenty_shell::audio::on_event(move |e| on_audio_event(p, e));
        *set = true;
    }
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    let listened = slint::android::init_with_event_listener(app, |e| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        match e {
            PollEvent::Main(MainEvent::Stop) => crate::lifecycle(false),
            PollEvent::Main(MainEvent::Start) | PollEvent::Main(MainEvent::Resume { .. }) => {
                crate::lifecycle(true)
            }
            _ => {}
        }
    });
    if listened.is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    let _ = SCREEN_PHONE.set(phone);
    channels(phone);
    listen(phone);
    let files = phone.files();
    let opened = opened_place(phone);
    if let Ok(w) = RecorderWindow::new() {
        crate::run(&w, files, Rc::new(Android(phone)), opened);
        let _ = slint::ComponentHandle::run(&w);
    }
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    widget: widget_hook,
}
