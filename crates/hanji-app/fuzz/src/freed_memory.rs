use std::env;
use std::os::unix::process::CommandExt;
use std::process::Command;

use crate::fault::Fault;

const CACHE_OF_THE_ALLOCATOR_OF_MACOS: &str = "MallocLargeCache";
const OFF: &str = "0";

pub fn start_again_without_keeping_it() -> Result<(), Fault> {
    if env::var_os(CACHE_OF_THE_ALLOCATOR_OF_MACOS).is_some() {
        return Ok(());
    }
    let program = env::current_exe().map_err(Fault::NotStartedAgain)?;
    let cause = Command::new(program)
        .args(env::args_os().skip(1))
        .env(CACHE_OF_THE_ALLOCATOR_OF_MACOS, OFF)
        .exec();
    Err(Fault::NotStartedAgain(cause))
}
