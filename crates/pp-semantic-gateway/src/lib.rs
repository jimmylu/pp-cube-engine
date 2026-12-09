//! The browser gateway: the one process a browser talks to.
//!
//! It signs a person in through the organisation's OpenID Connect provider,
//! keeps the session as a cookie only it can read, and offers one JSON path
//! for each call of the metric service and the catalogue service, which it
//! calls over TLS with their read tokens. It embeds neither service, holds no
//! credential of an engine and reads no repository.
//!
//! The gateway adds no rule about metrics or assets: what it returns is the
//! two services' answer, refusal or failure, as JSON.

pub mod json;
pub mod oidc;
pub mod routes;
pub mod session;
mod telemetry;
pub mod upstream;
mod web;

pub use telemetry::Telemetry;
