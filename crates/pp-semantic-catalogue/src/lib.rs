//! The catalogue of a release, read-only.
//!
//! A release of a business line is opened once and held to its record: its
//! assets by the digests the record states, its binding file, its model and
//! the report of its data checks. From what was released the catalogue
//! answers with every asset, what it derives for each, the files of the
//! generated model, what refers to what, and the releases a line has.
//!
//! Nothing here writes, speaks to a network, runs a runtime or reaches an
//! engine. The gRPC process that offers this is `pp-semantic-catalogue-service`.

mod facts;
mod lineage;
mod objects;
mod open;
mod records;

pub use lineage::{Focus, Lineage, Node, Reference, ReferenceKind};
pub use objects::{Generated, GeneratedModel, ModelFile, Object, ObjectSummary, CHAIN};
pub use open::{Checks, Error, Release};
pub use records::{releases, ReleaseRecord};

pub use pp_semantic_model::AssetKind;
