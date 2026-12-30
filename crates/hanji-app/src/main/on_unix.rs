use std::path::{Path, PathBuf};

use hanji_app::configuration::on_disk::Places;
use hanji_app::holder::installation::Installation;
use hanji_configuration::shipped::ClaudeCommands;
use hanji_system::User;

pub fn installation_in(home: &Path, programs: PathBuf) -> Installation {
    Installation::in_the_home(home, (programs, User::of_this_program()))
}

pub fn claude_commands(installation: &Installation) -> ClaudeCommands {
    ClaudeCommands::reporting_through(&installation.command_that_reports_a_session())
}

pub fn places_of_the_configuration(_installation: &Installation, home: &Path) -> Places {
    Places::in_the_home(home)
}
