#![cfg(test)]

use std::env;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, SystemTime};

use hanji_protocol::closing::Reason;

use crate::disk::{SECRET, some_file_holds};
use crate::newer::{
    a_new_version_takes_over, asks_for_a_handover, count_of, is_refused_with, lies_ready,
    lies_ready_and_acts, world_with_a_state_larger_than_its_disk,
};
use crate::plan::{
    NO_STATE_GETS_WRITTEN, STATE_IS_WRITTEN_IN_PART, TITLE_OF_A_SCREEN_THAT_IS_NEVER_WRITTEN,
};
use crate::viewer::Viewer;
use crate::world::{HandoverStep, World, wait_until};

const BEGIN_OF_THE_NAME_OF_A_WORLD: &str = "hs-";
const LINES_OF_MORE_THAN_A_SCREEN: usize = 40;
const LINES_OF_MORE_THAN_THE_KERNEL_HOLDS: usize = 1_000;
const LONGER_THAN_A_HANDOVER: Duration = Duration::from_secs(11);

fn world_with_a_secret(name: &str) -> (World, Viewer) {
    let world = World::named(name);
    let mut viewer = world.viewer();
    let line = format!("{SECRET}\n");
    let shows = viewer.opens_lines("exec cat").agent;
    let reads_nothing = viewer
        .opens_lines("stty raw -echo; echo quiet; exec sleep 600")
        .agent;
    viewer.shows(&[shows, reads_nothing]);
    viewer.until_it_shows(reads_nothing, "quiet");
    viewer.types(shows, &line.repeat(LINES_OF_MORE_THAN_A_SCREEN));
    viewer.until_it_shows(shows, SECRET);
    viewer.types(
        reads_nothing,
        &line.repeat(LINES_OF_MORE_THAN_THE_KERNEL_HOLDS),
    );
    viewer.ping();
    (world, viewer)
}

fn is_of_a_world(path: &Path) -> bool {
    path.file_name().is_some_and(|name| {
        name.to_string_lossy()
            .starts_with(BEGIN_OF_THE_NAME_OF_A_WORLD)
    })
}

fn a_file_changed_since_holds_the_secret((folder, begin): (&Path, SystemTime)) -> bool {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries.map(|entry| entry.path()).any(|path| {
        let Ok(about) = fs::symlink_metadata(&path) else {
            return false;
        };
        if about.modified().is_ok_and(|changed| changed < begin) {
            return false;
        }
        if about.is_dir() {
            return !is_of_a_world(&path) && a_file_changed_since_holds_the_secret((&path, begin));
        }
        about.is_file()
            && fs::read(path).is_ok_and(|bytes| {
                bytes
                    .windows(SECRET.len())
                    .any(|window| window == SECRET.as_bytes())
            })
    })
}

fn has_no_trace(world: &World) {
    assert!(!some_file_holds(&world.base, SECRET));
    let begin = fs::metadata(&world.base).unwrap().created().unwrap();
    let temporary = env::temp_dir();
    assert!(!a_file_changed_since_holds_the_secret((&temporary, begin)));
}

fn asks_while_no_state_gets_written(world: &World) -> Viewer {
    lies_ready(world);
    world.holds(NO_STATE_GETS_WRITTEN);
    let before = count_of(&HandoverStep::Asked, world);
    let asker = asks_for_a_handover(world);
    wait_until("a handover that was asked for", || {
        count_of(&HandoverStep::Asked, world) > before
    });
    asker
}

#[test]
fn a_handover_and_a_failed_trial_leave_nothing_that_was_shown_or_typed() {
    let (mut world, _viewer) = world_with_a_secret("trace-of-two");
    a_new_version_takes_over(&world);
    has_no_trace(&world);
    lies_ready_and_acts(&world, "exit 1", ":");
    is_refused_with(&world, Reason::TrialFailed);
    has_no_trace(&world);
    world.kill();
    has_no_trace(&world);
}

#[test]
fn a_handover_that_is_broken_off_leaves_nothing_that_was_shown_or_typed() {
    let (mut world, mut viewer) = world_with_a_secret("trace-broken");

    let mut asker = asks_while_no_state_gets_written(&world);
    world.time_passes(LONGER_THAN_A_HANDOVER);
    world.holds_no_more(NO_STATE_GETS_WRITTEN);
    assert_eq!(asker.until_it_is_closed(), Some(Reason::HandoverTimedOut));
    has_no_trace(&world);

    fs::set_permissions(&world.plan.folder, Permissions::from_mode(0o500)).unwrap();
    is_refused_with(&world, Reason::StateNotWritten);
    fs::set_permissions(&world.plan.folder, Permissions::from_mode(0o700)).unwrap();
    has_no_trace(&world);

    lies_ready_and_acts(&world, "rm \"$0\"", ":");
    is_refused_with(&world, Reason::NewVersionMissing);
    has_no_trace(&world);

    viewer.opens_lines(&format!(
        "printf '\\033]2;{TITLE_OF_A_SCREEN_THAT_IS_NEVER_WRITTEN}\\007'; exec cat"
    ));
    viewer.until("the title", |viewer| {
        viewer
            .terminals
            .values()
            .any(|told| told.title.as_deref() == Some(TITLE_OF_A_SCREEN_THAT_IS_NEVER_WRITTEN))
    });
    lies_ready(&world);
    let _asker = asks_for_a_handover(&world);
    wait_until("a state that is written in part", || {
        world.base.join(STATE_IS_WRITTEN_IN_PART).exists()
    });
    has_no_trace(&world);
    world.kill();
    has_no_trace(&world);
}

#[test]
fn a_state_whose_disk_was_full_before_its_end_leaves_nothing_that_was_shown() {
    let (world, _viewer) = world_with_a_state_larger_than_its_disk("trace-disk-full");
    lies_ready(&world);
    is_refused_with(&world, Reason::StateNotWritten);
    has_no_trace(&world);
}
