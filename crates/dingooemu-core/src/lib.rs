//! dingooemu-core: Platform-independent Dingoo A320 / Gemei X760+ / Gemei A330 emulator engine
//!
//! This crate contains all emulation logic with no dependency on any windowing
//! or audio output device. Both front-ends (standalone and libretro) link
//! against this crate.

pub mod a320;
pub mod a330;
pub mod common;
pub mod content;
mod emulator;
pub mod error;
pub mod package;

// Re-export main types for convenience
pub use a320::JitDiagnostics;
pub use common::execution::UnknownInstructionPolicy;
pub use common::hle::{UnknownHleCall, UnknownHlePolicy};
pub use content::{ArmProfile, ContentFormat, GuestArchitecture, TargetDevice};
pub use emulator::Emulator;
pub use error::{Result, SimulatorError};
