# DingooEmu — A Dingoo(丁果) A320, Gemei(歌美) X760+ and Gemei A330 emulator written in Rust

<p align="center">
  <img src="res/logo-banner.png" alt="DingooEmu" width="600">
</p>

<p align="center">
  <a href="https://AloysHF.github.io/DingooEmu/"><img src="https://img.shields.io/badge/Website-DingooEmu-E8553A?logo=githubpages&logoColor=white" alt="Website"></a>
  <a href="https://github.com/AloysHF/DingooEmu/actions/workflows/ci.yml"><img src="https://github.com/AloysHF/DingooEmu/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://git.libretro.com/libretro/dingooemu/-/pipelines"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgit.libretro.com%2Fapi%2Fv4%2Fprojects%2Flibretro%252Fdingooemu%2Fpipelines%3Fref%3Dmaster%26per_page%3D1&query=%24%5B0%5D.status&label=Pipeline%20Status&logo=gitlab&cacheSeconds=300" alt="Gitlab Pipeline Status" ></a>
  <a href="https://github.com/AloysHF/DingooEmu/releases/latest"><img src="https://img.shields.io/github/v/release/AloysHF/DingooEmu" alt="Release"></a>
  <a href="https://github.com/AloysHF/DingooEmu/releases"><img src="https://img.shields.io/github/downloads/AloysHF/DingooEmu/total" alt="Downloads"></a>
  <a href="https://sonarcloud.io/dashboard?id=AloysHF_DingooEmu"><img src="https://sonarcloud.io/api/project_badges/measure?project=AloysHF_DingooEmu&metric=alert_status" alt="Quality Gate Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-BSD%203--Clause-blue.svg" alt="License: BSD 3-Clause"></a>
  <a href="https://discord.gg/E4SQjXUkZy"><img src="https://img.shields.io/badge/Discord-Join%20Us-5865F2?logo=discord&logoColor=white" alt="Discord"></a>
  <a href="https://qm.qq.com/q/LAO7DKAWUC"><img src="https://img.shields.io/badge/QQ%E7%BE%A4-Join%20Us-12B7F5?logo=tencent-qq&logoColor=white" alt="QQ Group"></a>
</p>

DingooEmu runs native software for the Dingoo A320, Gemei X760+, and Gemei
A330 handhelds. It validates the content container and RAWD metadata first,
then selects an isolated MIPS32 or ARM32/Thumb runtime with the matching device
memory and SDK services — a file extension never chooses the CPU directly.
It runs on the desktop, in RetroArch, and in the browser via EmulatorJS.

| Device generation | Native content | Guest CPU |
|---|---|---|
| Dingoo A320 and Gemei X760+ | `.app` | MIPS32 |
| Gemei A330 firmware 1.0 | `.cc` | ARM32/Thumb |
| Gemei A330 CC-family container suffix | `.c2m` | ARM32/Thumb |
| Later Gemei A330 firmware, 2D software | `.c2s` | ARM32/Thumb |
| Later Gemei A330 firmware, 3D software | `.c3s` | ARM32/Thumb |

## Features

- **Two guest architectures** — cached MIPS32 and ARM32/Thumb interpretation with ARMv5TE fixed-point multiply support for A330 software
- **Optional native JIT** — translation of proven hot integer blocks on 64-bit x86_64 and arm64 hosts, with safe interpreter fallback on Apple mobile platforms and 32-bit builds
- **HLE (High-Level Emulation)** — architecture-specific SDK bridges for graphics, input, audio, timing, files, resources, tasks, and synchronization
- **Multi-format loading** — validated `.app`, `.cc`, `.c2m`, `.c2s`, and `.c3s` CCDL packages with automatic runtime selection
- **Frame rendering and audio** — native RGB565 output with landscape/portrait modes, source-aware guest framebuffer handling, and Dingoo waveout PCM playback with resampling
- **Diagnostics and screenshots** — aggregate unknown SDK calls with per-game JSON reports, a readable A330 exit panel, and headless frame capture plus `scripts/batch-screenshots.ps1`
- **RetroArch integration** — libretro core with orientation and volume options, 60 Hz pacing, RetroPad input, save states, cheats, and memory access
- **Browser play** — EmulatorJS core compiled to WebAssembly with a ready-to-use [online player](https://AloysHF.github.io/DingooEmu/play.html) that runs self-contained game files without uploading them
- **Cross-platform** — Windows, Linux, macOS, plus Android, iOS, PS Vita, and Switch libretro cores

## Quick Start

Requires [Rust](https://www.rust-lang.org/tools/install) (stable) and legally obtained game files.

```bash
cargo build -p dingooemu --release
target/release/dingoo-emu path/to/game.app
```

- **Desktop**: [Standalone Emulator](docs/Standalone-Emulator.md) — installation, controls, screenshot mode, and all CLI options
- **RetroArch**: [RetroArch Core](docs/RetroArch-Core.md) — installation, supported platforms, core options, and cheats
- **Browser**: [EmulatorJS Core](docs/EmulatorJS-Core.md) — online player, bundle contents, and self-hosting

## Documentation

- [Architecture](docs/Architecture.md) — crate structure, content loading and runtime selection, module ownership, and format extension rules
- [Game Compatibility](docs/Game-Compatibility.md) and [A330 DOOM Compatibility](docs/A330-DOOM-Compatibility.md) — tested software, screenshots, and limitations
- [Standalone Emulator](docs/Standalone-Emulator.md) and [RetroArch Core](docs/RetroArch-Core.md)
- Libretro cores: [Android](docs/Android-Libretro-Core.md), [iOS](docs/iOS-Libretro-Core.md), [PS Vita](docs/PSV-Libretro-Core.md), [Switch](docs/Switch-Libretro-Core.md), [EmulatorJS](docs/EmulatorJS-Core.md)
- [Release Process](docs/Release-Process.md) and [Contributing](docs/CONTRIBUTING.md) — build/test workflow and PR process

## License

This project is licensed under the [BSD 3-Clause License](LICENSE).
JIT-enabled binaries also contain compatible third-party components;
their complete terms are included in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
