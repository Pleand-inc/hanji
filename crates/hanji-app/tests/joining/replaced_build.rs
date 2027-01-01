#![cfg(test)]

use std::env::temp_dir;
use std::fs;
use std::path::Path;
use std::process;

use hanji_app::menus::MenuItem;
use hanji_protocol::terminal::{State, Status, StatusRecord, Terminal};

use crate::english_system::{AppOnAnEnglishSystem, PICTURE, holds};
use crate::holder_of_a_test::terminal;
use crate::world::World;

const CHOSEN: u8 = 9;
const CONFIGURATION_OF_THE_USER: &str = "(set-options! :new-tab-folder \"~/\")
     (define-part :agent-list (lambda (view) (row (text \"내 설정\"))))";
const CONFIGURATION_OF_THE_NEW_BUILD: &str =
    "(define-part :agent-list (lambda (view) (row (text \"새 기본값\"))))";

fn put_a_build(bundle: &Path, (program, configuration): (&[u8], &str)) {
    let resources = bundle.join("Contents/Resources/configuration");
    let programs = bundle.join("Contents/MacOS");
    fs::create_dir_all(&resources).unwrap();
    fs::create_dir_all(&programs).unwrap();
    fs::write(resources.join("init.scm"), configuration).unwrap();
    fs::write(programs.join("hanji-app"), program).unwrap();
}

#[test]
fn the_default_configuration_is_that_of_the_running_build_after_a_new_one_was_installed() {
    let home = temp_dir().join(format!("hb-{}", process::id()));
    let of_the_user = home.join(".config/hanji");
    fs::create_dir_all(&of_the_user).unwrap();
    fs::write(of_the_user.join("init.scm"), CONFIGURATION_OF_THE_USER).unwrap();
    let bundle = home.join("Hanji.app");
    put_a_build(&bundle, (&[], ""));
    let program = bundle.join("Contents/MacOS/hanji-app");
    fs::copy(env!("CARGO_BIN_EXE_hanji-app"), &program).unwrap();
    let mut app = AppOnAnEnglishSystem::started_from(&program, home.clone());
    app.wait_until_the_last(PICTURE, &["내 설정"]);
    app.holder.set_the_terminal(Terminal {
        records: vec![StatusRecord {
            status: Status::Error,
            ..World::record()
        }],
        ..terminal(10, State::Running)
    });

    fs::rename(&bundle, home.join("aside")).unwrap();
    put_a_build(&bundle, (b"another build", CONFIGURATION_OF_THE_NEW_BUILD));
    fs::remove_dir_all(home.join("aside")).unwrap();
    let item = MenuItem::UseTheDefaultConfiguration.number();
    app.tell(CHOSEN, &item.to_le_bytes());
    app.wait_until_the_last(PICTURE, &["탭 1", "✕"]);
    let picture = app.last(PICTURE).unwrap();
    assert!(!holds(picture, "내 설정"));
    assert!(!holds(picture, "새 기본값"));
}
