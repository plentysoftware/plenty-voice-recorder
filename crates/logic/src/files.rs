//! Doing the engine's file moves ([`recorder::library::FileJob`]) in the app's `files` folder: the recordings folder
//! and the bin's. A file that's already gone is no problem; one that can't be renamed (across storage) is copied.

use std::fs;
use std::path::{Path, PathBuf};

use recorder::library::{FileJob, BIN_DIR, DIR};
use recorder::recording::safe_file_name;

/// The app's folders for sound.
#[derive(Debug, Clone)]
pub struct Folders {
    /// `files/recordings`.
    pub recordings: PathBuf,
    /// `files/bin-audio`.
    pub bin: PathBuf,
}

impl Folders {
    /// The folders in the app's `files` folder (made if they aren't there).
    pub fn new(files: &Path) -> std::io::Result<Folders> {
        let f = Folders {
            recordings: files.join(DIR),
            bin: files.join(BIN_DIR),
        };
        fs::create_dir_all(&f.recordings)?;
        fs::create_dir_all(&f.bin)?;
        Ok(f)
    }

    /// A recording's file, only ever straight in the recordings folder.
    pub fn sound(&self, name: &str) -> Option<PathBuf> {
        safe_file_name(name).then(|| self.recordings.join(name))
    }

    fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
        if fs::rename(from, to).is_err() {
            fs::copy(from, to)?;
            fs::remove_file(from)?;
        }
        Ok(())
    }

    /// Does the jobs; gives back how many couldn't be done (a missing file isn't counted).
    pub fn apply(&self, jobs: &[FileJob]) -> usize {
        let mut failed = 0;
        for j in jobs {
            let r = match j {
                FileJob::Delete(n) => match self.sound(n) {
                    Some(p) if p.exists() => fs::remove_file(p),
                    _ => Ok(()),
                },
                FileJob::ToBin(n, b) => match (self.sound(n), safe_file_name(b)) {
                    (Some(p), true) if p.exists() => Self::move_file(&p, &self.bin.join(b)),
                    _ => Ok(()),
                },
                FileJob::FromBin(b, n) => match (safe_file_name(b), self.sound(n)) {
                    (true, Some(p)) if self.bin.join(b).exists() => {
                        Self::move_file(&self.bin.join(b), &p)
                    }
                    _ => Ok(()),
                },
            };
            if r.is_err() {
                failed += 1;
            }
        }
        failed
    }

    /// The files in the recordings folder: (name, last changed ms, bytes), for the tidy-up.
    pub fn listing(&self) -> Vec<(String, i64, u64)> {
        let Ok(rd) = fs::read_dir(&self.recordings) else {
            return Vec::new();
        };
        rd.filter_map(|e| e.ok())
            .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
            .filter_map(|e| {
                let m = e.metadata().ok()?;
                let t = m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(0);
                Some((e.file_name().to_string_lossy().to_string(), t, m.len()))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_to_the_bin_and_back() {
        let d = tempfile::tempdir().unwrap();
        let f = Folders::new(d.path()).unwrap();
        fs::write(f.recordings.join("rec-1.m4a"), b"sound").unwrap();
        assert_eq!(
            f.apply(&[FileJob::ToBin("rec-1.m4a".into(), "a.m4a".into())]),
            0
        );
        assert!(f.bin.join("a.m4a").exists() && !f.recordings.join("rec-1.m4a").exists());
        assert_eq!(
            f.apply(&[FileJob::FromBin("a.m4a".into(), "a.m4a".into())]),
            0
        );
        assert_eq!(fs::read(f.recordings.join("a.m4a")).unwrap(), b"sound");
        assert_eq!(
            f.apply(&[
                FileJob::Delete("a.m4a".into()),
                FileJob::Delete("gone.m4a".into()),
                FileJob::Delete("../x".into())
            ]),
            0
        );
        assert!(f.listing().is_empty());
        assert!(f.sound("../../etc/passwd").is_none());
    }
}
