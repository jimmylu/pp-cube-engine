//! A query by business metric, computed.
//!
//! ```text
//! query ──plan──▶ implementation, Cube query        (pp-semantic-metric)
//!       ──compile──▶ SQL and parameters             (the kernel)
//!       ──execute──▶ rows                           (pp-semantic-execute)
//!       ──answer──▶ rows by dimension and metric, with their basis
//! ```
//!
//! Everything is read from one release: its binding file and its model. An
//! answer says what it rests on: the release, the implementation that was
//! chosen and why, and the statement that ran.

mod answer;
mod compute;
mod snapshot;

pub use answer::{Answer, AnswerColumn, Basis, MetricBasis, ReleaseBasis, StatementBasis};
pub use compute::{compute, ComputeError, Engines, MAX_ROWS};
pub use snapshot::Snapshot;
