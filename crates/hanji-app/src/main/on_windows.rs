use std::path::{Path, PathBuf};
use std::time::Instant;

use hanji_app::configuration::on_disk::Places;
use hanji_app::holder::installation::Installation;
use hanji_app::session::Session;
use hanji_configuration::shipped::ClaudeCommands;

pub use hanji_app::pipe::passed_over::answer_to_an_order_that_is_passed_over as answer_in_place_of_the_window;

pub fn installation_in(home: &Path, programs: PathBuf) -> Installation {
    Installation::in_the_home(home, programs)
}

pub fn claude_commands(installation: &Installation) -> ClaudeCommands {
    ClaudeCommands::reporting_through(&installation.command_that_reports_a_session())
}

pub fn places_of_the_configuration(installation: &Installation, home: &Path) -> Places {
    Places::beside_the_records_in(&installation.folder, home)
}

pub fn let_it_reach_others(
    _session: &mut Session,
    _this_computer: (&Installation, String),
    _now: Instant,
) {
}
