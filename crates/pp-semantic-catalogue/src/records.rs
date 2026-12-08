//! The records of a business line's releases, as a caller lists them. They
//! are read on each call, so that a release made a moment ago is listed at
//! once; opening a release is what holds it to its record.

use std::collections::BTreeSet;

use pp_semantic_model::AssetKind;
use pp_semantic_release::{line_name, Repository, MODELS, RELEASES};
use serde_json::Value;

use crate::objects::CHAIN;
use crate::open::{checks_of, Checks, Error};

/// What a release's record and model manifest say of it.
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseRecord {
    pub version: String,
    /// The digest of the model, as the record and the manifest state it.
    pub model_digest: String,
    /// The number of assets of each kind, in the order of the chain.
    pub assets: Vec<(AssetKind, usize)>,
    /// How the data checks ended, when the record names a report.
    pub checks: Option<Checks>,
}

/// The versions of `line` whose record and model manifest are both there,
/// ordered by version. A version whose manifest is missing is one whose
/// release was interrupted, and is not listed.
pub fn releases(repository: &dyn Repository, line: &str) -> Result<Vec<ReleaseRecord>, Error> {
    if !line_name(line) {
        return Err(Error::Name(format!(
            "`{line}` is not a business line: one to three levels of lower-case letters, digits, `_` and `-`"
        )));
    }
    let prefix = format!("{line}/{RELEASES}/");
    let keys = repository
        .list(&prefix)
        .map_err(|_| Error::Release(format!("The releases of `{line}` cannot be listed")))?;
    let mut versions: BTreeSet<&str> = BTreeSet::new();
    for key in &keys {
        if let Some(version) = key
            .strip_prefix(&prefix)
            .and_then(|rest| rest.strip_suffix("/release.json"))
        {
            versions.insert(version);
        }
    }

    let mut records = Vec::new();
    for version in versions {
        let record = repository
            .read(&format!("{prefix}{version}/release.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok());
        let manifest = repository
            .read(&format!("{line}/{MODELS}/{version}/manifest.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok());
        // The manifest is written last: without it the version is not one
        // the compile service offers. A record that cannot be read, or that
        // the manifest does not agree with, is not listed either.
        let (Some(record), Some(manifest)) = (record, manifest) else {
            continue;
        };
        let Some(model_digest) = record["model"]["digest"].as_str() else {
            continue;
        };
        if manifest["digest"] != model_digest {
            continue;
        }
        let listed = record["assets"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        let assets = CHAIN
            .iter()
            .map(|kind| {
                let count = listed
                    .iter()
                    .filter(|entry| entry["kind"] == kind.directory())
                    .count();
                (*kind, count)
            })
            .collect();
        let Ok(checks) = checks_of(&record) else {
            continue;
        };
        records.push(ReleaseRecord {
            version: version.to_owned(),
            model_digest: model_digest.to_owned(),
            assets,
            checks,
        });
    }
    Ok(records)
}
