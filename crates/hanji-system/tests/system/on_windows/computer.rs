use std::env;
use std::thread;
use std::time::Duration;

use hanji_system::{Person, name_of_this_computer, time_with_the_sleep};

const A_WHILE: Duration = Duration::from_millis(200);
const LEAST_THAT_PASSED: Duration = Duration::from_millis(100);

#[test]
fn the_computer_has_the_name_that_windows_gives_it() {
    assert_eq!(name_of_this_computer(), env::var("COMPUTERNAME").unwrap());
}

#[test]
fn the_time_goes_on() {
    let before = time_with_the_sleep();
    thread::sleep(A_WHILE);
    assert!(time_with_the_sleep() >= before + LEAST_THAT_PASSED);
}

#[test]
fn the_person_has_a_name_a_home_folder_and_a_shell() {
    let person = Person::of_the_user_database().unwrap();
    assert_eq!(person.name, env::var("USERNAME").unwrap());
    assert!(person.home.is_dir());
    assert!(person.shell.is_file());
}
