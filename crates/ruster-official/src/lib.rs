//! The official game: the platform's game (`ruster-game`) with Ruster's own in-game parts
//! plugged in through the platform's hooks (docs/layers.md, "How a Ruster crate plugs in").
//! The release builds ship its executable under the game's name, `ruster-client`
//! (`game-build.yml`); ruster-client keeps its own plain executable.
//!
//! Each Ruster crate that runs in the game gives a `&'static` value implementing
//! `ruster_platform::hooks::Hooks`, and its settings store and pages if it has any, and
//! [`register`] adds them. Nothing here depends on an engine crate.
#![forbid(unsafe_code)]

use ruster_platform::hooks::{self, Hooks};
use ruster_platform::{pages, settings};

/// Every Ruster part in the game, in the order its hooks run.
const PARTS: [&dyn Hooks; 5] = [
    // The anonymous "I'm playing" ping.
    &ruster_heartbeat::HOOKS,
    // Play with Friends: `friend:` addresses join through its tunnel.
    &ruster_friends::game::HOOKS,
    // The official server in the player's server list.
    &ruster_official_servers::HOOKS,
    // "Playing Ruster" on the player's Discord profile.
    &ruster_discord::HOOKS,
    // Open and Share for saved performance captures.
    &ruster_perf_share::HOOKS,
];
/// Their settings, in the player's settings files.
const STORES: [&dyn settings::Store; 1] = [&ruster_discord::SETTING];
/// Their rows and pages in the options screens.
const PAGES: [&dyn pages::Page; 1] = [&ruster_discord::SECTION];

/// Registers Ruster's in-game parts with the game. The executable calls it before it runs the
/// game, and so does the launcher's generated executable for native mods.
pub fn register() {
    let late = PARTS.into_iter().map(hooks::register);
    let late = late.chain(STORES.into_iter().map(settings::register));
    for result in late.chain(PAGES.into_iter().map(pages::register)) {
        if let Err(e) = result {
            // The executable registered after starting the game: a bug, not a player's problem.
            log::warn!("Ruster: an in-game part did not register: {e}");
        }
    }
}
