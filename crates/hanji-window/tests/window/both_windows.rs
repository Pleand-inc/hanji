#![cfg(test)]

use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_window::both_windows::{OtherWindow, arguments_of_the_quick_terminal};

const DEFAULT_CONFIGURATION: &str = "--default-configuration";

fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn the_quick_terminal_gets_the_arguments_of_hanji_and_its_own() {
    for of_hanji in [
        words(&["--folder", "a-folder"]),
        words(&[DEFAULT_CONFIGURATION, "--folder", "a-folder"]),
    ] {
        assert_eq!(
            arguments_of_the_quick_terminal(&of_hanji, false),
            ["--folder", "a-folder", "--quick-terminal"]
        );
        assert_eq!(
            arguments_of_the_quick_terminal(&of_hanji, true),
            [
                "--folder",
                "a-folder",
                "--quick-terminal",
                DEFAULT_CONFIGURATION
            ]
        );
    }
}

#[test]
fn the_default_is_in_force_from_a_start_with_its_argument() {
    for (arguments, is_in_force) in [(words(&[]), false), (words(&[DEFAULT_CONFIGURATION]), true)] {
        let both = OtherWindow::of_each_of_both(&arguments);
        assert_eq!(
            both.map(|end| end.is_the_default_in_force()),
            [is_in_force; 2]
        );
    }
}

#[test]
fn both_ends_know_the_configuration_that_one_of_them_told() {
    let changes = [
        (ConfigurationOfAWindow::IsTheDefault, true),
        (ConfigurationOfAWindow::ReadsTheFilesAgain, true),
        (ConfigurationOfAWindow::IsThatOfTheFiles, false),
        (ConfigurationOfAWindow::ReadsTheFilesAgain, false),
    ];
    let [mut of_the_main, mut of_the_quick_terminal] = OtherWindow::of_each_of_both(&[]);
    for (configuration, is_the_default) in changes {
        of_the_main.tell(configuration);
        assert_eq!(of_the_main.is_the_default_in_force(), is_the_default);
        assert_eq!(of_the_quick_terminal.told(), Some(configuration));
        assert_eq!(
            of_the_quick_terminal.is_the_default_in_force(),
            is_the_default
        );
        assert_eq!(of_the_main.told(), None);
    }
    of_the_quick_terminal.tell(ConfigurationOfAWindow::IsTheDefault);
    assert_eq!(
        of_the_main.told(),
        Some(ConfigurationOfAWindow::IsTheDefault)
    );
    assert_eq!(of_the_quick_terminal.told(), None);
}
