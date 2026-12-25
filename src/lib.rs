//! Redline Sortie's rules, with no rendering, audio or clock access.
//!
//! [`world::World`] steps at a fixed 60 Hz from an input snapshot and is fully
//! deterministic. The binary draws it and plays its events.

pub mod autopilot;
pub mod data;
pub mod finale;
pub mod level;
pub mod radio;
pub mod world;
