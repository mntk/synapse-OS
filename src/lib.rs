//! Synapse OS runtime slice (M1): bounded task control plane.
//!
//! Public surface:
//! - [`capabilities`] — deny-by-default scoped grant checks
//! - [`audit`] — hash-chained, append-only provenance log
//! - [`http`] — Axum REST API wiring the two together with SQLx/SQLite state
//!
//! Determinism rule: no model output decides task state. State transitions are
//! a fixed finite-state machine evaluated in Rust; models may only *request*
//! work, which then requires an in-grant scope and (for execution) human approval.

pub mod audit;
pub mod capabilities;
pub mod db;
pub mod http;

pub use http::{build_app, AppState};
