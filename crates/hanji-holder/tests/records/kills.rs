#![cfg(test)]

use std::env;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use hanji_holder::records::{News, Records, SystemDisk};

use crate::holder::{found_in, holder_over, news_until, records_of, tab};
use crate::room::Room;

const FOLDER_OF_THE_CHILD: &str = "HANJI_TEST_FOLDER_OF_A_HOLDER_TO_KILL";
const FIRST_CHANGE_IS_SAVED: &str = "the first change is saved";
const MOST_TABS: u64 = 5;

fn records_after_change(change: u64) -> Records {
    let count = change % MOST_TABS + 1;
    let name = format!("change {change}");
    Records {
        highest_tab_number: change,
        ..records_of((1..=count).map(|number| tab(number, &name)).collect())
    }
}

#[test]
fn a_holder_that_a_test_kills_changes_its_tabs_without_end() {
    let Some(folder) = env::var_os(FOLDER_OF_THE_CHILD).map(PathBuf::from) else {
        return;
    };
    let mut keeping = holder_over(SystemDisk, &folder);
    let first = next_change_that_no_tab_is_numbered_above(&found_in(&folder).records);
    let begun = Instant::now();
    for change in first.. {
        if begun.elapsed() > Duration::from_mins(1) {
            return;
        }
        let now = Instant::now();
        keeping.change_tabs_before_an_answer(records_after_change(change), now);
        news_until(&mut keeping, now, |news| {
            matches!(news, News::Settled { .. })
        });
        if change == first {
            eprintln!("{FIRST_CHANGE_IS_SAVED}");
        }
    }
}

fn next_change_that_no_tab_is_numbered_above(records: &Records) -> u64 {
    (records.highest_tab_number + 1).max(MOST_TABS)
}

fn holder_to_kill(folder: &std::path::Path) -> Child {
    Command::new(env::current_exe().unwrap())
        .args(["--exact", "--nocapture"])
        .arg("kills::a_holder_that_a_test_kills_changes_its_tabs_without_end")
        .env(FOLDER_OF_THE_CHILD, folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

#[test]
fn a_holder_that_is_killed_at_a_hundred_moments_leaves_the_tabs_of_one_change() {
    let room = Room::for_the_test("hundred-kills");
    for moment in 0..100 {
        let mut child = holder_to_kill(room.path());
        let told = BufReader::new(child.stderr.take().unwrap())
            .lines()
            .map_while(Result::ok)
            .any(|line| line.contains(FIRST_CHANGE_IS_SAVED));
        thread::sleep(Duration::from_micros(moment * 197));
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(told);

        let next = found_in(room.path());
        assert_eq!(next.set_aside, None);
        let change: u64 = next
            .records
            .tabs
            .first()
            .and_then(|tab| tab.given_name.as_deref()?.strip_prefix("change "))
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(next.records.tabs, records_after_change(change).tabs);
        assert!(
            (change..=change + 1).contains(&next.records.highest_tab_number),
            "moment {moment} change {change} highest {}",
            next.records.highest_tab_number
        );
    }
    assert!(fs::exists(room.at("records.json")).unwrap());
}
