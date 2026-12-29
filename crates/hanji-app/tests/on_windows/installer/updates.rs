#![cfg(test)]

use std::fs;

use super::computer::{
    Computer, folder_of_the_replaced, installed_folder, marks_of_the_installed_files,
};
use super::made::{Made, Marks, marks_of_the_files_in};
use super::processes::{count_of_cmd_in, holder_and_its_programs, programs_of_hanji};
use crate::stage::{APP, HANJI, HOLDER, put_the_programs_into};
use crate::window::Window;

const FILES_OF_A_HOLDER_WITH_A_TAB: [&str; 3] = [HOLDER, "conpty.dll", "OpenConsole.exe"];
const TELLS_ITS_PLACE: &str = "echo {\"place\": \"shop\"}| \"%HANJI_HOLDER%\" tell";

fn those_of_a_holder_with_a_tab(mut marks: Marks) -> Marks {
    marks.retain(|name, _| FILES_OF_A_HOLDER_WITH_A_TAB.contains(&name.as_str()));
    marks
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn a_tab_runs_on_through_an_update_and_the_next_window_is_the_new_version_with_that_tab() {
    let before = Made::of_this_run();
    let mut computer = Computer::with_the_installed("updated", &before);
    computer.opens_hanji_and_prints("before-the-update");
    computer.person.closes_the_window();
    let holder = computer.holder();
    let running = holder_and_its_programs(&holder);
    assert_eq!(count_of_cmd_in(&running), 1, "{running:?}");

    let after = Made::of_a_higher_version();
    computer.installs(&after);
    let mut tab = computer.opens_hanji();

    tab.until_it_has_the_line("before-the-update");
    assert_eq!(computer.holder(), holder);
    assert_eq!(holder_and_its_programs(&holder), running);
    assert_eq!(marks_of_the_installed_files(), after.marks());
    let programs = computer.person.programs_that_run();
    for name in [HANJI, APP] {
        assert!(
            programs.iter().any(|(program, _)| program == name),
            "{programs:?}"
        );
    }
    assert_eq!(
        marks_of_the_files_in(&folder_of_the_replaced().join("1")),
        those_of_a_holder_with_a_tab(before.marks())
    );
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn a_holder_and_its_tab_run_on_through_two_updates() {
    let mut computer = Computer::with_the_installed("twice", &Made::of_this_run());
    computer.opens_hanji_and_prints("before-both-updates");
    computer.person.closes_the_window();
    let holder = computer.holder();
    let running = holder_and_its_programs(&holder);
    assert_eq!(count_of_cmd_in(&running), 1, "{running:?}");

    let third = Made::of_a_lower_version();
    for made in [&Made::of_a_higher_version(), &third] {
        computer.installs(made);
    }

    assert_eq!(holder_and_its_programs(&holder), running);
    assert_eq!(marks_of_the_installed_files(), third.marks());
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn an_open_window_goes_on_through_an_update_and_its_holder_opens_tabs_and_takes_places() {
    let mut computer = Computer::with_the_installed("open", &Made::of_this_run());
    let mut tab = computer.opens_hanji_at_a_prompt();
    let programs = programs_of_hanji();
    assert_eq!(programs.len(), 3, "{programs:?}");
    let holder = computer.holder();

    computer.installs(&Made::of_a_higher_version());

    computer.person.comes_back_to_the_window();
    computer.person.types_the_line("echo after-the-update");
    tab.until_it_has_the_line("after-the-update");
    assert_eq!(programs_of_hanji(), programs);

    tab.until_it_shows_a_prompt();
    computer.person.types_the_line(TELLS_ITS_PLACE);
    tab.until_its_place_is("shop");
    tab.until_it_shows_a_prompt();
    computer
        .person
        .types_the_line("echo ended-with-%errorlevel%");
    tab.until_it_has_the_line("ended-with-0");

    computer.person.opens_a_tab(1);
    let running = holder_and_its_programs(&holder);
    assert_eq!(count_of_cmd_in(&running), 2, "{running:?}");
    assert_eq!(programs_of_hanji(), programs);
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn an_installed_hanji_attaches_to_a_holder_that_runs_from_another_folder() {
    let mut computer = Computer::without_hanji("elsewhere");
    let elsewhere = computer.person.stage.room.at("elsewhere");
    put_the_programs_into(&elsewhere);
    let mut window = Window::opened_by(computer.person.stage.app_in(&elsewhere));
    window.until_it_shows_a_prompt();
    window.types_the_line("echo of-the-other-folder");
    window.until_it_shows_the_line("of-the-other-folder");
    window.closes().unwrap();
    let holder = computer.holder();
    let running = holder_and_its_programs(&holder);

    computer.installs(&Made::of_this_run());
    let mut tab = computer.opens_hanji();

    tab.until_it_has_the_line("of-the-other-folder");
    assert_eq!(computer.holder(), holder);
    assert_eq!(holder_and_its_programs(&holder), running);
    assert_eq!(
        computer.person.stage.program_of_the_holder(),
        fs::canonicalize(elsewhere.join(HOLDER)).unwrap()
    );
    assert!(installed_folder().join(HOLDER).is_file());
}
