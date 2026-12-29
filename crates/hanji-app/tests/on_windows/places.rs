#![cfg(test)]

use crate::stage::Stage;
use crate::window::Window;

#[test]
fn without_a_folder_the_files_are_in_the_local_data_and_the_first_tab_runs_what_the_user_chose() {
    let mut stage = Stage::named("places");
    stage.folder = stage.room.at("local").join("hanji");

    let mut window = Window::opened_by(stage.app_in(&stage.programs));

    window.until_it_shows_a_prompt();
    assert!(stage.file_of_the_pipe().is_file());
    let logs = stage.folder.join("logs");
    assert!(logs.join("holder.log").is_file());
    assert!(logs.join("configuration.log").is_file());
}
