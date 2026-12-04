//! Data checks: what can only be shown on an engine. The third tier.
//!
//! - **Dry run**: every technical metric runs.
//! - **Grain**: the fields a dataset says identify a row do.
//! - **Join key**: the key a join goes to identifies one row there, so the
//!   join does not multiply rows.
//! - **Baseline**: a technical metric returns the values its baseline holds.
//! - **Primary**: an alternative implementation returns what the primary one
//!   returns, where both have data.
//!
//! A check is a Cube query on the projected model, compiled by the kernel
//! like any other query: it reads through the same mandatory filters and is
//! written in the engine's dialect by the same templates. `plan` is pure and
//! says what would be asked; `run` asks.

mod plan;
mod report;
mod run;

pub use plan::{plan, Check, CheckKind, Expectation, Plan, Question, ROWS};
pub use report::{Report, Reported};
pub use run::{evaluate, run, run_with, Ask, Outcome};
