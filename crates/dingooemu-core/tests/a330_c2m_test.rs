//! Boot-level check for Gemei A330 `.c2m` content.
//!
//! The sample is external and legally obtained, so the test is ignored by
//! default and driven through `DINGOOEMU_C2M`.

use dingooemu_core::{ContentFormat, Emulator, UnknownHlePolicy};

#[test]
#[ignore = "Requires a legally obtained Gemei A330 .c2m package"]
fn c2m_package_boots_to_a_visible_frame() {
    let path =
        std::env::var("DINGOOEMU_C2M").expect("set DINGOOEMU_C2M to the path of a .c2m package");
    let mut emu = Emulator::from_path(&path).expect(".c2m package must load");
    assert_eq!(emu.content_format(), ContentFormat::C2m);
    #[cfg(feature = "standalone")]
    emu.set_host_audio_output_enabled(false);
    emu.set_unknown_hle_policy(UnknownHlePolicy::Stop);
    emu.start();

    for _ in 0..300 {
        emu.tick().expect("guest must keep running");
    }
    assert!(
        emu.is_running(),
        "guest must still be running after 300 frames"
    );

    let frame = emu.framebuffer();
    let (pixels, _) = frame.as_chunks::<2>();
    assert!(!pixels.is_empty(), "framebuffer must be available");
    let first = pixels[0];
    assert!(
        pixels.iter().any(|&pixel| pixel != first),
        "frame must not be a single solid color"
    );
}
