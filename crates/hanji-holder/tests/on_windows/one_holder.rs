use crate::world::{World, one_more_holder_for};

#[test]
fn a_second_holder_says_that_one_runs_and_leaves_it_as_it_is() {
    let mut world = World::named("second-holder");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe"]);
    let same = world.folder.clone().into_os_string();
    let mut spelled_otherwise = same.to_ascii_uppercase();
    spelled_otherwise.push(r"\");
    for folder in [same, spelled_otherwise] {
        let told = one_more_holder_for(&folder);
        assert_eq!(told.status.code(), Some(1), "{folder:?}");
        let said = String::from_utf8(told.stderr).unwrap();
        assert!(said.contains("another holder runs"), "{said:?}");
    }
    viewer.types(terminal, "echo still-%OS%\r");
    viewer.until_it_has_the_line(terminal, "still-Windows_NT");
    let number = viewer.tabs.unwrap()[0].number;
    world.end();
    world.start();
    let tabs = world.viewer().tabs.unwrap();
    let numbers = tabs.iter().map(|tab| tab.number).collect::<Vec<_>>();
    assert_eq!(numbers, [number]);
}

#[test]
fn holders_of_two_folders_run_beside_each_other() {
    let worlds = ["one-folder", "another-folder"].map(World::named);
    for world in &worlds {
        let mut viewer = world.viewer();
        viewer.opens(&["cmd.exe"]);
        assert_eq!(viewer.tabs.unwrap().len(), 1);
    }
}
