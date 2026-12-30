use std::path::{Path, PathBuf};

use hanji_engine::terminal::Terminal;
use hanji_holder::carrier::NetworkWatch;
use hanji_holder::serving::{Holder, Reach};
use hanji_system::StartAtTheSignIn;
use hanji_system::places::folder_of_hanji_in;

use crate::{Failure, enclave_beside_this_program, path_of_this_program};

pub const LOG_IN_A_FOLDER_THAT_WAS_NAMED: &str = r"logs\holder.log";
pub const PS: Option<&str> = None;
const NAME_AMONG_THE_STARTS: &str = "hanji";
const PROGRAM_WITHOUT_A_CONSOLE: &str = "hanji.exe";
const START_THE_HOLDER: &str = "--start-the-holder";

pub fn done_for(_no_word_of_macos: &str) -> Option<Result<(), Failure>> {
    None
}

pub fn start_at_the_sign_in(
    folder: &Path,
    home: &Path,
) -> Result<Option<StartAtTheSignIn>, Failure> {
    if folder != folder_of_hanji_in(home) {
        return Ok(None);
    }
    let program: PathBuf = path_of_this_program()?.with_file_name(PROGRAM_WITHOUT_A_CONSOLE);
    StartAtTheSignIn::of(
        NAME_AMONG_THE_STARTS,
        (&program, &[START_THE_HOLDER.as_ref()]),
    )
    .map(Some)
    .map_err(Failure::NoStartAtTheSignIn)
}

pub fn serve(mut holder: Holder<Terminal>) -> Result<(), Failure> {
    holder.reaches_others_by(Reach::with(enclave_beside_this_program()?));
    holder.watches_the_network(NetworkWatch::begin());
    holder.serve().map_err(Failure::Holder)
}
