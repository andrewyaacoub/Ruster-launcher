//! Ruster: native Rust client for Minecraft Java Edition 26.3 gameplay.
#![forbid(unsafe_code)]

/// Identifies this executable as the game for launcher imports. `main` reads it so the
/// linker keeps it; it carries neither an API version nor a per-build id.
static GAME_IDENTITY: [u8; ruster_mod_package::game_identity::MARK.len()] =
    ruster_mod_package::game_identity::MARK;

fn main() {
    ruster_guest_stack::prepare_main();
    std::hint::black_box(&GAME_IDENTITY);
    ruster_game::main();
}
