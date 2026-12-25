//! The official game executable (docs/layers.md, "How a Ruster crate plugs in").
#![forbid(unsafe_code)]

/// The game identity marker for launcher imports, retained by `main`.
static GAME_IDENTITY: [u8; ruster_game::GAME_IDENTITY.len()] = ruster_game::GAME_IDENTITY;

fn main() {
    ruster_game::prepare_main_stack();
    std::hint::black_box(&GAME_IDENTITY);
    ruster_official::register();
    ruster_game::main();
}
