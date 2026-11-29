//! Shared helpers for the tests of the otserver crates.
//!
//! Tests should read like the situation they describe. The helpers here let a
//! test draw a map as text, check a route against it, and compare a result
//! with a slow but obviously correct answer.
//!
//! This crate is a dev-dependency only. Nothing in it ships in a server.

pub mod maps;
pub mod oracle;
pub mod routes;
pub mod strategies;

pub use maps::Map;
