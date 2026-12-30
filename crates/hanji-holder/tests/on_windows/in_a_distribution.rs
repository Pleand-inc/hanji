#![cfg(test)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;

use hanji_protocol::answer::Outcome;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::{End, Status};
use hanji_system::distributions::as_this_distribution_names;

use crate::programs::command_interpreter;
use crate::viewer::{Viewer, room};
use crate::world::World;

const FIRST: &str = "hanji-first";
const DEFAULT: &str = "hanji-second";
const STATUS_OF_A_PROGRAM_THAT_A_SHELL_DOES_NOT_FIND: i32 = 127;
const SAYS_THAT_IT_WORKS: &str = r"printf '\033]7501;state=working\033\\'; sleep 600";
const TELLS_A_PLACE_THROUGH_ITS_HOLDER: &str =
    r#"printf '{"place": "shop"}' | "$HANJI_HOLDER" tell --folder "$1"; echo ended-$?; sleep 600"#;
const END_OF_THE_INPUT: &str = "\u{4}";
const PROMPT_BEFORE: &str = "결제를 고쳐 줘";
const PROMPT: &str = "로그인을 고쳐 줘";
const REPORTS_WITH_THE_HOOK: &str = r#"hook=$1; report() { printf '{"session_id": "%s", "prompt": "%s", "cwd": "%s"}' "$1" "$2" "$3" | sh -c "$hook"; echo ended-$?; read -r next; }"#;
const ASKS_WHICH_STATES_COUNT: &str = r#"stty -icanon -echo min 0 time 20; printf '\033]7501;?\033\\\033[c'; sleep 2; answer=$(dd bs=256 count=1 2>/dev/null | tr '\033' '^'); case "$answer" in *'7501;?:states='*) echo answered:yes ;; *) echo answered:no ;; esac; echo "$answer"; sleep 30"#;

fn folder_of_wsl() -> PathBuf {
    command_interpreter().parent().unwrap().to_owned()
}

fn world_with(name: &str, put_into: impl FnOnce(&Path)) -> World {
    let mut world = World::whose_path_is_one_folder(name, put_into);
    let folders = [world.room.at("the-path"), folder_of_wsl()];
    world.has("PATH", env::join_paths(folders).unwrap());
    world.lacks("WSLENV");
    world.start();
    world
}

fn a_tab_prints(name: &str, command: &[&str], lines: &[&str]) {
    let world = world_with(name, |_| {});
    let mut viewer = world.viewer();
    let terminal = viewer.opens(command);
    for line in lines {
        viewer.until_it_has_the_line(terminal, line);
    }
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_program_that_the_distribution_alone_holds_runs_in_it() {
    a_tab_prints("alone", &["uname", "-s"], &["Linux"]);
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn the_program_runs_in_the_default_one_of_two_distributions() {
    let command = ["cat", "/etc/name-of-the-distribution"];
    a_tab_prints("default", &command, &["hanji-second"]);
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn the_arguments_arrive_as_they_were_given() {
    let command = [
        "printf",
        "[%s]",
        "two words",
        "a \"quote\"",
        "$HOME",
        "it's",
        "",
    ];
    let line = "[two words][a \"quote\"][$HOME][it's][]";
    a_tab_prints("arguments", &command, &[line]);
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_program_that_a_file_of_a_login_names_is_found() {
    a_tab_prints("login", &["only-in-the-profile"], &["from-the-profile"]);
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_program_that_a_file_of_an_interactive_shell_names_is_found() {
    let line = "from-the-interactive-file";
    a_tab_prints("interactive", &["only-when-interactive"], &[line]);
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn the_program_is_in_the_folder_of_the_tab() {
    a_tab_prints("folder", &["pwd"], &["/mnt/c/Windows"]);
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_program_inside_has_the_variables_that_hanji_gives() {
    let command = [
        "printenv",
        "COLORTERM",
        "TERM_PROGRAM",
        "TERM_PROGRAM_VERSION",
    ];
    let lines = ["truecolor", "hanji", env!("CARGO_PKG_VERSION")];
    a_tab_prints("variables", &command, &lines);
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_program_inside_tells_a_place_through_the_holder_that_its_variable_names() {
    let world = world_with("telling-from-inside", |_| {});
    let mut viewer = world.viewer();
    let folder = world.folder.to_str().unwrap();
    let command = ["sh", "-c", TELLS_A_PLACE_THROUGH_ITS_HOLDER, "sh", folder];
    let terminal = viewer.opens(&command);
    viewer.until_it_has_the_line(terminal, "ended-0");
    viewer.until("the place of the tab", |viewer| {
        viewer.tab_of(terminal).place == "shop"
    });
}

fn a_report_from_each_folder_gives_its_place(name: &str, folders_and_places: &[(&str, &str)]) {
    let world = world_with(name, |_| {});
    let mut viewer = world.viewer();
    let hook = format!(
        "\"$HANJI_HOLDER\" report --folder '{}' --home \"$HOME\"",
        world.folder.display()
    );
    let first = format!("{REPORTS_WITH_THE_HOOK}; report s0 '{PROMPT_BEFORE}' /work/shop");
    let line = folders_and_places.iter().fold(first, |line, (folder, _)| {
        format!("{line}; report s1 '{PROMPT}' \"{folder}\"")
    });
    let terminal = viewer.opens(&["sh", "-c", &line, "sh", &hook]);
    viewer.until_its_tab_has(terminal, (PROMPT_BEFORE, "shop"));
    for (place, reports) in folders_and_places.iter().map(|(_, place)| place).zip(1..) {
        viewer.until("the end of a report", |viewer| {
            let lines = viewer.lines(terminal);
            lines.iter().filter(|line| *line == "ended-0").count() == reports
        });
        viewer.types(terminal, "\r");
        viewer.until_its_tab_has(terminal, (PROMPT, place));
    }
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_report_from_the_home_folder_of_the_distribution_empties_the_place_text() {
    a_report_from_each_folder_gives_its_place("home-of-the-distribution", &[("$HOME", "")]);
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_report_from_below_the_home_folder_of_the_distribution_gives_the_last_part() {
    let below = [("$HOME/work/fix-login", "fix-login")];
    a_report_from_each_folder_gives_its_place("below-the-home-of-the-distribution", &below);
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn the_home_folder_of_windows_empties_the_place_text_from_inside_and_one_below_it_does_not() {
    let home = env::home_dir().unwrap().to_str().unwrap().to_owned();
    let on_the_drive = home.strip_prefix("C:").unwrap().replace('\\', "/");
    let inside = format!("/mnt/c{on_the_drive}");
    let below = format!("{inside}/work");
    a_report_from_each_folder_gives_its_place(
        "home-of-windows",
        &[(&inside, ""), (&below, "work")],
    );
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_program_that_both_sides_hold_is_the_one_of_windows() {
    let world = world_with("both", |folder| {
        fs::copy(command_interpreter(), folder.join("uname.exe")).unwrap();
    });
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["uname", "/c", "echo from-windows"]);
    viewer.until_it_has_the_line(terminal, "from-windows");
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_program_that_neither_side_holds_is_told_by_the_shell_and_ends_the_tab() {
    let world = world_with("neither", |_| {});
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["nowhere-at-all"]);
    let status = End::Status(STATUS_OF_A_PROGRAM_THAT_A_SHELL_DOES_NOT_FIND);
    assert_eq!(viewer.until_it_ended(terminal), status);
    viewer.until_it_shows(terminal, "not found");
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_state_that_a_program_inside_tells_is_told_to_a_viewer() {
    let world = world_with("state", |_| {});
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["sh", "-c", SAYS_THAT_IT_WORKS]);
    viewer.until_it_reports(terminal, Status::Working);
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_program_inside_that_asks_which_states_count_gets_the_answer() {
    let world = world_with("question", |_| {});
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["sh", "-c", ASKS_WHICH_STATES_COUNT]);
    viewer.until_it_shows(terminal, "answered:");
    viewer.until_it_has_the_line(terminal, "answered:yes");
}

fn makes_the_default_one(name: &str) -> bool {
    let ended = Command::new(folder_of_wsl().join("wsl.exe"))
        .args(["--set-default", name])
        .output();
    ended.is_ok_and(|ended| ended.status.success())
}

struct AnotherDefault;

impl AnotherDefault {
    fn is(name: &str) -> Self {
        let guard = Self;
        assert!(makes_the_default_one(name));
        guard
    }
}

impl Drop for AnotherDefault {
    fn drop(&mut self) {
        let was_set_back = makes_the_default_one(DEFAULT);
        assert!(was_set_back || thread::panicking());
    }
}

impl Viewer {
    fn is_told_after_a_new_size(&mut self, terminal: TerminalNumber) -> Option<String> {
        let wider = room(100, 30);
        self.has_room(terminal, wider);
        self.until("the new size", |viewer| {
            let told = viewer.told_of(terminal);
            told.is_some_and(|told| told.size == Some(wider.size))
        });
        let told = self.told_with_the_distributions_of(terminal);
        told.last().unwrap().1.map(str::to_owned)
    }

    fn until_a_line_ends_with(&mut self, terminal: TerminalNumber, prompt: char) {
        self.until("the prompt of a shell", |viewer| {
            let lines = viewer.lines(terminal);
            lines.iter().any(|line| line.ends_with(prompt))
        });
    }

    fn until_it_has_the_prompt_of_a_distribution(&mut self, terminal: TerminalNumber) {
        self.until_a_line_ends_with(terminal, '#');
    }
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_program_that_windows_lacks_is_told_with_the_name_of_the_default_distribution() {
    let world = world_with("told-default", |_| {});
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cat"]);
    let told = viewer.is_told_after_a_new_size(terminal);
    assert_eq!(told.as_deref(), Some(DEFAULT));
    viewer.types(terminal, END_OF_THE_INPUT);
    viewer.until_it_ended(terminal);
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn another_default_distribution_is_told_from_the_next_start_on() {
    let world = world_with("told-another-default", |_| {});
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["sh"]);
    viewer.until_it_has_the_prompt_of_a_distribution(terminal);
    let _another = AnotherDefault::is(FIRST);

    let told = viewer.is_told_after_a_new_size(terminal);
    assert_eq!(told.as_deref(), Some(DEFAULT));
    viewer.types(terminal, "exit\r");
    viewer.until_it_ended(terminal);
    let told = viewer.told_with_the_distributions_of(terminal);
    assert!(told.iter().all(|(_, name)| *name != Some(FIRST)));

    assert_eq!(viewer.starts_again(terminal), Outcome::Accepted);
    viewer.types(terminal, "cat /etc/name-of-the-distribution\r");
    viewer.until_it_has_the_line(terminal, FIRST);
    let told = viewer.is_told_after_a_new_size(terminal);
    assert_eq!(told.as_deref(), Some(FIRST));
    viewer.types(terminal, "exit\r");
    viewer.until_it_ended(terminal);
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_shell_of_windows_in_which_the_person_enters_a_distribution_is_told_without_one() {
    let world = world_with("told-entered", |_| {});
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe"]);
    viewer.types(terminal, "wsl\r");
    viewer.until_it_has_the_prompt_of_a_distribution(terminal);
    viewer.types(terminal, "cat /etc/name-of-the-distribution\r");
    viewer.until_it_has_the_line(terminal, DEFAULT);
    assert_eq!(viewer.is_told_after_a_new_size(terminal), None);
    assert!(viewer.was_told_no_distribution_of(terminal));
    viewer.types(terminal, "exit\r");
    viewer.until_a_line_ends_with(terminal, '>');
}

#[test]
#[ignore = "runs in the distributions that the workflow of Windows imports"]
fn a_program_inside_opens_a_file_of_a_drive_and_one_of_its_share() {
    let world = world_with("opens-the-files", |_| {});
    let file = world.room.at("a file.txt");
    fs::write(&file, "text-on-the-drive\n").unwrap();
    let whole = fs::canonicalize(&file).unwrap();
    let on_the_drive = whole.to_str().unwrap().strip_prefix(r"\\?\").unwrap();
    assert!(on_the_drive.starts_with(r"C:\"), "{on_the_drive}");
    let of_the_share = format!(r"\\wsl.localhost\{DEFAULT}\etc\name-of-the-distribution");
    let [on_the_drive, inside] = [on_the_drive, &of_the_share]
        .map(|path| as_this_distribution_names(DEFAULT, path).unwrap());

    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["sh"]);
    viewer.until_it_has_the_prompt_of_a_distribution(terminal);
    viewer.types(terminal, &format!("cat '{on_the_drive}' '{inside}'\r"));

    viewer.until_it_has_the_line(terminal, "text-on-the-drive");
    viewer.until_it_has_the_line(terminal, DEFAULT);
}
