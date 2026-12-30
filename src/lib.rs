//! Ghost Nyan shares one tactical engine and pixels window between play and
//! the command-driven workshop. The latter never opens a player profile.

use std::process::{ExitCode, Termination};

#[path = "../examples/tenement/catalogue.rs"]
mod catalogue;
#[path = "../examples/tenement/commands.rs"]
mod commands;
mod diagnostics;
#[path = "../examples/tenement/district/mod.rs"]
mod district;
#[path = "../examples/tenement/play/mod.rs"]
mod play;
mod profile;
#[path = "../examples/tenement/reports.rs"]
mod reports;
#[path = "../examples/tenement/scene/mod.rs"]
mod scene;
#[path = "../examples/tenement/stream.rs"]
mod stream;
#[path = "../examples/tenement/tour.rs"]
mod tour;
mod window;

use scene::Scene;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Run the tenement developer command named on the process command line.
///
/// For example, `cargo run --example tenement -- replay-check` returns success
/// after a verified extraction and never creates a campaign save.
pub fn viewer() -> ExitCode {
    diagnostics::init();
    commands::run().report()
}

/// Start the local player profile and open the campaign.
///
/// For example, `cargo run` on a new profile shows the static warning. Choosing
/// Disable flashes persists the choice before the illustrated title opens.
pub fn launch() -> ExitCode {
    use cap_std::{ambient_authority, fs::Dir, fs_utf8};
    use play::campaign::Campaign;

    diagnostics::init();

    let [data, config] = [dirs::data_local_dir(), dirs::config_dir()].map(|base| {
        let parent = base.ok_or(std::io::ErrorKind::NotFound)?;
        let root = parent.join("ghostnyan");
        Dir::create_ambient_dir_all(&root, ambient_authority())?;
        Dir::open_ambient_dir(root, ambient_authority()).map(fs_utf8::Dir::from_cap_std)
    });
    Campaign::new(profile::Profile::open(data, config), true)
        .and_then(|app| window::show(window::Presentation::Campaign(Box::new(app))))
        .report()
}
