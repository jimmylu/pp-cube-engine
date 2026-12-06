//! Projection: from a catalogue of semantic assets to the Cube model the
//! kernel compiles, and the binding file the metric service reads.
//!
//! The result is a plain Cube model. Nothing of the semantic layer is carried
//! in it but a trace in `meta`; the kernel's contract is used as it is.
//! Projection is a function of the catalogue: the same assets give the same
//! model, byte for byte.

mod bindings;
mod condition;
mod project;
mod text;

pub use bindings::{Bindings, DimensionBinding, Implementation, MetricBinding};
pub use project::{project, Projection};
pub use text::to_yaml;
