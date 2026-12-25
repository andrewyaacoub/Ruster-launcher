//! The game as the platform runs it, for an executable to start (docs/layers.md, "How a Ruster
//! crate plugs in"). The official executable (`ruster-official`, Ruster layer) registers its
//! hooks (`ruster_platform::hooks`) and then calls [`main`]; it never names an engine crate.
//!
//! An executable built on it:
//!
//! ```ignore
//! static GAME_IDENTITY: [u8; ruster_game::GAME_IDENTITY.len()] = ruster_game::GAME_IDENTITY;
//!
//! fn main() {
//!     ruster_game::prepare_main_stack();
//!     std::hint::black_box(&GAME_IDENTITY);
//!     my_crate::register();
//!     ruster_game::main();
//! }
//! ```
//!
//! The platform's own parts register here, in [`main`], as they leave the engine (layer plan M6).
#![forbid(unsafe_code)]

/// Identifies an executable as the game for launcher imports, without an API version or build id.
pub const GAME_IDENTITY: [u8; ruster_mod_package::game_identity::MARK.len()] =
    ruster_mod_package::game_identity::MARK;

/// Runs the game with the hooks registered so far, and returns when it ends. Register hooks
/// (`ruster_platform::hooks::register`) before calling it.
pub fn main() {
    ruster_guest_stack::prepare_main();
    ruster_mod_host::exit_if_compile_child();
    let startup = ruster_client::entry::prepare();
    std::hint::black_box(&ruster_mod_package::holder::CAPABILITY);
    ruster_mod_host::main_with(Vec::new(), &[], &[], startup);
}

/// Establish the executable main thread stack before initialization.
pub use ruster_guest_stack::prepare_main as prepare_main_stack;
