//! From asset files to the files of a release. Nothing here reads or writes.

use std::collections::BTreeMap;
use std::fmt;

use pp_cube_compile::model_digest;
use pp_cube_model as cube;
use pp_semantic_model::{load, Asset, AssetKind, Catalogue, Finding, Issue};
use pp_semantic_projection::{project, to_yaml};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::{ASSETS, CHECKS, MODELS, RELEASES};

/// One file under the `assets` directory of a business line: its path there,
/// with `/` between its parts, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetFile {
    pub path: String,
    pub text: String,
}

/// The files of a release, by their path under the business line, and what
/// identifies it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    /// The digest of the projected model, as the compile service states it.
    pub model_digest: String,
    /// The data checks of the report kept with the release, if there is
    /// one: how many passed, failed and did not run.
    pub checks: Option<Counts>,
    /// Every file but the model's manifest.
    pub files: BTreeMap<String, String>,
    /// The model's manifest: its path and its text. Written last.
    pub manifest: (String, String),
}

/// Why there is no release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseError {
    /// The version, or the business line, is not a name the store accepts.
    Name(String),
    /// A file under `assets` is not `<kind>/<id>.yaml`, or there is none.
    Layout(Vec<String>),
    /// Asset files that are not valid documents: the file and what is wrong.
    Documents(Vec<(String, Issue)>),
    /// The assets do not hold together, or cannot be projected.
    Findings(Vec<Finding>),
    /// The report of the data checks is not one this release can take: it
    /// is missing where one is required, is not a report, is of other asset
    /// files, or holds a check that did not pass where all have to.
    Checks(String),
    /// The version is already in the repository; a release is never replaced.
    Exists(String),
    /// The repository could not be read or written.
    Storage(String),
}

impl fmt::Display for ReleaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(message)
            | Self::Checks(message)
            | Self::Exists(message)
            | Self::Storage(message) => f.write_str(message),
            Self::Layout(faults) => f.write_str(&faults.join("\n")),
            Self::Documents(issues) => {
                let lines: Vec<String> = issues
                    .iter()
                    .map(|(file, issue)| format!("{file} {issue}"))
                    .collect();
                f.write_str(&lines.join("\n"))
            }
            Self::Findings(findings) => {
                let lines: Vec<String> = findings.iter().map(ToString::to_string).collect();
                f.write_str(&lines.join("\n"))
            }
        }
    }
}

impl std::error::Error for ReleaseError {}

/// Whether `name` is a version as the model store names one: letters,
/// digits, `.`, `_`, `-`, starting with a letter or a digit. Such a name
/// has no `/` and is not `..`, so it is one level of a key and nothing else.
pub fn version_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphanumeric())
        && bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
        && name.len() <= 64
}

/// Whether `line` is a business line as the model store names one: one to
/// three levels of lower-case letters, digits, `_` and `-`. No level is
/// empty or begins with a dot.
pub fn line_name(line: &str) -> bool {
    let level = |name: &str| {
        let mut bytes = name.bytes();
        bytes
            .next()
            .is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
            && name.len() <= 64
    };
    let levels: Vec<&str> = line.split('/').collect();
    (1..=3).contains(&levels.len())
        && levels
            .iter()
            .all(|name| level(name) && ![ASSETS, RELEASES, MODELS].contains(name))
}

fn sha256(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .fold("sha256:".to_owned(), |mut hex, byte| {
            hex.push_str(&format!("{byte:02x}"));
            hex
        })
}

/// An asset file with the kind and the id its place gives it.
type Placed<'a> = (AssetKind, &'a str, &'a AssetFile);

/// The asset files in the order of their paths, each loaded: every file is
/// where its kind says, is a valid document and is named after its asset.
fn loaded(assets: &[AssetFile]) -> Result<(Vec<Placed<'_>>, Vec<Asset>), ReleaseError> {
    let mut files: Vec<&AssetFile> = assets.iter().collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));

    // Where each file belongs: `<kind>/<id>.yaml`.
    let mut layout = Vec::new();
    let mut placed = Vec::new();
    for file in &files {
        let place = file.path.split_once('/').and_then(|(directory, name)| {
            let kind = AssetKind::from_directory(directory)?;
            let id = name.strip_suffix(".yaml")?;
            (!id.is_empty() && !id.contains('/')).then_some((kind, id))
        });
        match place {
            Some((kind, id)) => placed.push((kind, id, *file)),
            None => layout.push(format!(
                "`{}` is not `<kind>/<id>.yaml`, with a kind of: {}",
                file.path,
                AssetKind::ALL.map(AssetKind::directory).join(", ")
            )),
        }
    }
    if placed.is_empty() && layout.is_empty() {
        layout.push("There is no asset file".to_owned());
    }
    if !layout.is_empty() {
        return Err(ReleaseError::Layout(layout));
    }

    let mut documents = Vec::new();
    let mut loaded = Vec::new();
    for (kind, id, file) in &placed {
        match load(*kind, &file.text) {
            Ok(asset) => {
                if asset.id() == *id {
                    loaded.push(asset);
                } else {
                    documents.push((
                        file.path.clone(),
                        Issue {
                            path: "/id".to_owned(),
                            rule: "file_name".to_owned(),
                            message: format!(
                                "The file is named `{id}` and defines `{}`; a file is named after what it defines",
                                asset.id()
                            ),
                        },
                    ));
                }
            }
            Err(issues) => {
                documents.extend(issues.into_iter().map(|issue| (file.path.clone(), issue)));
            }
        }
    }
    if !documents.is_empty() {
        return Err(ReleaseError::Documents(documents));
    }
    Ok((placed, loaded))
}

/// The assets of the files as one catalogue, with the faults of the files
/// themselves refused as a release refuses them. What does not hold between
/// the assets is for the catalogue's own check.
pub fn catalogue(assets: &[AssetFile]) -> Result<Catalogue, ReleaseError> {
    Ok(Catalogue::new(loaded(assets)?.1))
}

/// One digest of all the asset files: of each path and the digest of its
/// text, in the order of the paths. Two sets of files have the same digest
/// exactly when they have the same files with the same text.
pub fn assets_digest(assets: &[AssetFile]) -> String {
    let mut files: Vec<&AssetFile> = assets.iter().collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let lines: String = files
        .iter()
        .map(|file| format!("{}\n{}\n", file.path, sha256(&file.text)))
        .collect();
    sha256(&lines)
}

/// What a release is given of the data checks of its assets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Checks<'a> {
    /// The report, as the checks wrote it.
    pub report: Option<&'a str>,
    /// Whether there has to be a report in which every check ran and passed.
    pub required: bool,
}

/// How the data checks of a report ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub passed: usize,
    pub failed: usize,
    pub not_run: usize,
}

impl Counts {
    /// Whether every check ran and passed. No check has shown nothing.
    pub fn all_passed(&self) -> bool {
        self.passed > 0 && self.failed == 0 && self.not_run == 0
    }
}

/// What a report says, as far as a release reads it: the digest of the
/// asset files it is of, the days it asked about, and how its checks ended.
struct Read {
    assets: String,
    period: Value,
    counts: Counts,
}

/// Reads a report of the data checks. The outcomes are counted from the
/// checks themselves; the counts the report states have to be those.
fn read(report: &str) -> Result<Read, String> {
    let document: Value =
        serde_json::from_str(report).map_err(|_| "it is not a JSON document".to_owned())?;
    if document["schema"] != 1 {
        return Err("its `schema` is not 1".to_owned());
    }
    let assets = document["assets"]
        .as_str()
        .ok_or("it has no `assets` digest")?
        .to_owned();
    let period = &document["period"];
    if !(period["from"].is_string() && period["to"].is_string()) {
        return Err("it has no `period`".to_owned());
    }
    let checks = document["checks"].as_array().ok_or("it has no `checks`")?;
    let mut counts = [0usize; 3];
    const OUTCOMES: [&str; 3] = ["passed", "failed", "not_run"];
    for check in checks {
        let at = OUTCOMES
            .iter()
            .position(|outcome| check["outcome"] == *outcome)
            .ok_or("a check has no outcome that is passed, failed or not_run")?;
        counts[at] += 1;
    }
    for (outcome, count) in OUTCOMES.iter().zip(counts) {
        if document[*outcome].as_u64() != Some(count as u64) {
            return Err(format!(
                "its `{outcome}` is not the number of its checks that are"
            ));
        }
    }
    Ok(Read {
        assets,
        period: period.clone(),
        counts: Counts {
            passed: counts[0],
            failed: counts[1],
            not_run: counts[2],
        },
    })
}

/// What the release record says of the data checks, with how they ended,
/// or why there is no release. Without a report the record says `null`.
fn checked(
    checks: &Checks<'_>,
    assets: &[AssetFile],
) -> Result<(Value, Option<Counts>), ReleaseError> {
    let Some(report) = checks.report else {
        return if checks.required {
            Err(ReleaseError::Checks(
                "A report of the data checks is required, and none is given".to_owned(),
            ))
        } else {
            Ok((Value::Null, None))
        };
    };
    let read = read(report).map_err(|what| {
        ReleaseError::Checks(format!(
            "The report of the data checks cannot be read: {what}"
        ))
    })?;
    let digest = assets_digest(assets);
    if read.assets != digest {
        return Err(ReleaseError::Checks(format!(
            "The report of the data checks is of other asset files: it names {}, and these are {digest}",
            read.assets
        )));
    }
    let counts = read.counts;
    if checks.required && !counts.all_passed() {
        return Err(ReleaseError::Checks(format!(
            "Every data check has to have run and passed: {} passed, {} failed, {} not run",
            counts.passed, counts.failed, counts.not_run
        )));
    }
    let record = json!({
        "path": CHECKS,
        "digest": sha256(report),
        "period": read.period,
        "passed": counts.passed,
        "failed": counts.failed,
        "not_run": counts.not_run,
        "required": checks.required,
    });
    Ok((record, Some(counts)))
}

/// Builds the release `version` from the asset files of one business line,
/// without a report of the data checks.
pub fn build(version: &str, assets: &[AssetFile]) -> Result<Release, ReleaseError> {
    build_checked(version, assets, &Checks::default())
}

/// Builds the release `version` from the asset files of one business line
/// and what is given of their data checks. A report is kept with the release
/// as it was given, and the record says what it found.
pub fn build_checked(
    version: &str,
    assets: &[AssetFile],
    checks: &Checks<'_>,
) -> Result<Release, ReleaseError> {
    if !version_name(version) {
        return Err(ReleaseError::Name(format!(
            "`{version}` is not a version: letters, digits, `.`, `_` and `-`, starting with a letter or a digit"
        )));
    }
    let (placed, loaded) = loaded(assets)?;

    let recorded: Vec<serde_json::Value> = loaded
        .iter()
        .zip(&placed)
        .map(|(asset, (kind, id, file))| {
            json!({
                "kind": kind.directory(),
                "id": id,
                "version": asset.version(),
                "digest": sha256(&file.text),
            })
        })
        .collect();
    let projection = project(&Catalogue::new(loaded)).map_err(ReleaseError::Findings)?;
    let model_digest = model_digest(&projection.model).map_err(|error| {
        ReleaseError::Storage(format!("The projected model has no digest: {error}"))
    })?;

    let (checked, counts) = checked(checks, assets)?;

    let mut out = BTreeMap::new();
    if let Some(report) = checks.report {
        out.insert(format!("{RELEASES}/{version}/{CHECKS}"), report.to_owned());
    }
    for (_, _, file) in &placed {
        out.insert(
            format!("{RELEASES}/{version}/{ASSETS}/{}", file.path),
            file.text.clone(),
        );
    }
    let mut bindings = serde_json::to_string_pretty(&projection.bindings).unwrap_or_default();
    bindings.push('\n');
    let record = json!({
        "schema": 1,
        "version": version,
        "model": { "path": format!("{MODELS}/{version}"), "digest": model_digest },
        "bindings": { "path": "bindings.json", "digest": sha256(&bindings) },
        "assets": recorded,
        "checks": checked,
    });
    out.insert(format!("{RELEASES}/{version}/bindings.json"), bindings);
    out.insert(
        format!("{RELEASES}/{version}/release.json"),
        format!("{record:#}\n"),
    );
    // One cube or view a file, named after what it defines, as the store reads them.
    for one in &projection.model.cubes {
        let alone = cube::Model {
            cubes: vec![one.clone()],
            views: Vec::new(),
        };
        out.insert(
            format!("{MODELS}/{version}/cubes/{}.yml", one.name),
            to_yaml(&alone),
        );
    }
    for one in &projection.model.views {
        let alone = cube::Model {
            cubes: Vec::new(),
            views: vec![one.clone()],
        };
        out.insert(
            format!("{MODELS}/{version}/views/{}.yml", one.name),
            to_yaml(&alone),
        );
    }
    let manifest = format!("{:#}\n", json!({ "schema": 1, "digest": model_digest }));
    Ok(Release {
        version: version.to_owned(),
        model_digest,
        checks: counts,
        files: out,
        manifest: (format!("{MODELS}/{version}/manifest.json"), manifest),
    })
}
