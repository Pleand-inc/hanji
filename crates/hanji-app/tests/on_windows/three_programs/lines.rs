#![cfg(test)]

use super::person::Person;

#[test]
fn the_lines_are_printed_beside_the_running_app_with_no_window_and_no_other_tab() {
    let mut person = Person::at_the_keyboard("lines-beside-the-app");
    person.stage.runs_cmd_with_the_lines("set font-size 20");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    let programs = person.programs_that_run();

    let mut lines = person.stage.app_in(&person.stage.programs);
    let output = lines.arg("lines").output().unwrap();

    assert!(output.status.success(), "{output:?}");
    let printed = String::from_utf8(output.stdout).unwrap();
    for line in ["set font-size 14", "bind cmd+t new-tab"] {
        assert!(printed.lines().any(|other| other == line), "{printed}");
    }
    assert_eq!(person.programs_that_run(), programs);
    person.types_the_line("echo still-the-one-tab");
    tab.until_it_has_the_line("still-the-one-tab");
    assert_eq!(tab.count_of_the_tabs(), 1);
}
