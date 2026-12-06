//! The metric service: queries by business metric over gRPC.
//!
//! A separate process from the compile service, which goes on compiling
//! and holds no credential of an engine. This one embeds the kernel as a
//! library, reads releases from the repository and holds the connections.
//!
//! The service adds no rule about metrics. It reads a request, finds the
//! release, and hands the query to `pp-semantic-compute`; what it returns is
//! that crate's answer, refusal or failure, as messages.

pub mod grpc;
mod releases;
mod telemetry;

pub use releases::Releases;
pub use telemetry::Telemetry;
