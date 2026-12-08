//! One release, opened: what it recorded, held to its record.
//!
//! Nothing here writes, and nothing reaches an engine. A release is a
//! function of its files, so one that was opened is never read again.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

use pp_cube_compile::model_digest;
use pp_cube_model::{assemble, ModelFile};
use pp_semantic_model::{load, Asset, AssetKind, Catalogue};
use pp_semantic_projection::Bindings;
use pp_semantic_release::{line_name, version_name, Repository, CHECKS, MODELS, RELEASES};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// Why there is no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A name that is not one a business line can have.
    Name(String),
    /// The release is not there, not complete, or not what its record names.
    Release(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Name(message) | Error::Release(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {}

pub(crate) fn fault(message: impl Into<String>) -> Error {
    Error::Release(message.into())
}

pub(crate) fn sha256(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .fold("sha256:".to_owned(), |mut hex, byte| {
            hex.push_str(&format!("{byte:02x}"));
            hex
        })
}

/// How the data checks of a release ended, as its record says.
#[derive(Debug, Clone, PartialEq)]
pub struct Checks {
    pub passed: usize,
    pub failed: usize,
    pub not_run: usize,
    /// Whether the release was made only with a report in which every check
    /// ran and passed.
    pub required: bool,
    /// The days the report asked about, as the report wrote them.
    pub period: Value,
}

/// What the record says of the data checks: nothing, or how they ended.
pub(crate) fn checks_of(record: &Value) -> Result<Option<Checks>, String> {
    if record["checks"].is_null() {
        return Ok(None);
    }
    let count = |name: &str| {
        record["checks"][name]
            .as_u64()
            .map(|count| count as usize)
            .ok_or_else(|| format!("its `{name}` is not a number"))
    };
    Ok(Some(Checks {
        passed: count("passed")?,
        failed: count("failed")?,
        not_run: count("not_run")?,
        required: record["checks"]["required"]
            .as_bool()
            .ok_or("its `required` is not true or false")?,
        period: record["checks"]["period"].clone(),
    }))
}

/// One asset of a release, as it was released.
pub(crate) struct AssetFile {
    /// The key of the file in the repository.
    pub path: String,
    /// What the record states for the file.
    pub digest: String,
    pub text: String,
    /// The document as JSON, which is what a form is built from.
    pub json: Value,
    pub asset: Asset,
}

/// A release of a business line, opened and held to its record.
pub struct Release {
    pub(crate) line: String,
    pub(crate) version: String,
    pub(crate) model_digest: String,
    pub(crate) bindings: Bindings,
    pub(crate) bindings_text: String,
    pub(crate) checks: Option<Checks>,
    pub(crate) catalogue: Catalogue,
    pub(crate) assets: BTreeMap<(AssetKind, String), AssetFile>,
    /// The files of the model, by their path under `models/<version>/`.
    pub(crate) files: BTreeMap<String, String>,
    /// The report of the data checks, as it was kept, when there is one.
    pub(crate) report: Option<Value>,
    /// The references of the semantic model, computed when first asked for.
    pub(crate) graph: OnceLock<(Vec<crate::Node>, Vec<crate::Reference>)>,
}

impl fmt::Debug for Release {
    /// What identifies the release, not what it holds: a release is not
    /// written to a log through its `Debug`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Release")
            .field("line", &self.line)
            .field("version", &self.version)
            .field("model_digest", &self.model_digest)
            .field("assets", &self.assets.len())
            .field("model_files", &self.files.len())
            .field("report", &self.report.is_some())
            .finish()
    }
}

impl Release {
    /// Reads the release `version` of `line`. It has to be complete, and
    /// everything it holds has to be what its record names by digest.
    pub fn open(repository: &dyn Repository, line: &str, version: &str) -> Result<Release, Error> {
        // The two names become parts of keys. Only names a release can have
        // are read: none of them leaves the business line's own place.
        if !line_name(line) {
            return Err(fault("The business line is not a name a release can have"));
        }
        if !version_name(version) {
            return Err(fault("The version is not a name a release can have"));
        }
        let name = format!("{line}/{version}");
        // The storage's own words are not repeated.
        let read = |key: String, what: &str| {
            repository
                .read(&key)
                .map_err(|_| fault(format!("The release `{name}` has no {what}")))
        };
        let json = |text: &str, what: &str| -> Result<Value, Error> {
            serde_json::from_str(text)
                .map_err(|_| fault(format!("The {what} of `{name}` cannot be read")))
        };

        // The manifest is written last: without it the release is not complete.
        let manifest = read(
            format!("{line}/{MODELS}/{version}/manifest.json"),
            "model manifest; it is not there or not complete",
        )?;
        let manifest = json(&manifest, "model manifest")?;
        let record = read(
            format!("{line}/{RELEASES}/{version}/release.json"),
            "record",
        )?;
        let record = json(&record, "record")?;
        let bindings_text = read(
            format!("{line}/{RELEASES}/{version}/bindings.json"),
            "binding file",
        )?;

        let stated = record["model"]["digest"].as_str().unwrap_or_default();
        if stated.is_empty() || manifest["digest"] != stated {
            return Err(fault(format!(
                "The record and the model manifest of `{name}` name different models"
            )));
        }
        if record["bindings"]["digest"] != sha256(&bindings_text).as_str() {
            return Err(fault(format!(
                "The binding file of `{name}` is not the one its record names"
            )));
        }
        let bindings = Bindings::read(&bindings_text).map_err(fault)?;
        let checks = checks_of(&record).map_err(|what| {
            fault(format!(
                "The record of `{name}` says nothing of its data checks: {what}"
            ))
        })?;

        // Every asset the record lists, by the digest it states for it.
        let listed = record["assets"]
            .as_array()
            .ok_or_else(|| fault(format!("The record of `{name}` lists no assets")))?;
        let mut assets = BTreeMap::new();
        for entry in listed {
            let wrong = || fault(format!("The record of `{name}` lists an asset wrongly"));
            let kind = entry["kind"]
                .as_str()
                .and_then(AssetKind::from_directory)
                .ok_or_else(wrong)?;
            let id = entry["id"]
                .as_str()
                .filter(|id| !id.is_empty())
                .ok_or_else(wrong)?;
            // The id becomes part of a key: it is one level of it and nothing else.
            if id.contains('/') {
                return Err(wrong());
            }
            let file_version = entry["version"].as_u64().ok_or_else(wrong)?;
            let digest = entry["digest"].as_str().ok_or_else(wrong)?.to_owned();
            let path = format!(
                "{line}/{RELEASES}/{version}/assets/{}/{id}.yaml",
                kind.directory()
            );
            let text = read(path.clone(), "asset file")?;
            if sha256(&text) != digest {
                return Err(fault(format!(
                    "An asset file of `{name}` is not the one its record names"
                )));
            }
            let asset = load(kind, &text).map_err(|issues| {
                fault(format!(
                    "An asset file of `{name}` does not load: {}",
                    issues.first().map(ToString::to_string).unwrap_or_default()
                ))
            })?;
            if asset.kind() != kind
                || asset.id() != id
                || u64::from(asset.version()) != file_version
            {
                return Err(fault(format!(
                    "An asset file of `{name}` is not the asset its record lists"
                )));
            }
            let document: serde_norway::Value = serde_norway::from_str(&text)
                .map_err(|_| fault(format!("An asset file of `{name}` cannot be read")))?;
            let json = serde_json::to_value(document)
                .map_err(|_| fault(format!("An asset file of `{name}` cannot be read")))?;
            if assets
                .insert(
                    (kind, id.to_owned()),
                    AssetFile {
                        path,
                        digest,
                        text,
                        json,
                        asset,
                    },
                )
                .is_some()
            {
                return Err(fault(format!(
                    "The record of `{name}` lists an asset twice"
                )));
            }
        }

        // The catalogue is rebuilt from the released texts, by the rules the
        // release was built with: one that has findings was not built by them.
        let catalogue = Catalogue::new(assets.values().map(|file| file.asset.clone()));
        let findings = catalogue.check();
        if let Some(finding) = findings.first() {
            return Err(fault(format!(
                "The assets of `{name}` do not pass the second tier together: {finding}"
            )));
        }

        let prefix = format!("{line}/{MODELS}/{version}/");
        let keys = repository
            .list(&prefix)
            .map_err(|_| fault(format!("The model of `{name}` cannot be listed")))?;
        let mut texts = Vec::new();
        for key in keys {
            let path = key[prefix.len()..].to_owned();
            if path != "manifest.json" {
                texts.push((path, read(key, "readable model file")?));
            }
        }
        let files: Vec<ModelFile<'_>> = texts
            .iter()
            .map(|(path, text)| ModelFile { path, text })
            .collect();
        let model = assemble(&files)
            .map_err(|_| fault(format!("The model of `{name}` is not a Cube model")))?;
        let digest = model_digest(&model)
            .map_err(|_| fault(format!("The model of `{name}` has no digest")))?;
        if digest != stated {
            return Err(fault(format!(
                "The model of `{name}` is not the one its record names"
            )));
        }

        // The report is kept as it was given; it is read as the document it is.
        let report = match &checks {
            None => None,
            Some(_) => {
                let text = read(
                    format!("{line}/{RELEASES}/{version}/{CHECKS}"),
                    "report of its data checks",
                )?;
                if record["checks"]["digest"] != sha256(&text).as_str() {
                    return Err(fault(format!(
                        "The report of the data checks of `{name}` is not the one its record names"
                    )));
                }
                Some(json(&text, "report of the data checks")?)
            }
        };

        Ok(Release {
            line: line.to_owned(),
            version: version.to_owned(),
            model_digest: stated.to_owned(),
            bindings,
            bindings_text,
            checks,
            catalogue,
            assets,
            files: texts.into_iter().collect(),
            report,
            graph: OnceLock::new(),
        })
    }

    pub fn line(&self) -> &str {
        &self.line
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    /// The digest of the model, as the record and the manifest state it.
    pub fn model_digest(&self) -> &str {
        &self.model_digest
    }

    /// How the data checks ended, when the release kept a report.
    pub fn checks(&self) -> Option<&Checks> {
        self.checks.as_ref()
    }

    /// Whether the release holds an asset of this kind and id.
    pub fn has(&self, kind: AssetKind, id: &str) -> bool {
        self.assets.contains_key(&(kind, id.to_owned()))
    }
}
