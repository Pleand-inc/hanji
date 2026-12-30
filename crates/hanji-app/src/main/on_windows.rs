use std::path::{Path, PathBuf};

use hanji_app::configuration::on_disk::Places;
use hanji_app::holder::installation::Installation;
use hanji_configuration::shipped::ClaudeCommands;

pub const START_THE_HOLDER: &str = "--start-the-holder";

pub fn installation_in(home: &Path, programs: PathBuf) -> Installation {
    Installation::in_the_home(home, programs)
}

pub fn claude_commands(installation: &Installation) -> ClaudeCommands {
    ClaudeCommands::reporting_through(&installation.command_that_reports_a_session())
}

pub fn places_of_the_configuration(installation: &Installation, home: &Path) -> Places {
    Places::beside_the_records_in(&installation.folder, home)
}
