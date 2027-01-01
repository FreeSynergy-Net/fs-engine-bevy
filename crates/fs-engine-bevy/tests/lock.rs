//! Rows of the lock file: the engine never reads or writes the system clipboard (the compositor owns it), so no crate that opens it is in
//! the dependency graph. Only the bevy features `system_clipboard`, `clipboard_image` and `wayland` would pull `arboard` in.
//!
//! Pattern: Example row over the tracked lock file.
//!
//! Written with AI help (Claude Sonnet 5.5).

#[test]
fn no_system_clipboard_crate_is_in_the_lock() {
    let lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock"))
        .expect("the lock file is tracked at the root of the repo");
    for name in [
        "arboard",
        "clipboard-win",
        "x11-clipboard",
        "smithay-clipboard",
    ] {
        assert!(
            !lock.contains(&format!("name = \"{name}\"")),
            "the lock holds `{name}`: a feature pulled the system clipboard in"
        );
    }
}
