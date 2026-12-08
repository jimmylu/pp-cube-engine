//! The catalogue service: the assets of a release over gRPC, read-only.
//!
//! A process of its own beside the compile service and the metric service.
//! It reaches no engine and holds no credential of one: it reads releases
//! from the repository and answers with what they recorded.
//!
//! The service adds no rule about assets. It reads a request, finds the
//! release, and hands the question to `pp-semantic-catalogue`; what it
//! returns is that crate's answer, refusal or failure, as messages.

pub mod grpc;
mod releases;
mod telemetry;

pub use releases::Releases;
pub use telemetry::Telemetry;
