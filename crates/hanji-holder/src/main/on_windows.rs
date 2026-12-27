use hanji_engine::terminal::Terminal;
use hanji_holder::serving::Holder;

use crate::Failure;

pub const LOG_IN_A_FOLDER_THAT_WAS_NAMED: &str = r"logs\holder.log";
pub const PS: Option<&str> = None;

pub fn done_for(_no_word_of_macos: &str) -> Option<Result<(), Failure>> {
    None
}

pub fn serve(holder: Holder<Terminal>) -> Result<(), Failure> {
    holder.serve().map_err(Failure::Holder)
}
