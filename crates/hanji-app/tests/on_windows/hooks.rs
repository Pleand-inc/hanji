#![cfg(test)]

use std::env;
use std::path::PathBuf;

use hanji_app::holder::installation::Installation;

fn command_of_the_hooks_for(folder: &str) -> String {
    let installation = Installation::in_a_folder(PathBuf::from(folder), PathBuf::new());
    let whole = installation.with_the_whole_path_of_its_folder().unwrap();
    whole.command_that_reports_a_session()
}

#[test]
fn a_quote_in_the_folder_is_written_for_the_single_quotes_of_a_posix_shell() {
    assert_eq!(
        command_of_the_hooks_for(r"C:\work\it's here"),
        r#""$HANJI_HOLDER" report --folder 'C:\work\it'\''s here' --home "$HOME""#
    );
}

#[test]
fn a_folder_that_is_named_from_the_folder_of_the_app_is_written_whole() {
    let named = env::current_dir().unwrap().join("data");

    assert_eq!(
        command_of_the_hooks_for("data"),
        format!(
            "\"$HANJI_HOLDER\" report --folder '{}' --home \"$HOME\"",
            named.display()
        )
    );
}
