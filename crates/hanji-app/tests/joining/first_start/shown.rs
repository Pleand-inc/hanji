#![cfg(test)]

use std::fs;

use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_configuration::pipe::told::Told;
use hanji_protocol::tabs::Tab;

use crate::holder_of_a_test::HolderOfATest;
use crate::settings::shown::write_a_file;
use crate::world::{World, tabs};

pub const TITLE: [&str; 2] = ["Claude를 어느 폴더에서", "시작할까요?"];
pub const SENTENCE: &str = "한 번만 고르면 돼요. 새 탭도 이 폴더에서 열려요.";
pub const HOME: &str = "홈 폴더, ~/";
pub const CHOSEN_HOME: &str = "홈 폴더, ~/, 고름";
pub const OTHER: &str = "다른 폴더 고르기…";
pub const TAKE: &str = "시작";

pub fn without_a_chosen_folder(holder: HolderOfATest, files: &[(&str, &str)]) -> World {
    let world = World::unattached_as_shipped(holder);
    fs::remove_dir_all(world.folder.join(".config")).unwrap();
    for file in files {
        write_a_file(&world, *file);
    }
    world
}

pub fn started(mut world: World) -> World {
    world.begin_the_holder();
    world.start_the_app_again();
    world
}

pub fn started_with(tabs: Vec<Tab>, files: &[(&str, &str)]) -> World {
    started(without_a_chosen_folder(HolderOfATest::with(tabs), files))
}

pub fn that_asks(count_of_the_tabs: u64) -> World {
    let world = started_with(tabs(count_of_the_tabs), &[]);
    assert!(stands(&world));
    world
}

pub fn that_asks_after_tabs_in(last_first: &[&str], count_of_the_tabs: u64) -> World {
    let holder = HolderOfATest::with(tabs(count_of_the_tabs));
    let world = without_a_chosen_folder(holder, &[]);
    fs::write(world.folder.join("h/folders"), format!("{last_first:?}")).unwrap();
    let world = started(world);
    assert!(stands(&world));
    world
}

pub fn stands(world: &World) -> bool {
    world.labels().starts_with(&TITLE)
}

pub fn offered(world: &World) -> Vec<&str> {
    let labels = world.labels().into_iter();
    labels
        .skip_while(|label| *label != SENTENCE)
        .skip(1)
        .take_while(|label| *label != OTHER)
        .collect()
}

pub fn reads_the_files_again(world: &mut World) {
    world.tell(Told::OfTheOtherWindow(
        ConfigurationOfAWindow::ReadsTheFilesAgain,
    ));
}
