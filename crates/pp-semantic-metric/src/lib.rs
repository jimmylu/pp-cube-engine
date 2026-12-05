//! A query by business metric, and its plan.
//!
//! A caller names a business metric, never a view or a measure. `plan` reads
//! the binding file of a release, keeps the technical metrics that can answer
//! the query, takes the first by priority and writes the Cube query the
//! kernel compiles. It reaches nothing: no engine, no store, no clock.
//!
//! What cannot be answered is refused with a reason a program can read, and
//! every implementation that was considered says why it was or was not taken.

mod plan;
mod query;
mod refusal;

pub use plan::{plan, Column, ColumnKind, Plan};
pub use query::{parse, Filter, Granularity, MetricQuery, Needs, Operator, Time};
pub use refusal::{Considered, Outcome, Reason, Refusal, RefusalCode};
