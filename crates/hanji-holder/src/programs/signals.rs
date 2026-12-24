use std::io;

use rustix::process::{Pid, Signal, kill_process, kill_process_group, test_kill_process_group};
use signal_hook::consts::FORBIDDEN;
use signal_hook::iterator::Signals;
use signal_hook::low_level::emulate_default_handler;

const EVERY_SIGNAL: std::ops::RangeInclusive<i32> = 1..=31;

pub fn reaches_the_group(group: Pid, signal: Signal) -> bool {
    kill_process_group(group, signal).is_ok()
}

pub fn reaches_the_program(process: Pid, signal: Signal) -> bool {
    reaches_the_group(process, signal) || kill_process(process, signal).is_ok()
}

pub fn is_there(group: Pid) -> bool {
    test_kill_process_group(group).is_ok()
}

pub struct CaughtUntilExec(Signals);

impl CaughtUntilExec {
    pub fn begin() -> io::Result<Self> {
        Signals::new(EVERY_SIGNAL.filter(|signal| !FORBIDDEN.contains(signal))).map(Self)
    }

    pub fn act_on_those_that_came(&mut self) -> io::Result<()> {
        self.0.pending().try_for_each(emulate_default_handler)
    }
}
