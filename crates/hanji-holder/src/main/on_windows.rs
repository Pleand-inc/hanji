use hanji_engine::terminal::Terminal;
use hanji_holder::carrier::NetworkWatch;
use hanji_holder::serving::{Holder, Reach};

use crate::{Failure, enclave_beside_this_program};

pub const LOG_IN_A_FOLDER_THAT_WAS_NAMED: &str = r"logs\holder.log";
pub const PS: Option<&str> = None;

pub fn done_for(_no_word_of_macos: &str) -> Option<Result<(), Failure>> {
    None
}

pub fn serve(mut holder: Holder<Terminal>) -> Result<(), Failure> {
    holder.reaches_others_by(Reach::with(enclave_beside_this_program()?));
    holder.watches_the_network(NetworkWatch::begin());
    holder.serve().map_err(Failure::Holder)
}
