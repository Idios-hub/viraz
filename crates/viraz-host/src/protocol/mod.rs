//! Transport primitives for a future Nodecode RPC adapter.
//!
//! These helpers implement framing only. They do not establish Nodecode
//! protocol compatibility or validate the meaning of individual messages.

mod jsonl;

pub use jsonl::{read_frame, write_frame, FrameError};
