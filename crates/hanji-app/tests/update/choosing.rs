#![cfg(test)]

use std::fs;

use crate::world::{App, World, files_in, name_of_the_package, text_of};

const RELEASES: &str = "https://github.com/Pleand-inc/hanji/releases";

#[test]
fn the_newest_release_is_installed_when_it_is_newer_and_each_step_is_told() {
    let world = World::with("newest", "0.8.0");
    world.release("0.10.0");
    let said = world.update_hearing(&[], |line| {
        let is_after_the_change = !line.ends_with("있어요") || line.contains("탭은");
        let version = if is_after_the_change {
            "0.10.0"
        } else {
            "0.8.0"
        };
        assert_eq!(world.installed_version(), version, "{line}");
    });
    said.assert_done();
    assert_eq!(
        said.lines,
        [
            "0.10.0 버전을 받고 있어요",
            "0.10.0 버전을 설치하고 있어요",
            "hanji를 0.10.0 버전으로 바꿨어요",
            "hanji를 종료했다가 다시 열면 0.10.0 버전으로 열려요. 탭은 그대로 있어요",
        ]
    );
    assert_eq!(
        world.asked(),
        [
            format!("{RELEASES}/latest/download/SHA256SUMS"),
            format!("{RELEASES}/download/v0.10.0/hanji-setup-0.10.0.pkg"),
        ]
    );
    world.assert_that_nothing_is_left();
}

#[test]
fn without_a_newer_release_nothing_but_the_checksums_is_downloaded() {
    for in_use in ["0.8.0", "0.9.0"] {
        let world = World::with(&format!("not-newer-{in_use}"), in_use);
        world.release("0.8.0");
        let said = world.update(&[]);
        said.assert_done();
        assert_eq!(
            said.lines,
            [format!("지금 쓰는 {in_use} 버전보다 새 버전이 없어요")]
        );
        assert_eq!(world.installed_version(), in_use);
        assert_eq!(
            world.asked(),
            [format!("{RELEASES}/latest/download/SHA256SUMS")]
        );
        world.assert_that_nothing_is_left();
    }
}

#[test]
fn a_named_version_is_installed_whether_it_is_lower_or_higher() {
    let mut world = World::with("named", "0.8.0");
    world.release("0.7.0");
    world.release("0.9.0");
    world.release("0.10.0");
    let higher = world.update(&["0.9.0"]);
    higher.assert_done();
    assert_eq!(world.installed_version(), "0.9.0");
    assert_eq!(
        higher.lines.last().unwrap(),
        "hanji를 종료했다가 다시 열면 0.9.0 버전으로 열려요. 탭은 그대로 있어요"
    );
    world.uses("0.9.0");
    let lower = world.update(&["0.7.0"]);
    lower.assert_done();
    assert_eq!(world.installed_version(), "0.7.0");
    assert_eq!(
        lower.lines.last().unwrap(),
        "탭을 맡은 프로그램은 0.9.0 버전 그대로예요"
    );
}

#[test]
fn the_version_in_use_is_named_and_nothing_is_downloaded() {
    let world = World::with("in-use", "0.8.0");
    world.release("0.8.0");
    let said = world.update(&["0.8.0"]);
    said.assert_done();
    assert_eq!(said.lines, ["이미 0.8.0 버전을 쓰고 있어요"]);
    world.assert_that_nothing_was_asked();
}

#[test]
fn a_version_without_a_release_is_told() {
    let world = World::with("no-release", "0.8.0");
    world.release("0.8.0");
    world.assert_refused(&["0.0.9"], "0.0.9 버전은 없어요");
}

#[test]
fn a_folder_gives_its_version_whichever_is_in_use_and_keeps_its_files() {
    for in_use in ["0.8.0", "0.9.0", "0.10.0"] {
        let world = World::with(&format!("folder-{in_use}"), in_use);
        let package = world.package_of(App::of("0.9.0"));
        let folder = world.at("release");
        World::put_the_files(&folder, ("0.9.0", &package));
        let said = world.update(&["--from", text_of(&folder)]);
        said.assert_done();
        assert_eq!(said.lines[0], "0.9.0 버전을 설치하고 있어요");
        assert_eq!(world.installed_version(), "0.9.0");
        world.assert_that_nothing_was_asked();
        let name = name_of_the_package("0.9.0");
        assert_eq!(fs::read(folder.join(&name)).unwrap(), package);
        assert_eq!(files_in(&folder), ["SHA256SUMS".into(), name.into()].into());
        world.assert_that_nothing_is_left();
    }
}

#[test]
fn a_folder_that_lacks_a_file_is_told_with_the_name_of_that_file() {
    let world = World::with("lacking", "0.8.0");
    let folder = world.at("release");
    World::put_the_files(&folder, ("0.9.0", b"a package"));
    let words = ["--from", text_of(&folder)];
    let name = name_of_the_package("0.9.0");
    fs::rename(folder.join(&name), folder.join("hanji-setup.pkg")).unwrap();
    world.assert_refused(
        &words,
        &format!("{}에 {name} 파일이 없어요", folder.display()),
    );
    fs::remove_file(folder.join("SHA256SUMS")).unwrap();
    world.assert_refused(
        &words,
        &format!("{}에 SHA256SUMS 파일이 없어요", folder.display()),
    );
    world.assert_that_nothing_was_asked();
}
