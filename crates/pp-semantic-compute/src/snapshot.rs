//! One release, read to compute on: its binding file and its Cube model,
//! held to the digests the release recorded.

use std::sync::Arc;

use pp_cube_compile::model_digest;
use pp_cube_model::{assemble, Model, ModelFile};
use pp_semantic_projection::Bindings;
use pp_semantic_release::{line_name, version_name, Repository, MODELS, RELEASES};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::compute::ComputeError;

/// A release as the metric service holds it. Nothing of it changes.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub line: String,
    pub version: String,
    pub model_digest: String,
    pub bindings_digest: String,
    pub bindings: Bindings,
    pub model: Arc<Model>,
}

pub(crate) fn sha256(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .fold("sha256:".to_owned(), |mut hex, byte| {
            hex.push_str(&format!("{byte:02x}"));
            hex
        })
}

fn fault(what: impl Into<String>) -> ComputeError {
    ComputeError::Release(what.into())
}

impl Snapshot {
    /// Reads the release `version` of `line`. It has to be complete, and
    /// its model and binding file have to be the ones its record names.
    pub fn open(
        repository: &dyn Repository,
        line: &str,
        version: &str,
    ) -> Result<Snapshot, ComputeError> {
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
        let json = |text: &str, what: &str| -> Result<Value, ComputeError> {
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
        let bindings_digest = sha256(&bindings_text);
        if record["bindings"]["digest"] != bindings_digest.as_str() {
            return Err(fault(format!(
                "The binding file of `{name}` is not the one its record names"
            )));
        }
        let bindings = Bindings::read(&bindings_text).map_err(fault)?;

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
        Ok(Snapshot {
            line: line.to_owned(),
            version: version.to_owned(),
            model_digest: digest,
            bindings_digest,
            bindings,
            model: Arc::new(model),
        })
    }
}
