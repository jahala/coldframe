//! coldframe's core: pure functions from data to data. The edge (`src/main.rs` and the files
//! under `src/edge/`) reads the disk, the clock, the process table and `gh`, and passes what
//! it read in here (docs/architecture.md, "Shape").
//!
//! `no_std` is what keeps it pure: without the standard library there is no disk, clock,
//! environment, process, network or terminal to reach, so the compiler refuses I/O here.
#![no_std]
#![deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

extern crate alloc;

pub mod cli;
pub mod date;
pub mod measure;
mod programs;
pub mod prune;
pub mod registration;
pub mod status;
mod table;
