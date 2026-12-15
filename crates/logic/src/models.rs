//! Transcription models on this phone (0.20.3's `Models`): FUTO's three downloaded with one tap (https to
//! keyboard.futo.org only, following FUTO's redirect to its file server, carrying on with Range where a download
//! stopped, and checked against the pinned size and SHA-256 before use), models imported from a file (whisper.cpp's
//! `lmgg` check), deleting one, and which one transcription uses. Files stay where 0.20.3 kept them:
//! `files/models/english-74.bin`, `files/models/imported-<ms>.bin`.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use plenty_sync::http::Http;
use plenty_transcribe::model::{DownloadError, Pinned};
use plenty_transcribe::runner::ModelChoice;
use recorder::json::Obj;
use recorder::models::{self as rules, Known, Model, DIR, MAX_IMPORT};
use recorder::words::{fill, w};

/// The imported models' names (0.20.3's `plenty_recorder_models`), kept beside the store.
pub const NAMES: &str = "recorder-models.json";

/// The models folder.
pub fn dir(files: &Path) -> PathBuf {
    files.join(DIR)
}

/// What a known model downloads as.
pub fn pinned(k: &Known) -> Pinned<'static> {
    let k = rules::known(k.id).unwrap_or(rules::KNOWN[1]);
    Pinned {
        url: k.url,
        bytes: k.bytes,
        sha256: k.sha256,
    }
}

/// The imported models' names, by id.
pub fn names(store_dir: &Path) -> Obj {
    std::fs::read_to_string(store_dir.join(NAMES))
        .ok()
        .and_then(|t| recorder::json::object(&t))
        .unwrap_or_default()
}

fn save_names(store_dir: &Path, names: &Obj) -> std::io::Result<()> {
    std::fs::write(
        store_dir.join(NAMES),
        serde_json::Value::Object(names.clone()).to_string(),
    )
}

/// The models on this phone (FUTO's of the right size, then imported ones).
pub fn installed(files: &Path, store_dir: &Path) -> Vec<Model> {
    let listing: Vec<(String, u64)> = std::fs::read_dir(dir(files))
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let len = e.metadata().ok()?.len();
                    Some((e.file_name().to_string_lossy().into_owned(), len))
                })
                .collect()
        })
        .unwrap_or_default();
    let names = names(store_dir);
    rules::installed(&listing, &|id| {
        names.get(id).and_then(|v| v.as_str()).map(str::to_string)
    })
}

/// The model transcription uses now (the one picked, else English-74, else the first), if any.
pub fn choice(files: &Path, store_dir: &Path, settings: &Obj) -> Option<ModelChoice> {
    let all = installed(files, store_dir);
    let picked = recorder::json::text(settings, "model");
    let m = rules::current(&all, &picked)?;
    Some(ModelChoice {
        file: dir(files).join(&m.file),
        quick: m.quick(),
    })
}

/// A download's end in words ("" for done).
pub fn download_words(r: &Result<(), DownloadError>, name: &str) -> String {
    match r {
        Ok(()) => fill("rec_model_ready", &[name]),
        Err(DownloadError::Stopped) => w("rec_model_stopped"),
        Err(DownloadError::Failed) => w("rec_model_failed"),
        Err(DownloadError::Damaged) => w("rec_model_damaged"),
        Err(DownloadError::Disk) => fill("rec_model_no_room", &[&megabytes(0)]),
    }
}

/// "82 MB".
pub fn megabytes(bytes: u64) -> String {
    format!("{} MB", (bytes + 500_000) / 1_000_000)
}

/// Downloads one of FUTO's models into place (`files/models/<id>.bin`, through `<id>.bin.part` kept between tries).
/// `free` is the room left on the phone; the model and some spare must fit.
pub fn download(
    http: &dyn Http,
    files: &Path,
    id: &str,
    free: u64,
    stop: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<(), String> {
    let k = rules::known(id).ok_or_else(|| w("rec_model_failed"))?;
    let d = dir(files);
    std::fs::create_dir_all(&d).map_err(|_| fill("rec_model_no_room", &[&megabytes(k.bytes)]))?;
    let dest = d.join(format!("{}.bin", k.id));
    let part = d.join(format!("{}.bin.part", k.id));
    let have = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if free < (k.bytes - have.min(k.bytes)) + rules::SPARE_ROOM {
        return Err(fill("rec_model_no_room", &[&megabytes(k.bytes)]));
    }
    let total = k.bytes;
    let r = plenty_transcribe::model::download(
        http,
        &pinned(&k),
        &part,
        &dest,
        stop,
        &mut |n| progress(n, total),
        &std::thread::sleep as &dyn Fn(Duration),
    );
    match r {
        Ok(()) => Ok(()),
        Err(DownloadError::Disk) => Err(fill("rec_model_no_room", &[&megabytes(k.bytes)])),
        e => Err(download_words(&e, k.name)),
    }
}

/// Imports a model from a file the person picked: checked as whisper.cpp's (the first bytes `lmgg`), at most 3 GB;
/// one of FUTO's (by size and SHA-256) goes in under its own name. Returns the new model's id.
pub fn import(
    files: &Path,
    store_dir: &Path,
    from: &mut dyn Read,
    display: &str,
    now: i64,
) -> Result<String, String> {
    let d = dir(files);
    std::fs::create_dir_all(&d).map_err(|_| w("rec_model_cant_read"))?;
    let id = rules::imported_id(now);
    let tmp = d.join(format!("{id}.bin.importing"));
    let result = (|| -> Result<(u64, String), String> {
        let mut out = std::fs::File::create(&tmp).map_err(|_| w("rec_model_cant_read"))?;
        let mut head = [0u8; 4];
        let mut got = 0;
        while got < 4 {
            let n = from
                .read(head.get_mut(got..).unwrap_or(&mut []))
                .map_err(|_| w("rec_model_cant_read"))?;
            if n == 0 {
                break;
            }
            got += n;
        }
        if !rules::looks_like_model(&head) {
            return Err(w("rec_model_not_model"));
        }
        out.write_all(&head).map_err(|_| w("rec_model_cant_read"))?;
        let mut total = 4u64;
        let mut buf = vec![0u8; 256 * 1024];
        loop {
            let n = from.read(&mut buf).map_err(|_| w("rec_model_cant_read"))?;
            if n == 0 {
                break;
            }
            total += n as u64;
            if total > MAX_IMPORT {
                return Err(w("rec_model_not_model"));
            }
            out.write_all(buf.get(..n).unwrap_or(&[]))
                .map_err(|_| fill("rec_model_no_room", &[&megabytes(total)]))?;
        }
        out.flush().map_err(|_| w("rec_model_cant_read"))?;
        let sha =
            plenty_transcribe::model::sha256_hex(&tmp).map_err(|_| w("rec_model_cant_read"))?;
        Ok((total, sha))
    })();
    let (bytes, sha) = match result {
        Ok(x) => x,
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
    };
    if let Some(k) = rules::same_as_known(bytes, &sha) {
        std::fs::rename(&tmp, d.join(format!("{}.bin", k.id)))
            .map_err(|_| w("rec_model_cant_read"))?;
        return Ok(k.id.to_string());
    }
    std::fs::rename(&tmp, d.join(format!("{id}.bin"))).map_err(|_| w("rec_model_cant_read"))?;
    let mut n = names(store_dir);
    n.insert(id.clone(), rules::imported_name(display).into());
    let _ = save_names(store_dir, &n);
    Ok(id)
}

/// Deletes a model from this phone (and a half-finished download of it). Gives back the bytes freed.
pub fn delete(files: &Path, store_dir: &Path, id: &str) -> u64 {
    let d = dir(files);
    let mut freed = 0;
    for name in [format!("{id}.bin"), format!("{id}.bin.part")] {
        if !recorder::recording::safe_file_name(&name) {
            continue;
        }
        let p = d.join(&name);
        freed += std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        let _ = std::fs::remove_file(p);
    }
    let mut n = names(store_dir);
    if n.remove(id).is_some() {
        let _ = save_names(store_dir, &n);
    }
    freed
}

/// How far a download that stopped got (bytes), for "Downloading… 40%" after a restart.
pub fn partial(files: &Path, id: &str) -> u64 {
    std::fs::metadata(dir(files).join(format!("{id}.bin.part")))
        .map(|m| m.len())
        .unwrap_or(0)
}

/// Whether this phone's processor can run the transcription build (arm64 phones need ARMv8.2's dot product and
/// half-precision maths: the oldest 64-bit phones, Cortex-A53 only, can't; 32-bit phones need NEON, which whisper.cpp
/// is built with there, as 0.20.3 was). `cpuinfo` is `/proc/cpuinfo`'s text and
/// `arch` the app's processor (`aarch64`, `arm`, `x86_64`).
pub fn phone_can_transcribe(arch: &str, cpuinfo: &str) -> bool {
    let needs: &[&str] = match arch {
        "aarch64" => &["asimddp", "asimdhp"],
        "arm" => &["neon"],
        _ => return true,
    };
    cpuinfo
        .lines()
        .filter(|l| l.trim_start().starts_with("Features"))
        .any(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            needs.iter().all(|n| f.contains(n))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_check_the_file_and_name_it() {
        let d = tempfile::tempdir().unwrap();
        let files = d.path();
        let mut bad: &[u8] = b"PK\x03\x04 a zip";
        assert_eq!(
            import(files, files, &mut bad, "x.zip", 1).unwrap_err(),
            w("rec_model_not_model")
        );
        let mut good: &[u8] = b"lmgg and the rest of a model";
        let id = import(
            files,
            files,
            &mut good,
            "ggml-small.en.bin",
            1_765_000_000_000,
        )
        .unwrap();
        assert_eq!(id, "imported-1765000000000");
        let all = installed(files, files);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].name, rules::imported_name("ggml-small.en.bin"));
        let mut s = Obj::new();
        s.insert("model".into(), "nothing-here".into());
        let c = choice(files, files, &s).unwrap();
        assert!(!c.quick);
        assert!(c.file.ends_with("models/imported-1765000000000.bin"));
        assert!(delete(files, files, &id) > 0);
        assert!(installed(files, files).is_empty());
        assert!(choice(files, files, &s).is_none());
    }

    #[test]
    fn the_oldest_arm_phones_are_told() {
        let a53 = "processor\t: 0\nFeatures\t: fp asimd evtstrm aes pmull sha1 sha2 crc32 cpuid\n";
        let pixel = "Features\t: fp asimd evtstrm aes pmull sha1 sha2 crc32 atomics fphp asimdhp cpuid asimdrdm lrcpc dcpop asimddp\n";
        assert!(!phone_can_transcribe("aarch64", a53));
        assert!(phone_can_transcribe("aarch64", pixel));
        let v7 = "Processor\t: ARMv7 Processor rev 4 (v7l)\nFeatures\t: half thumb fastmult vfp edsp neon vfpv3 tls vfpv4 idiva idivt lpae evtstrm\n";
        assert!(
            phone_can_transcribe("arm", v7),
            "32-bit phones with NEON transcribe"
        );
        assert!(!phone_can_transcribe(
            "arm",
            "Features\t: half thumb fastmult vfp edsp vfpv3 tls\n"
        ));
        assert!(phone_can_transcribe("x86_64", ""));
        assert!(!phone_can_transcribe("aarch64", ""));
    }

    #[test]
    fn room_is_checked_before_downloading() {
        struct NoNet;
        impl Http for NoNet {
            fn send(
                &self,
                _r: plenty_sync::http::Request<'_>,
                _sink: Option<&mut dyn Write>,
            ) -> Result<plenty_sync::http::Response, plenty_sync::http::NetError> {
                Err(plenty_sync::http::NetError::Unreachable)
            }
        }
        let d = tempfile::tempdir().unwrap();
        let stop = AtomicBool::new(false);
        let e = download(&NoNet, d.path(), "english-74", 1000, &stop, &mut |_, _| {}).unwrap_err();
        assert_eq!(e, fill("rec_model_no_room", &["82 MB"]));
        assert_eq!(megabytes(43_550_795), "44 MB");
    }
}
