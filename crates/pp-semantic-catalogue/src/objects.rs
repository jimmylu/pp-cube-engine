//! Every asset of a release, the page of one, and what the catalogue derives
//! for each kind.

use pp_semantic_model::{Asset, AssetKind};
use pp_semantic_release::{MODELS, RELEASES};
use serde_json::Value;

use crate::facts;
use crate::open::{AssetFile, Release};

/// The kinds in the order of the chain: what refers to what, dimension first.
pub const CHAIN: [AssetKind; 6] = [
    AssetKind::Dimension,
    AssetKind::Dataset,
    AssetKind::View,
    AssetKind::BusinessMetric,
    AssetKind::TechnicalMetric,
    AssetKind::Baseline,
];

/// What a release generated from an asset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Generated {
    /// Nothing: the asset is not projected.
    None,
    /// The cube of a dataset, in the model.
    Cube { name: String, file: String },
    /// The Cube view of an analysis view, in the model.
    View { name: String, file: String },
    /// The measure of a technical metric, on the Cube view of its view.
    Measure { name: String, file: String },
}

/// One asset of a release, as the tree lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectSummary {
    pub kind: AssetKind,
    pub id: String,
    pub version: u32,
    /// The name the asset has: the label, for a technical metric. A baseline
    /// has none.
    pub name: Option<String>,
    pub owner: Option<String>,
    pub generates: Generated,
}

/// One asset of a release, as its page shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub summary: ObjectSummary,
    /// The key of the file in the repository.
    pub file: String,
    /// What the record states for the file.
    pub digest: String,
    /// The file as it was released.
    pub definition_text: String,
    /// The same document as JSON.
    pub definition_json: Value,
    /// What the catalogue derives for the asset's kind.
    pub facts: Value,
    /// The entries of the release's report of data checks whose asset is
    /// this object; absent when the release kept no report.
    pub checks: Option<Value>,
}

impl Release {
    /// Every asset of the release, or those of one kind, by kind in the
    /// order of the chain and then by id.
    pub fn objects(&self, kind: Option<AssetKind>) -> Vec<ObjectSummary> {
        let mut out: Vec<ObjectSummary> = self
            .assets
            .iter()
            .filter(|((asset, _), _)| kind.is_none_or(|kind| *asset == kind))
            .map(|((kind, id), file)| self.summary(*kind, id, file))
            .collect();
        out.sort_by(|a, b| {
            let rank = |kind: AssetKind| CHAIN.iter().position(|other| *other == kind);
            (rank(a.kind), &a.id).cmp(&(rank(b.kind), &b.id))
        });
        out
    }

    /// The page of one asset. None when the release does not hold it.
    pub fn object(&self, kind: AssetKind, id: &str) -> Option<Object> {
        let file = self.assets.get(&(kind, id.to_owned()))?;
        let checks = self.report.as_ref().map(|report| {
            let asset = format!("{}/{id}", kind.directory());
            let entries: Vec<Value> = report["checks"]
                .as_array()
                .map(|checks| {
                    checks
                        .iter()
                        .filter(|check| check["asset"] == asset.as_str())
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            Value::Array(entries)
        });
        Some(Object {
            summary: self.summary(kind, id, file),
            file: file.path.clone(),
            digest: file.digest.clone(),
            definition_text: file.text.clone(),
            definition_json: file.json.clone(),
            facts: facts::of(self, &file.asset),
            checks,
        })
    }

    fn summary(&self, kind: AssetKind, id: &str, file: &AssetFile) -> ObjectSummary {
        let (name, owner) = match &file.asset {
            Asset::Dimension(asset) => (Some(asset.name.clone()), asset.owner.clone()),
            Asset::Dataset(asset) => (Some(asset.name.clone()), asset.owner.clone()),
            Asset::View(asset) => (asset.name.clone(), asset.owner.clone()),
            Asset::BusinessMetric(asset) => (Some(asset.name.clone()), Some(asset.owner.clone())),
            Asset::Baseline(_) => (None, None),
            Asset::TechnicalMetric(asset) => (asset.label.clone(), asset.owner.clone()),
        };
        let model = |directory: &str, name: &str| {
            format!(
                "{}/{MODELS}/{}/{directory}/{name}.yml",
                self.line, self.version
            )
        };
        let generates = match kind {
            AssetKind::Dataset => Generated::Cube {
                name: id.to_owned(),
                file: model("cubes", id),
            },
            AssetKind::View => Generated::View {
                name: id.to_owned(),
                file: model("views", id),
            },
            AssetKind::TechnicalMetric => {
                match self.bindings.metrics.values().find_map(|binding| {
                    binding
                        .implementations
                        .iter()
                        .find(|implementation| implementation.technical_metric == id)
                }) {
                    Some(implementation) => Generated::Measure {
                        name: implementation.member.clone(),
                        file: model("views", &implementation.view),
                    },
                    None => Generated::None,
                }
            }
            _ => Generated::None,
        };
        ObjectSummary {
            kind,
            id: id.to_owned(),
            version: file.asset.version(),
            name,
            owner,
            generates,
        }
    }

    /// The digest of the model, and every file of what the release generated:
    /// the cubes and views of the model and the binding file, as a list
    /// without their text.
    pub fn generated(&self) -> GeneratedModel {
        GeneratedModel {
            digest: self.model_digest.clone(),
            files: self.generated_files(false),
        }
    }

    /// The one file of what the release generated that is named `name`: a
    /// cube or a view by its name, the binding file by `bindings.json`, with
    /// the text the release wrote. None when no file has that name, or when
    /// two files do.
    pub fn generated_file(&self, name: &str) -> Option<ModelFile> {
        let mut named = self
            .generated_files(true)
            .into_iter()
            .filter(|file| file.name == name);
        let file = named.next()?;
        named.next().is_none().then_some(file)
    }

    /// Every file of what the release generated, with its text only when it
    /// is asked for.
    fn generated_files(&self, with_text: bool) -> Vec<ModelFile> {
        let mut files: Vec<ModelFile> = self
            .files
            .iter()
            .map(|(file, text)| {
                let name = file
                    .rsplit_once('/')
                    .and_then(|(_, name)| name.strip_suffix(".yml"))
                    .unwrap_or_default()
                    .to_owned();
                let kind = if file.starts_with("cubes/") {
                    "cube"
                } else {
                    "view"
                };
                ModelFile {
                    path: format!("{}/{MODELS}/{}/{file}", self.line, self.version),
                    kind: kind.to_owned(),
                    name,
                    text: with_text.then(|| text.clone()),
                }
            })
            .collect();
        files.push(ModelFile {
            path: format!("{}/{RELEASES}/{}/bindings.json", self.line, self.version),
            kind: "bindings".to_owned(),
            name: "bindings.json".to_owned(),
            text: with_text.then(|| self.bindings_text.clone()),
        });
        files
    }
}

/// The model a release generated, and the file that binds its measures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedModel {
    pub digest: String,
    /// Every cube and view of the model and the binding file, by path.
    pub files: Vec<ModelFile>,
}

/// One file of what a release generated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFile {
    /// The key of the file in the repository.
    pub path: String,
    /// `cube`, `view` or `bindings`.
    pub kind: String,
    pub name: String,
    /// The text the release wrote; absent when the file is only listed.
    pub text: Option<String>,
}
