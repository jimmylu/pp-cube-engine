//! A release: the assets of one business line, checked and projected, written
//! where the compile service reads model versions.
//!
//! ```text
//! <business line>/assets/<kind>/<id>.yaml            what people and agents write
//! <business line>/releases/<version>/release.json    what was released, by digest
//!                                   /bindings.json   for the metric service
//!                                   /checks.json     the report of the data checks, if one was given
//!                                   /assets/…        the definitions, as they were
//! <business line>/models/<version>/cubes/<cube>.yml  the projected Cube model,
//!                                 /views/<view>.yml  which the compile service reads
//!                                 /manifest.json     written last: the version is complete
//! ```
//!
//! `build` is pure: the same asset files give the same release, byte for
//! byte. `publish` writes it, and refuses a version that is already there.

mod build;
mod repository;

pub use build::{
    assets_digest, build, build_checked, catalogue, line_name, version_name, AssetFile, Checks,
    Counts, Release, ReleaseError,
};
pub use repository::{publish, read_assets, Directory, Repository};

/// The directory of a business line that holds its asset files.
pub const ASSETS: &str = "assets";
/// The directory of a business line that holds what each release recorded.
pub const RELEASES: &str = "releases";
/// The file of a release that holds the report of its data checks.
pub const CHECKS: &str = "checks.json";
/// The directory of a business line that the compile service reads.
pub const MODELS: &str = "models";
