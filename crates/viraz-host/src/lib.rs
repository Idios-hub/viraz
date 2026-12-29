//! Initial, deliberately small foundation for the Viraz application host.
//!
//! The crate currently provides diagnostics and bounded JSON-lines framing.
//! It does not launch Nodecode, expose host capabilities, or enable model turns.

#![forbid(unsafe_code)]

pub mod protocol;
pub mod status;
