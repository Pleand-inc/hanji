#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use super::computer::{
    Computer, apps_of_the_computer, apps_of_the_user, entries_of_all_users, entries_of_the_user,
    entry_of_the_start_menu, installed_folder, lines_of, marks_of_the_installed_files,
};
use super::made::Made;
use super::processes::programs_of_hanji;
use crate::stage::{APP, HANJI, HOLDER};

const WHAT_IS_ON_THE_DESKTOPS: &str = "Get-ChildItem \
    ([Environment]::GetFolderPath('Desktop')), ([Environment]::GetFolderPath('CommonDesktopDirectory')) \
    | ForEach-Object { $_.FullName }; exit 0";
const PATHS: &str = "'User', 'Machine' \
    | ForEach-Object { \"$_ $([Environment]::GetEnvironmentVariable('Path', $_))\" }";
const WHAT_STARTS_AT_THE_SIGN_IN: &str = "Get-CimInstance Win32_StartupCommand \
    | ForEach-Object { \"$($_.Location) $($_.Name) $($_.Command)\" } | Sort-Object; \
    Get-ChildItem ([Environment]::GetFolderPath('Startup')), \
    ([Environment]::GetFolderPath('CommonStartup')) | ForEach-Object { $_.FullName }; \
    Get-ScheduledTask | ForEach-Object { \"$($_.TaskPath)$($_.TaskName)\" } | Sort-Object";

fn what_an_installation_leaves_alone() -> [Vec<String>; 3] {
    [WHAT_IS_ON_THE_DESKTOPS, PATHS, WHAT_STARTS_AT_THE_SIGN_IN].map(lines_of)
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn a_first_installation_puts_the_seven_files_into_the_folder_of_the_user_and_nothing_elsewhere() {
    let computer = Computer::without_hanji("first");
    let made = Made::of_this_run();
    let before = what_an_installation_leaves_alone();
    let [_, paths, starts] = &before;
    assert_eq!(paths.len(), 2);
    assert_ne!(*starts, Vec::<String>::new());

    computer.installs(&made);

    assert_eq!(programs_of_hanji(), Vec::<String>::new());
    let files = marks_of_the_installed_files();
    assert_eq!(files.len(), 7);
    assert_eq!(files, made.marks());
    let folders = fs::read_dir(installed_folder()).unwrap();
    assert!(
        folders
            .map(Result::unwrap)
            .all(|entry| entry.path().is_file())
    );
    assert_eq!(apps_of_the_user(), [format!("hanji {}", made.version())]);
    assert_eq!(apps_of_the_computer(), Vec::<String>::new());
    assert_eq!(entries_of_all_users(), Vec::<PathBuf>::new());
    assert_eq!(what_an_installation_leaves_alone(), before);
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn the_one_entry_of_the_start_menu_opens_the_programs_of_the_installed_folder() {
    let made = Made::of_this_run();
    let mut computer = Computer::with_the_installed("entry", &made);
    computer.installs(&made);
    assert_eq!(entries_of_the_user(), [entry_of_the_start_menu()]);

    let mut tab = computer.opens_hanji();
    tab.until_it_shows_a_prompt();

    let programs = computer.person.programs_that_run();
    let names: Vec<&str> = programs.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, [APP, HOLDER, HANJI]);
    assert_eq!(programs_of_hanji().len(), names.len());
}
