//! The releases the service has opened, kept while it runs.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use pp_semantic_catalogue::{Error, Release};
use pp_semantic_release::Repository;

/// The releases kept open, by business line and version, each with the
/// count at which it was opened.
#[derive(Default)]
struct Open {
    opened: u64,
    by_name: BTreeMap<(String, String), (u64, Arc<Release>)>,
}

/// Opens releases of a repository and keeps them. A release never changes,
/// so one that was opened is not read again; when there are more than
/// `capacity`, the one opened first makes room.
pub struct Releases {
    repository: Box<dyn Repository + Send + Sync>,
    capacity: usize,
    open: Mutex<Open>,
}

impl Releases {
    pub fn new(repository: impl Repository + Send + Sync + 'static, capacity: usize) -> Self {
        Releases {
            repository: Box::new(repository),
            capacity: capacity.max(1),
            open: Mutex::new(Open::default()),
        }
    }

    /// The repository the releases are read from.
    pub fn repository(&self) -> &(dyn Repository + Send + Sync) {
        self.repository.as_ref()
    }

    /// How many releases are kept open.
    pub fn len(&self) -> usize {
        self.open.lock().map_or(0, |open| open.by_name.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The release `version` of `line`. One that cannot be opened is not
    /// kept: it may be complete the next time it is asked for.
    pub fn get(&self, line: &str, version: &str) -> Result<Arc<Release>, Error> {
        let key = (line.to_owned(), version.to_owned());
        if let Ok(open) = self.open.lock() {
            if let Some((_, release)) = open.by_name.get(&key) {
                return Ok(Arc::clone(release));
            }
        }
        // Read without the lock held: two callers may both read a release
        // that is new, and the first to finish is the one that is kept.
        let release = Arc::new(Release::open(self.repository.as_ref(), line, version)?);
        let Ok(mut open) = self.open.lock() else {
            return Ok(release);
        };
        if let Some((_, kept)) = open.by_name.get(&key) {
            return Ok(Arc::clone(kept));
        }
        if open.by_name.len() >= self.capacity {
            let oldest = open
                .by_name
                .iter()
                .min_by_key(|(_, (opened, _))| *opened)
                .map(|(key, _)| key.clone());
            if let Some(oldest) = oldest {
                open.by_name.remove(&oldest);
            }
        }
        open.opened += 1;
        let opened = open.opened;
        open.by_name.insert(key, (opened, Arc::clone(&release)));
        Ok(release)
    }
}
