#![cfg(test)]

use crate::descriptors::has_its_terminal_three_times_and_nothing_else;
use crate::world::World;

const OTHER_TERMINALS: usize = 20;
const OTHER_VIEWERS: usize = 2;
const LIMIT_OF_OPEN_FILES_AND_IGNORED_SIGNALS: &str =
    "-S -n 256; trap '' HUP INT QUIT PIPE ALRM USR1 USR2 TSTP TTIN TTOU";
const IGNORED_BY_PERL_ITSELF: &str = "FPE";
const LINES_THAT_TELL_THE_SIGNALS_AND_THE_LIMIT: &str = r#"
    /usr/bin/perl -MPOSIX -e '
        my $blocked = POSIX::SigSet->new;
        sigprocmask(SIG_BLOCK, POSIX::SigSet->new, $blocked);
        print join(" ", "ignored", grep { $SIG{$_} eq "IGNORE" } sort keys %SIG), "\n";
        print join(" ", "blocked", grep { $blocked->ismember($_) } 1 .. 31), "\n";
    '
    echo "files $(ulimit -n)"
    exec cat"#;
const TWO_DESCRIPTORS_OF_THE_STARTER: &str = "-S -n 256; exec 7</dev/null 8>/dev/null";

#[test]
fn a_program_has_its_terminal_alone_and_no_signal_and_no_limit_of_the_holder() {
    let mut world = World::planned("what-it-has");
    world.limit_of_open_files = Some(LIMIT_OF_OPEN_FILES_AND_IGNORED_SIGNALS);
    world.start();
    let mut viewer = world.viewer();
    let mut others = (0..OTHER_VIEWERS)
        .map(|_| world.viewer())
        .collect::<Vec<_>>();
    for _ in 0..OTHER_TERMINALS {
        viewer.opens(&["/bin/cat"]);
    }
    let agent = viewer
        .opens_lines(LINES_THAT_TELL_THE_SIGNALS_AND_THE_LIMIT)
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "files");
    viewer.ping();
    let rows = &viewer.picture(agent).rows;
    let ignored = format!("ignored {IGNORED_BY_PERL_ITSELF}");
    assert_eq!(rows[..3], [ignored.as_str(), "blocked", "files 256"]);
    let program = *world.programs_that_ran().last().unwrap();
    has_its_terminal_three_times_and_nothing_else(program);
    for other in &mut others {
        other.ping();
    }
}

#[test]
fn a_program_has_no_descriptor_that_the_holder_was_started_with() {
    let mut world = World::planned("of-the-starter");
    world.limit_of_open_files = Some(TWO_DESCRIPTORS_OF_THE_STARTER);
    world.start();
    let mut viewer = world.viewer();
    let agent = viewer.opens_lines("echo runs; exec cat").agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "runs");
    let program = *world.programs_that_ran().last().unwrap();
    has_its_terminal_three_times_and_nothing_else(program);
}
