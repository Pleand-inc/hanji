use std::env;
use std::fs;
use std::io::{self, Write};
use std::os::fd::AsFd;
use std::os::unix::net::UnixDatagram;
use std::path::Path;

use hanji_engine::terminal::Terminal;
use hanji_holder::carrier::NetworkWatch;
use hanji_holder::programs::helper::{self, Step};
use hanji_holder::serving::{Holder, TAKE_OVER, TRIAL, tell_the_holder, try_the_state};
use hanji_protocol::versions::SPOKEN;

use super::{DiskOfATest, Failure, person, plan, serve, settings_of};

fn try_the_state_at_the_standard_input() -> io::Result<()> {
    let state = io::stdin().as_fd().try_clone_to_owned()?;
    let answer = try_the_state::<Terminal>(state.into());
    writeln!(io::stdout(), "{}", answer.word())
}

fn takes_over() -> Result<(), Failure> {
    serve(Holder::take_over(settings_of(plan()?)?, DiskOfATest))
}

pub fn done_for_a_word() -> Option<Result<(), Failure>> {
    let word = env::args().nth(1)?;
    if let Some(step) = Step::named(&word) {
        let failure = helper::take(
            step,
            || Ok(person()),
            |report| tell_the_holder(report, SPOKEN),
        );
        return Some(Err(Failure::NotStarted(failure)));
    }
    match word.as_str() {
        TRIAL => Some(try_the_state_at_the_standard_input().map_err(Failure::NotTried)),
        TAKE_OVER => Some(takes_over()),
        _ => None,
    }
}

pub fn network_that_changes_at(path: &Path) -> io::Result<NetworkWatch> {
    if path.exists() {
        fs::remove_file(path)?;
    }
    NetworkWatch::over(UnixDatagram::bind(path)?.into())
}
