//! What's kept, once for the whole process: the screens, the recording, the player, transcription's worker, the
//! widgets, the notification's buttons and the background jobs all share one copy of the recordings ([`Rec`]) and of
//! the app's own state ([`UiState`]: the shared look and Plenty Core's settings, App lock, this phone's own notes),
//! each behind a lock, so a change in one is never lost to another. A hook that changes something asks the open
//! screen (if any) to show it again.

use std::cell::RefCell;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use plenty_sync::Client;
use plenty_ui::lock::Lock;
use plenty_ui::shared::Shared;
use recorder::json::{self, Obj};
use recorder_logic::connect::{self, Problem, Server};
use recorder_logic::state::Rec;
use serde_json::{json, Value};

static REC: OnceLock<Arc<Mutex<Rec>>> = OnceLock::new();
static UI: OnceLock<Arc<Mutex<UiState>>> = OnceLock::new();

/// This phone's own notes (never in a settings file or a backup).
#[derive(Debug, Clone, PartialEq)]
pub struct Own {
    /// How often to sync in the background (minutes).
    pub sync_minutes: i64,
    /// When the last Plenty Connect round finished (ms).
    pub last_sync: i64,
    /// Its problem, in words.
    pub last_problem: Option<String>,
    /// What this app sends: recordings.
    pub send_recordings: bool,
    /// What this app sends: its settings.
    pub send_settings: bool,
    /// Backups: OFF, DAILY or WEEKLY.
    pub backup_every: String,
    /// The backup folder (a tree address).
    pub backup_folder: Option<String>,
    /// A locked copy on Plenty Connect too.
    pub backup_to_connect: bool,
    /// When the last backup was made (ms).
    pub backup_last: i64,
    /// The last backup's problem.
    pub backup_problem: Option<String>,
    /// How many backups stay.
    pub backup_keep: Option<usize>,
}

impl Default for Own {
    fn default() -> Self {
        Own {
            sync_minutes: 60,
            last_sync: 0,
            last_problem: None,
            send_recordings: true,
            send_settings: true,
            backup_every: "DAILY".into(),
            backup_folder: None,
            backup_to_connect: false,
            backup_last: 0,
            backup_problem: None,
            backup_keep: None,
        }
    }
}

/// The app's own state beside the recordings.
#[derive(Debug, Clone, Default)]
pub struct UiState {
    /// Plenty Core's shared settings (look, accessibility, region, screenshots, the bin's switch).
    pub shared: Shared,
    /// App lock.
    pub lock: Lock,
    /// This phone's own.
    pub own: Own,
    /// First open is done.
    pub welcomed: bool,
    /// The bin has been explained (the first delete).
    pub told_bin: bool,
    path: PathBuf,
}

/// The state's file, beside the store.
pub const UI_FILE: &str = "recorder-ui.json";

impl UiState {
    fn open(dir: &Path) -> UiState {
        let path = dir.join(UI_FILE);
        let o: Obj = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| json::object(&t))
            .unwrap_or_default();
        let ph = o
            .get("phone")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let d = Own::default();
        let text_or_none = |k: &str| Some(json::text(&ph, k)).filter(|t| !t.is_empty());
        UiState {
            shared: o
                .get("Prefs")
                .and_then(Value::as_object)
                .map(Shared::from_prefs)
                .unwrap_or_default(),
            lock: o
                .get("lock")
                .and_then(Value::as_object)
                .map(Lock::from_prefs)
                .unwrap_or_default(),
            own: Own {
                sync_minutes: json::long_or(&ph, "sync_minutes", d.sync_minutes),
                last_sync: json::long_or(&ph, "last_sync", 0),
                last_problem: text_or_none("last_problem"),
                send_recordings: ph
                    .get("send_recordings")
                    .and_then(Value::as_bool)
                    .unwrap_or(true),
                send_settings: ph
                    .get("send_settings")
                    .and_then(Value::as_bool)
                    .unwrap_or(true),
                backup_every: json::text_or(&ph, "backup_every", &d.backup_every),
                backup_folder: text_or_none("backup_folder"),
                backup_to_connect: json::flag(&ph, "backup_to_connect"),
                backup_last: json::long_or(&ph, "backup_last", 0),
                backup_problem: text_or_none("backup_problem"),
                backup_keep: ph
                    .get("backup_keep")
                    .and_then(Value::as_u64)
                    .and_then(|n| usize::try_from(n).ok()),
            },
            welcomed: json::flag(&o, "welcomed"),
            told_bin: json::flag(&o, "told_bin"),
            path,
        }
    }

    /// Keeps it.
    pub fn save(&self) {
        let o = &self.own;
        let v = json!({
            "Prefs": Value::Object(self.shared.to_prefs()),
            "lock": Value::Object(self.lock.to_prefs()),
            "phone": {
                "sync_minutes": o.sync_minutes,
                "last_sync": o.last_sync,
                "last_problem": o.last_problem.clone().unwrap_or_default(),
                "send_recordings": o.send_recordings,
                "send_settings": o.send_settings,
                "backup_every": o.backup_every,
                "backup_folder": o.backup_folder.clone().unwrap_or_default(),
                "backup_to_connect": o.backup_to_connect,
                "backup_last": o.backup_last,
                "backup_problem": o.backup_problem.clone().unwrap_or_default(),
                "backup_keep": o.backup_keep,
            },
            "welcomed": self.welcomed,
            "told_bin": self.told_bin,
        });
        if self.path.as_os_str().is_empty() {
            return;
        }
        let tmp = self.path.with_extension("json.tmp");
        if std::fs::write(&tmp, v.to_string()).is_ok() {
            let _ = std::fs::rename(tmp, &self.path);
        }
    }
}

/// The app's `files` folder (a folder in the computer's temporary folder for tests).
pub fn files_of(files: Option<&Path>) -> PathBuf {
    match files {
        Some(f) => f.to_path_buf(),
        None => std::env::temp_dir().join("plenty-voice-recorder-computer"),
    }
}

/// The recordings, opened once (0.20.3's folder taken over the first time).
pub fn rec(files: Option<&Path>, now: i64) -> Arc<Mutex<Rec>> {
    REC.get_or_init(|| {
        let files = files_of(files);
        let _ = std::fs::create_dir_all(&files);
        let store_dir = files.join(recorder_logic::state::STORE_DIR);
        let _ = std::fs::create_dir_all(&store_dir);
        let report = files.parent().and_then(|app_dir| {
            let kept = recorder_logic::kept::Kept::open(&store_dir).ok()?;
            recorder_logic::takeover::run(app_dir, &kept, &store_dir, now)
                .ok()
                .flatten()
        });
        let mut r = match Rec::open(&files) {
            Ok(r) => r,
            Err(_) => match Rec::open(&files.join("spare")) {
                Ok(r) => r,
                Err(_) => std::process::abort(),
            },
        };
        if let Some(rep) = report {
            r.bin.take_over(rep.bin);
            let _ = r.bin.save();
            // the shared look, region, screenshots and App lock, and where the pull got to, as 0.20.3 kept them
            let left = files.parent().map(|d| {
                plenty_store::takeover::read_left(
                    d,
                    &[plenty_store::takeover::MAIN_PREFS, "plenty_connect_pull"],
                )
            });
            let plain = |name: &str| -> Obj {
                left.as_ref()
                    .and_then(|l| l.prefs.get(name))
                    .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
                    .unwrap_or_default()
            };
            let since = json::long_or(&plain("plenty_connect_pull"), recorder::sync::PULL_NAME, 0);
            connect::taken_over(&r, rep.pulled_from_start, since);
            let main = plain(plenty_store::takeover::MAIN_PREFS);
            if !main.is_empty() {
                let mut u = UiState::open(&store_dir);
                u.shared = Shared::from_prefs(&main);
                u.lock = Lock::from_prefs(&main);
                u.welcomed = true;
                u.save();
            } else if rep.recordings > 0 {
                let mut u = UiState::open(&store_dir);
                u.welcomed = true;
                u.save();
            }
            if !rep.model_names.is_empty() {
                let mut names = recorder_logic::models::names(&r.store_dir);
                for (id, name) in rep.model_names {
                    names.insert(id, name.into());
                }
                let _ = std::fs::write(
                    r.store_dir.join(recorder_logic::models::NAMES),
                    Value::Object(names).to_string(),
                );
            }
        }
        Arc::new(Mutex::new(r))
    })
    .clone()
}

/// The app's own state, opened once.
pub fn ui(files: Option<&Path>) -> Arc<Mutex<UiState>> {
    UI.get_or_init(|| {
        let dir = files_of(files).join(recorder_logic::state::STORE_DIR);
        let _ = std::fs::create_dir_all(&dir);
        let u = UiState::open(&dir);
        privacy_start(&dir, &u.shared);
        Arc::new(Mutex::new(u))
    })
    .clone()
}

static SENT: OnceLock<PathBuf> = OnceLock::new();

/// The privacy round's Going online pieces, set once the switches are read (and again whenever one changes):
/// offline mode and the proxy for outside fetches (the speech models), and every outside address reached noted for
/// What this app sent (`sent.json` beside the store; nothing personal, only hosts and times).
fn privacy_start(dir: &Path, shared: &Shared) {
    let path = dir.join("sent.json");
    let _ = SENT.set(path.clone());
    privacy_changed(shared);
    plenty_sync::outside::set_recorder(Some(Box::new(move |address: &str| {
        let _ = plenty_privacy::sent::record_in(&path, address, crate::now_ms());
    })));
}

/// Offline mode and the proxy as the switches now say.
pub fn privacy_changed(shared: &Shared) {
    let _ = plenty_sync::outside::set(shared.offline, &shared.proxy);
}

/// What this app sent, the most recent first (for Privacy and security).
pub fn sent_lines() -> Vec<plenty_ui::privacy::SentLine> {
    let Some(path) = SENT.get() else {
        return Vec::new();
    };
    let mut log = plenty_privacy::sent::SentLog::load(path);
    log.forget_old(crate::now_ms());
    log.summary()
        .into_iter()
        .map(|s| plenty_ui::privacy::SentLine {
            host: s.host,
            times: s.times,
            last: s.last,
        })
        .collect()
}

/// Clears What this app sent.
pub fn clear_sent() {
    if let Some(path) = SENT.get() {
        let mut log = plenty_privacy::sent::SentLog::load(path);
        log.clear();
        let _ = log.save(path);
    }
}

/// Takes a lock, even after a panic elsewhere.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

thread_local! {
    static HOOKED: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

/// What the open screen does when a hook changed something.
pub fn on_hooked(f: Box<dyn Fn()>) {
    HOOKED.with(|h| *h.borrow_mut() = Some(f));
}

/// Asks the open screen (if any) to show what's kept again.
pub fn refresh_ui() {
    let _ = slint::invoke_from_event_loop(|| {
        HOOKED.with(|h| {
            if let Some(f) = h.borrow().as_ref() {
                f();
            }
        });
    });
}

/// Plenty Core's client as a round's server: files go up and down through the encrypted link, in pieces.
pub struct ClientServer<'a>(pub &'a Client);

fn problem(e: plenty_sync::SyncError) -> Problem {
    Problem::new(&e.code, &e.message)
}

impl Server for ClientServer<'_> {
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, Problem> {
        self.0.call(method, path, body).map_err(problem)
    }
    fn upload_file(&self, path: &Path, size: u64, mime: &str) -> Result<String, Problem> {
        let p = path.to_path_buf();
        let open = move || -> std::io::Result<Box<dyn Read + Send>> {
            Ok(Box::new(std::fs::File::open(&p)?))
        };
        self.0
            .upload_file(&open, size, mime, &mut |_, _| {})
            .map_err(problem)
    }
    fn download_file(&self, hash: &str, to: &Path) -> Result<u64, Problem> {
        let mut f = std::fs::File::create(to)
            .map_err(|_| Problem::new("file", &recorder::words::w("rec_cant_fetch")))?;
        self.0
            .download_file(hash, &mut f, &mut |_, _| {})
            .map_err(problem)
    }
    fn person(&self) -> Option<String> {
        self.0.person_id()
    }
}

struct SettingsCopy(Arc<Mutex<Rec>>);

impl plenty_sync::settings_copy::SettingsFile for SettingsCopy {
    fn settings_json(&self) -> Value {
        Value::Object(recorder::settings::for_file(&lock(&self.0).settings))
    }
    fn take_copy(&self, settings: &Value) {
        let mut r = lock(&self.0);
        if let Some(o) = settings.as_object() {
            r.settings = recorder::settings::merged(&r.settings, o, true);
            let _ = r.save_settings();
        }
    }
}

/// One Plenty Connect round (then the settings' copy), noted for the Plenty Connect page. Gives back its problem.
pub fn sync(
    phone: &dyn recorder_logic::Phone,
    client: &Client,
    rec: &Arc<Mutex<Rec>>,
    ui: &Arc<Mutex<UiState>>,
) -> Option<String> {
    if !client.is_joined() {
        return None;
    }
    let (send, settings) = {
        let u = lock(ui);
        (u.own.send_recordings, u.own.send_settings)
    };
    let result = if send {
        let mut r = lock(rec);
        connect::round(&mut r, phone, &ClientServer(client))
    } else {
        Ok(None)
    };
    if result.is_ok() && settings {
        let _ = client.settings_copy(&SettingsCopy(rec.clone()));
    }
    let problem = match result {
        Ok(p) => p,
        Err(p) => Some(p.words),
    };
    let mut u = lock(ui);
    u.own.last_problem = problem.clone();
    u.own.last_sync = phone.now_ms();
    u.save();
    problem
}
