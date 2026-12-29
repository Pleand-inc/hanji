#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use hanji_protocol::closing::Reason;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::purpose::Purpose;

use crate::disk::SECRET;
use crate::viewer::{Viewer, text_of};
use crate::world::{HOLDER, HandoverStep, World, wait_until, write_program};

pub const STOP: &str = "stop-counting";
pub const MOST_ROWS_READ: u32 = 1_000;
pub const LINES_THAT_TELL_SIGNALS_AND_BYTES: &str =
    "for signal in HUP INT QUIT TERM WINCH CONT USR1 USR2 TTIN TTOU
     do trap \"echo $signal >> $0\" $signal; done
     stty raw -echo; : > $0; printf '\\033[?2004h\\033[?1003hquiet'
     exec 3<&0; cat <&3 >> $0 & while :; do sleep 0.02; done";

const FIRST_LINE_OF_A_SCRIPT: &str = "#!/bin/sh";
const LAST_LINE: &str = "end.";
const FILES_OF_32_KIBIBYTES_AT_MOST: &str = "-f 32; trap '' XFSZ";
const ROWS_OF_MORE_THAN_32_KIBIBYTES: usize = 8_000;

fn place_of_the_present(world: &World) -> PathBuf {
    world.plan.folder.join("hanji-holder")
}

pub fn place_of_the_next(world: &World) -> PathBuf {
    world.plan.folder.join("hanji-holder.next")
}

fn version(in_its_trial: &str, in_the_place: &str) -> String {
    format!(
        "{FIRST_LINE_OF_A_SCRIPT}
case \"$1\" in
--trial) {in_its_trial}
;;
--take-over) {in_the_place}
;;
esac
exec '{HOLDER}' \"$@\"
"
    )
}

pub fn lies_ready(world: &World) {
    fs::copy(HOLDER, place_of_the_next(world)).unwrap();
}

pub fn lies_ready_and_acts(world: &World, in_its_trial: &str, in_the_place: &str) {
    write_program(
        &place_of_the_next(world),
        &version(in_its_trial, in_the_place),
    );
}

pub fn lies_ready_for(world: &World, interpreter: &str, in_its_trial: &str) {
    let text = version(in_its_trial, ":").replacen("/bin/sh", interpreter, 1);
    write_program(&place_of_the_next(world), &text);
}

pub fn world_started_from_its_place(name: &str) -> World {
    let mut world = World::planned(name);
    fs::create_dir_all(&world.plan.folder).unwrap();
    let place = place_of_the_present(&world);
    write_program(&place, &version("exit 9", "exit 9"));
    world.program = place;
    world.start();
    world
}

pub fn world_started_from_a_copy_in_its_place(name: &str) -> World {
    let mut world = World::planned(name);
    fs::create_dir_all(&world.plan.folder).unwrap();
    let place = place_of_the_present(&world);
    fs::copy(HOLDER, &place).unwrap();
    world.program = place;
    world.start();
    world
}

pub fn world_with_a_state_larger_than_its_disk(name: &str) -> (World, Viewer) {
    let mut world = World::planned(name);
    world.limit_of_open_files = Some(FILES_OF_32_KIBIBYTES_AT_MOST);
    world.start();
    let mut viewer = world.viewer();
    let (begin, rest) = SECRET.split_at(SECRET.len() / 2);
    let secret_that_no_command_holds_whole = format!("'{begin}''{rest}'");
    let agent = viewer
        .opens_lines(&format!(
            "yes {secret_that_no_command_holds_whole} | head -n {ROWS_OF_MORE_THAN_32_KIBIBYTES}; echo ready; exec cat"
        ))
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    viewer.ping();
    (world, viewer)
}

pub fn text_in_its_place(world: &World) -> String {
    fs::read_to_string(place_of_the_present(world)).unwrap()
}

pub fn asks_for_a_handover(world: &World) -> Viewer {
    Viewer::over(world.connection(), Purpose::TakeOver)
}

pub fn is_refused_with(world: &World, reason: Reason) {
    assert_eq!(
        asks_for_a_handover(world).until_it_is_closed(),
        Some(reason)
    );
}

pub fn steps_in_the_log(world: &World) -> Vec<HandoverStep> {
    world
        .log()
        .into_iter()
        .filter_map(|line| line.step)
        .collect()
}

pub fn count_of(step: &HandoverStep, world: &World) -> usize {
    steps_in_the_log(world)
        .iter()
        .filter(|other| *other == step)
        .count()
}

pub fn wait_for_the_step(world: &World, step: &HandoverStep) {
    wait_until("a step of a handover", || count_of(step, world) > 0);
}

pub fn takes_over(world: &World) {
    let before = count_of(&HandoverStep::TookOver, world);
    is_refused_with(world, Reason::HandedOver);
    wait_until("a new version that took over", || {
        count_of(&HandoverStep::TookOver, world) > before
    });
}

pub fn a_new_version_takes_over(world: &World) {
    lies_ready(world);
    takes_over(world);
}

pub fn lines_that_count(world: &World) -> String {
    format!(
        "n=0; until [ -e {} ]; do n=$((n+1)); echo \"count $n\"; sleep 0.004; done
         echo {LAST_LINE}; exec cat",
        world.path(STOP)
    )
}

pub fn begins_to_count(world: &World, viewer: &mut Viewer) -> TerminalNumber {
    let agent = viewer.opens_lines(&lines_that_count(world)).agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "count 9");
    agent
}

fn rows_above_the_screen(viewer: &mut Viewer, terminal: TerminalNumber) -> Vec<String> {
    let above = viewer.picture(terminal).first_row();
    let mut texts = Vec::new();
    while let Some(first) = u64::try_from(texts.len()).ok().filter(|next| *next < above) {
        let count = u32::try_from(above - first).unwrap().min(MOST_ROWS_READ);
        let parts = viewer.reads_history(terminal, (first, count)).unwrap();
        texts.extend(parts.iter().flat_map(|part| &part.rows).map(text_of));
        assert!(u64::try_from(texts.len()).unwrap() > first);
    }
    texts
}

pub fn rows_of_all(viewer: &mut Viewer, terminal: TerminalNumber) -> Vec<String> {
    let mut rows = rows_above_the_screen(viewer, terminal);
    rows.extend(viewer.picture(terminal).rows.iter().cloned());
    rows
}

pub fn counted_without_a_gap(world: &World, viewer: &mut Viewer, terminal: TerminalNumber) {
    world.holds(STOP);
    viewer.until_it_shows(terminal, LAST_LINE);
    viewer.ping();
    let counted = rows_of_all(viewer, terminal)
        .iter()
        .filter_map(|row| row.strip_prefix("count ")?.parse().ok())
        .collect::<Vec<usize>>();
    assert_eq!(counted, (1..=counted.len()).collect::<Vec<_>>());
}

pub fn quiet_program(world: &World, viewer: &mut Viewer) -> TerminalNumber {
    let file = world.path("quiet");
    let agent = viewer
        .opens(&["/bin/sh", "-c", LINES_THAT_TELL_SIGNALS_AND_BYTES, &file])
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "quiet");
    viewer.ping();
    agent
}
