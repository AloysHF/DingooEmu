//! RetroArch libretro core for Dingoo A320, Gemei X760+ and Gemei A330 software.

#![allow(dead_code)]
#![allow(static_mut_refs)]
#![allow(clippy::not_unsafe_ptr_arg_deref)]

#[cfg(feature = "libnx")]
mod newlib;
// Used by newlib.rs, and tested on the host
#[cfg_attr(not(feature = "libnx"), allow(dead_code))]
mod switch_dirent;
#[cfg(all(
    feature = "libnx",
    not(all(target_arch = "aarch64", target_os = "linux"))
))]
compile_error!("the libnx feature is only for the Switch build (aarch64-unknown-linux-gnu, see .gitlab-ci.yml)");

mod api;
mod audio_output;
mod callbacks;
mod constants;
mod diagnostics;
mod frame_pacing;
mod logger;
mod types;

use dingooemu_core::Emulator;

static mut EMULATOR: Option<Emulator> = None;
