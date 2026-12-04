//! Where assets are kept and releases are written: keys with `/` between
//! their parts, and their text. A directory tree here; a bucket has the same
//! shape.

use std::io;
use std::path::{Path, PathBuf};

use crate::build::{line_name, AssetFile, Release, ReleaseError};
use crate::{ASSETS, MODELS, RELEASES};

pub trait Repository {
    /// Every key under `prefix`, which ends with `/`.
    fn list(&self, prefix: &str) -> io::Result<Vec<String>>;
    fn read(&self, key: &str) -> io::Result<String>;
    /// Writes a key that does not exist; an existing one is an error.
    fn create(&self, key: &str, text: &str) -> io::Result<()>;
}

/// A directory tree, such as a NAS mount. Entries whose name starts with a
/// dot are not part of it, as in the model store.
#[derive(Debug, Clone)]
pub struct Directory {
    root: PathBuf,
}

impl Directory {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn walk(directory: &Path, prefix: &str, keys: &mut Vec<String>) -> io::Result<()> {
        let mut entries: Vec<_> = std::fs::read_dir(directory)?.collect::<io::Result<_>>()?;
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let key = format!("{prefix}{name}");
            if entry.file_type()?.is_dir() {
                Self::walk(&entry.path(), &format!("{key}/"), keys)?;
            } else {
                keys.push(key);
            }
        }
        Ok(())
    }
}

impl Repository for Directory {
    fn list(&self, prefix: &str) -> io::Result<Vec<String>> {
        let directory = self.root.join(prefix);
        let mut keys = Vec::new();
        if directory.is_dir() {
            Self::walk(&directory, prefix, &mut keys)?;
        }
        Ok(keys)
    }

    fn read(&self, key: &str) -> io::Result<String> {
        std::fs::read_to_string(self.root.join(key))
    }

    fn create(&self, key: &str, text: &str) -> io::Result<()> {
        use std::io::Write as _;
        let path = self.root.join(key);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()
    }
}

fn storage(what: &str, key: &str, error: &io::Error) -> ReleaseError {
    ReleaseError::Storage(format!("`{key}` could not be {what}: {}", error.kind()))
}

fn checked(line: &str) -> Result<(), ReleaseError> {
    if line_name(line) {
        Ok(())
    } else {
        Err(ReleaseError::Name(format!(
            "`{line}` is not a business line: one to three levels of lower-case letters, digits, `_` and `-`"
        )))
    }
}

/// The asset files of a business line, in the order of their keys.
pub fn read_assets(
    repository: &dyn Repository,
    line: &str,
) -> Result<Vec<AssetFile>, ReleaseError> {
    checked(line)?;
    let prefix = format!("{line}/{ASSETS}/");
    let keys = repository
        .list(&prefix)
        .map_err(|error| storage("listed", &prefix, &error))?;
    let mut files = Vec::with_capacity(keys.len());
    for key in keys {
        let text = repository
            .read(&key)
            .map_err(|error| storage("read", &key, &error))?;
        files.push(AssetFile {
            path: key[prefix.len()..].to_owned(),
            text,
        });
    }
    Ok(files)
}

/// Writes a release under a business line: what it recorded first, the model
/// after it, and the model's manifest last, which is what makes the version
/// one the compile service offers. A version already there is refused, and
/// nothing is written.
pub fn publish(
    repository: &dyn Repository,
    line: &str,
    release: &Release,
) -> Result<(), ReleaseError> {
    checked(line)?;
    for directory in [RELEASES, MODELS] {
        let prefix = format!("{line}/{directory}/{}/", release.version);
        let there = repository
            .list(&prefix)
            .map_err(|error| storage("listed", &prefix, &error))?;
        if let Some(key) = there.first() {
            return Err(ReleaseError::Exists(format!(
                "The version `{}` is already in the repository (`{key}`); a release is never replaced",
                release.version
            )));
        }
    }
    // `releases/…` sorts after `models/…`; what was released is recorded
    // before the model appears.
    let (recorded, model): (Vec<_>, Vec<_>) = release
        .files
        .iter()
        .partition(|(path, _)| path.starts_with(RELEASES));
    let last = (&release.manifest.0, &release.manifest.1);
    for (path, text) in recorded.into_iter().chain(model).chain([last]) {
        let key = format!("{line}/{path}");
        repository
            .create(&key, text)
            .map_err(|error| storage("written", &key, &error))?;
    }
    Ok(())
}
