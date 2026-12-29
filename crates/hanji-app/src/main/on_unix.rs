use std::path::{Path, PathBuf};
use std::time::Instant;

use hanji_app::configuration::on_disk::Places;
use hanji_app::holder::installation::Installation;
use hanji_app::others::Others;
use hanji_app::others::network::NetworkWatch;
use hanji_app::session::Session;
use hanji_configuration::shipped::ClaudeCommands;
use hanji_holder::enclave::Enclave;
use hanji_holder::serving::Reach;
use hanji_system::User;

const PROGRAM_OF_THE_ENCLAVE: &str = "hanji-enclave";

pub fn installation_in(home: &Path, programs: PathBuf) -> Installation {
    Installation::in_the_home(home, (programs, User::of_this_program()))
}

pub fn claude_commands(installation: &Installation) -> ClaudeCommands {
    ClaudeCommands::reporting_through(&installation.command_that_reports_a_session())
}

pub fn places_of_the_configuration(_installation: &Installation, home: &Path) -> Places {
    Places::in_the_home(home)
}

pub fn let_it_reach_others(
    session: &mut Session,
    (installation, name): (&Installation, String),
    now: Instant,
) {
    let programs = &installation.folder_of_the_programs;
    let enclave = Enclave::reached_by(programs.join(PROGRAM_OF_THE_ENCLAVE));
    let network = NetworkWatch::begin()
        .inspect_err(|cause| eprintln!("hanji-app: the network is not watched: {cause}"))
        .ok();
    session.reaches_others_by(Others::of(
        (&installation.folder, name),
        (Reach::with(enclave), network),
        now,
    ));
}
