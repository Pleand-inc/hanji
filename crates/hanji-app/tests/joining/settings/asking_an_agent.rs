#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::told::Told;
use hanji_protocol::tabs::{Opening, TabChange};

use super::shown::{are_open, opened_with, path_of_the_file, press_in};
use crate::typing::changes;
use crate::world::{World, tabs};

const CODEX: &str = r#"
(set-options!
  :new-tab-command '("codex")
  :new-tab-resume-command '("codex" "resume" "{session}"))"#;
const WAYS: [fn(&mut World); 2] = [
    |world| press_in(world, "에이전트에게 맡기기", "열기"),
    |world| {
        let item = MenuItem::AskAnAgentForTheSettings.number();
        world.tell(Told::Chosen(item));
    },
];

fn opening(world: &World) -> Opening {
    let [TabChange::Open(opening)] = changes(world)[..] else {
        panic!("{:?}", changes(world));
    };
    opening.clone()
}

#[test]
fn an_agent_opens_in_the_folder_of_the_configuration_which_has_its_first_file() {
    for ask in WAYS {
        let mut world = opened_with(tabs(1), &[]);
        ask(&mut world);
        let asked = opening(&world);
        assert_eq!(asked.folder, "~/.config/hanji");
        assert_eq!(asked.start.program, "claude");
        assert!(path_of_the_file(&world, "init.scm").exists());

        world.tell_the_tabs(tabs(2));
        world.holder.accept_the_last_with(2);
        world.settle();
        assert!(!are_open(&world));
        assert_eq!(world.shown_tab(), Some(2));
    }
}

#[test]
fn the_agent_starts_and_goes_on_with_the_commands_of_the_options() {
    let mut world = opened_with(tabs(1), &[("init.scm", CODEX)]);
    let [by_its_row, _] = WAYS;
    by_its_row(&mut world);
    let Opening { start, resume, .. } = opening(&world);
    let resume = resume.unwrap();
    assert_eq!([start.program, resume.program], ["codex", "codex"]);
    assert_eq!(resume.arguments, ["resume", "{session}"]);
}
