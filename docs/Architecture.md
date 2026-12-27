# Emulator Architecture

DingooEmu separates content classification, package validation, device
selection, and device execution. A filename extension is never used as a CPU
or runtime switch by itself.

## Crate Structure

```
crates/
├── dingooemu-core/              # Platform-independent emulator engine (library)
│   └── src/
│       ├── lib.rs               # Crate root (module declarations)
│       ├── emulator.rs          # Device-neutral lifecycle facade and dispatch
│       ├── content.rs           # Content format and architecture detection
│       ├── package.rs           # Shared CCDL package parser
│       ├── common/              # Cross-device services and policies
│       │   ├── audio.rs         # Shared PCM audio engine
│       │   ├── video.rs         # Shared framebuffer conversion and dimensions
│       │   ├── input.rs         # Shared logical input state
│       │   ├── cheats.rs        # Shared cheat syntax and slot storage
│       │   └── save_state.rs    # Shared versioned state codec
│       ├── a320/
│       │   ├── runtime.rs       # Dingoo A320 APP runtime
│       │   ├── cpu.rs           # Cached-block MIPS32 interpreter
│       │   ├── jit.rs           # Optional native translator for hot MIPS32 blocks
│       │   ├── memory.rs        # A320 memory bus
│       │   ├── cheats.rs        # A320 cheat validation and application
│       │   └── runtime/sdk_hle/ # A320 SDK dispatch and implementations
│       ├── a330/
│       │   ├── runtime.rs       # Gemei A330 lifecycle and scheduler
│       │   ├── cpu.rs           # ARM32/Thumb interpreter
│       │   ├── jit.rs           # Optional native translator for hot ARM32 blocks
│       │   ├── memory.rs        # A330 memory map and package loader
│       │   ├── cheats.rs        # A330 cheat validation and application
│       │   ├── firmware_archive.rs # Adjacent A330 firmware reader
│       │   └── runtime/sdk_hle/ # A330 SDK dispatch by service responsibility
│       └── error.rs             # Error types
├── dingooemu/                   # Standalone binary (-> dingoo-emu)
│   └── src/
│       └── main.rs              # Window loop and CLI front-end
└── dingooemu-libretro/          # libretro core (cdylib + EmulatorJS staticlib)
    ├── dingooemu_libretro.info  # RetroArch core metadata
    └── src/
        ├── lib.rs               # cdylib crate root
        ├── api.rs               # Exported libretro functions
        ├── callbacks.rs         # Callback management
        └── types.rs             # libretro type definitions
```

## Content Loading and Runtime Selection

```text
path extension ──> ContentFormat ───────────────┐
                                                ├──> compatible pair
CCDL bytes ──────> PackageImage ──> TargetDevice┘          │
                                                           v
                                                     Emulator facade
                                                       /        \
                                                A320 runtime  A330 runtime
```

Loading proceeds in this order:

1. The case-insensitive extension is classified as `app`, `cc`, `c2m`, `c2s`,
   or `c3s`. This produces a `ContentFormat`, which describes the distribution
   category visible to users and frontends.
2. `PackageImage` validates the CCDL chunks, payload bounds, entry point, and
   RAWD metadata.
3. The RAWD load origin determines `TargetDevice`. Known A330 origins also
   select the retail or homebrew ARM ABI profile; supported high-address MIPS
   packages select A320.
4. `ContentFormat::supports_target` rejects incompatible pairs. An `app`
   package must target A320, while `cc`, `c2m`, `c2s`, and `c3s` packages must
   target A330.
5. The `Emulator` facade selects `a320::runtime::Runtime` or
   `a330::runtime::Runtime` from `TargetDevice`.

Consequently, changing a suffix cannot change the guest CPU. The A330
extensions retain their firmware/category meaning, but all use the A330
ARM32/Thumb runtime after metadata validation.

## Module Ownership

| Area | Responsibility |
|---|---|
| `emulator.rs` | Device-neutral lifecycle and frontend facade |
| `content.rs` | Content categories, target devices, and ABI profiles |
| `package.rs` | Shared CCDL parsing and metadata validation |
| `common/` | Device-independent audio, source-aware RGB565 and XRGB8888 guest framebuffer conversion, logical input, cheat syntax, save-state codec, and execution policies |
| `a320/` | A320 MIPS CPU, memory map, JIT, runtime, cheat backend, and SDK HLE |
| `a330/` | A330 ARM32/Thumb CPU with ARMv5TE fixed-point multiply, tiered JIT/interpreter runtime, memory map, cheat backend, firmware archive, and SDK HLE |
| `dingooemu` / `dingooemu-libretro` | Standalone and libretro frontend integration |

Dependencies point from the facade into one device runtime and from each
device runtime into shared services. `common/` does not depend on either device,
and device implementations do not import one another.

Both device runtimes keep their SDK bridges under `runtime/sdk_hle/`. A330 HLE
dispatch is divided into display, files/resources, input, audio, system/memory,
tasks/synchronization, and semihosting services.

## A330 Guest Clock and Delays

A330 retail/homebrew content is paced with a wall-clock guest epoch (1 OS tick =
10 ms, uC/OS-II `OS_TICKS_PER_SECOND = 100`):

- `GetTickCount` returns elapsed guest milliseconds.
- `OSTimeGet` returns elapsed guest OS ticks.
- `OSTimerGetTickTimeus` returns elapsed guest microseconds.
- `OSTimeDly` / `delay` park the current task for the requested OS ticks.
- `delay_ms` / `OSTimeDlyHMSM` convert milliseconds (or H:M:S:mS) to OS ticks.
- `waveout_write` backpressure and retail `OSSemPend` waits park the task for
  one OS tick instead of spinning the scheduler slice.
- `OSTimeDly(1)` / `delay(1)` on a waveout producer only yields. That lets
  supplemental rounds burst-fill the host device queue (~120 ms depth) within
  one host frame; parking the audio task for a full OS tick starves playback
  and causes underruns. Ready audio producers are scheduled ahead of other
  tasks.

When every task is delayed, `tick()` sleeps on the host until the earliest wake
or the 60 Hz frame budget, then returns. Titles that throttle heavily through
`OSTimeDly` (for example *7 Days Salvation*) therefore run at real-time pace
instead of racing ahead.

## Extending Format Support

When adding a format, keep category detection and device detection separate:

1. Add the user-visible category to `ContentFormat`.
2. Define which validated `TargetDevice` values may carry that category.
3. Add metadata detection only if the package introduces a genuinely new
   device or ABI profile.
4. Route execution by `TargetDevice`, not by extension.
5. Add tests for valid pairs, mismatches, unknown metadata, and frontend
   extension advertisement.

This preserves one validated dispatch path for standalone, libretro, tests,
and future frontends.
