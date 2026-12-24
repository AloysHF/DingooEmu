# PS Vita Libretro Core

DingooEmu builds as a libretro core for the PlayStation Vita. RetroArch on
the Vita is statically linked: it does not load core files at runtime, so the
CI job links the core into RetroArch itself and packages the result as a VPK.

| Console | Artifact | Shape |
|---------|----------|-------|
| PS Vita | `dingooemu_libretro.vpk` | RetroArch with DingooEmu linked in (TITLE_ID `DING00001`) |

The nightly and release workflows ship it as
`dingoo-emu-vita-libretro.tar.gz` next to `dingooemu_libretro.info`.

The libretro buildbot runs the same build as the `libretro-build-vita-armv7`
job in `.gitlab-ci.yml` (`allow_failure`, like the Switch jobs), producing
`dingooemu_libretro_vita.a` — the artifact shape `make platform=vita`
gives the C cores, for the buildbot's own packaging pipeline.

## Installation

1. Download `dingooemu_libretro.vpk` from the
   [Releases](https://github.com/AloysHF/DingooEmu/releases) page.
2. Copy it to the memory card and install it with VitaShell, or install it
   directly in the Vita3K emulator.
3. Start RetroArch from the LiveArea bubble and load content as usual.

The VPK's TITLE_ID is `DING00001`, so it can be installed alongside the other
emulator VPKs without replacing them. A single multi-core VPK (salamander
launcher) is future work, not what these builds produce today.

## How the build works

The core targets `armv7-sony-vita-newlibeabihf`, a Rust tier-3 target: rustup
ships no prebuilt standard library, so the build runs on a pinned nightly with
`rust-src` and rebuilds std from source (`-Z build-std=std,panic_abort`).
Two flags shape that build:

- `-Cpanic=immediate-abort` — the console has no unwinder; panics abort
  instead of unwinding (the pattern the rustc book documents for this
  target).
- `-Ctarget-feature=-neon` — the target enables NEON; the flag keeps SIMD
  helpers that would reach unstable armv7 NEON intrinsics on their scalar
  path, which is plenty for these emulators.

The result is a `staticlib`. The job runs a symbol gate over the archive
(every strong undefined symbol must exist in vitasdk's newlib or libgcc),
copies it into the RetroArch tree as `libretro_vita.a`, and builds
`Makefile.vita` with `HAVE_VITAGLES=1` — the piglet path RetroArch's own
CI uses — which links RetroArch and the core into one `retroarch_vita.vpk`.

RetroArch is pinned to commit
[`1adb70d`](https://github.com/libretro/RetroArch/commit/1adb70d965ac23160e1c51bed0d48a52047d439c)
("vita: compatibility updates with latest SDK"): the `v1.22.2` tag predates
its gcc-15 cast fix and does not build against the buildbot image's
toolchain.

## Known limitations

- Neither the VPK nor the linked ELF has been run on a Vita or in Vita3K
  yet. The build is verified by the symbol gate and by the link itself; the
  console run is still to happen.
- `mprotect` is a no-op in this environment: JIT cores cannot run here.
  DingooEmu is an interpreter, so it is unaffected.
- Panics abort: there is no unwinder, so a panic ends RetroArch rather than
  being caught.

## Verification

- The archive builds for `armv7-sony-vita-newlibeabihf` with std rebuilt
  from source; `retro_api_version` and the rest of the libretro ABI are
  exported.
- The symbol gate passes against vitasdk's newlib, libm and libgcc: no
  undefined strong symbol is left for the link to discover.
- `Makefile.vita HAVE_VITAGLES=1` links RetroArch plus the core and packs
  `retroarch_vita.vpk`; the ELF contains the DingooEmu emulation symbols.
- All of the above was run locally against VitaSDK 2026.08 before the CI
  job was written; CI repeats the same steps in the buildbot image.

## Building locally

Needs VitaSDK (with `taihen` installed for `HAVE_VITAGLES=1`) and a nightly
Rust with `rust-src`:

```bash
export VITASDK="$HOME/vitasdk"
export PATH="$VITASDK/bin:$PATH"
vdpm install taihen   # once

RUSTFLAGS="-Zunstable-options -Cpanic=immediate-abort -Ctarget-feature=-neon" \
cargo +nightly rustc -p dingooemu-libretro \
  --release --target armv7-sony-vita-newlibeabihf \
  --crate-type staticlib -Z build-std=std,panic_abort

git clone https://github.com/libretro/RetroArch.git retroarch
git -C retroarch checkout 1adb70d965ac23160e1c51bed0d48a52047d439c
cp target/armv7-sony-vita-newlibeabihf/release/libdingooemu.a \
  retroarch/libretro_vita.a
make -C retroarch -f Makefile.vita HAVE_VITAGLES=1 VITA_TITLE_ID=DING00001 VITA_TITLE_NAME="DingooEmu RetroArch" -j"$(nproc)"
# -> retroarch/retroarch_vita.vpk
```
