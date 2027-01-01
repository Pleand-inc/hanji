#![cfg(test)]

use hanji_protocol::tabs::{Opening, TabChange};
use hanji_protocol::viewer::FromViewer;

use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::pressed_keys::command;

const CODEX_IN_WORK: &str = r#"(set-options! :relay "relay.example.org"
              :new-tab-folder "~/work" :new-tab-command '("codex"))"#;

fn openings_in(heard: &[FromViewer]) -> Vec<&Opening> {
    heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::ChangeTabs(asked) = message
                && let TabChange::Open(opening) = &asked.change
            {
                Some(opening)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn the_other_computer_is_asked_for_the_folder_and_the_command_of_this_viewer() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.removes_the_files_of_the_person();
    others
        .world
        .write_the_configuration_of_the_user(CODEX_IN_WORK);
    others.start_the_app_again();
    others.attach_to(AT_WORK);
    others.world.forget();
    others.world.press_and_let_go(command("t"));
    others.wait_until("a request at the other computer", |others| {
        !openings_in(&others.computer(AT_WORK).holder.heard).is_empty()
    });
    let asked: Vec<(&str, &str)> = openings_in(&others.computer(AT_WORK).holder.heard)
        .into_iter()
        .map(|opening| (opening.folder.as_str(), opening.start.program.as_str()))
        .collect();
    assert_eq!(asked, [("~/work", "codex")]);
    let none: [&Opening; 0] = [];
    assert_eq!(openings_in(&others.world.holder.heard), none);
}
