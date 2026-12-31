#![cfg(test)]

use std::fs;

use crate::world::{App, World, checksum_line, name_of_the_package, set_mode, text_of};

const NOT_DOWNLOADED: &str = "새 버전을 받지 못했어요. 인터넷 연결을 확인한 뒤 다시 실행해 주세요";
const ANOTHER_FILE: &str = "받은 파일이 릴리스에 적힌 파일과 달라서 설치하지 않았어요";
const NOT_INSTALLED: &str =
    "hanji를 설치하지 못했어요. 쓰던 버전은 그대로예요. 잠시 뒤에 다시 시도해 주세요";
const PACKAGE_OF_THE_NEWEST: &str = "served/download/v0.9.0/hanji-setup-0.9.0.pkg";

#[test]
fn a_file_with_another_byte_is_not_installed() {
    let world = World::with("byte", "0.8.0");
    world.release("0.9.0");
    let place = world.at(PACKAGE_OF_THE_NEWEST);
    let mut package = fs::read(&place).unwrap();
    *package.last_mut().unwrap() ^= 1;
    fs::write(&place, package).unwrap();
    world.assert_refused(&[], ANOTHER_FILE);
}

#[test]
fn a_release_without_a_package_is_not_installed() {
    let world = World::with("no-package", "0.8.0");
    world.release("0.9.0");
    let line = checksum_line("hanji-setup-0.9.0.exe", b"an installer");
    fs::write(world.at("served/latest/download/SHA256SUMS"), line).unwrap();
    world.assert_refused(&[], ANOTHER_FILE);
}

#[test]
fn what_is_installed_is_what_was_compared() {
    let world = World::with("compared", "0.8.0");
    let package = world.package_of(App::of("0.9.0"));
    let folder = world.at("release");
    World::put_the_files(&folder, ("0.9.0", &package));
    let said = world.update_hearing(&["--from", text_of(&folder)], |line| {
        if line == "0.9.0 버전을 설치하고 있어요" {
            fs::write(folder.join(name_of_the_package("0.9.0")), "another file").unwrap();
        }
    });
    said.assert_done();
    assert_eq!(world.installed_version(), "0.9.0");
}

#[test]
fn a_failure_of_the_server_is_told_with_what_curl_said() {
    let world = World::with("server", "0.8.0");
    world.release("0.9.0");
    fs::remove_file(world.at(PACKAGE_OF_THE_NEWEST)).unwrap();
    world.assert_refused(&[], NOT_DOWNLOADED);
    fs::remove_file(world.at("served/latest/download/SHA256SUMS")).unwrap();
    world.assert_refused(&[], NOT_DOWNLOADED);
    for status in ["500", "000"] {
        fs::write(world.at("fails"), status).unwrap();
        world.assert_refused(&[], NOT_DOWNLOADED);
        world.assert_refused(&["0.0.9"], NOT_DOWNLOADED);
    }
    let cause = world.update(&[]).done.unwrap_err().cause();
    assert_eq!(cause.as_deref(), Some("curl: the server failed"));
}

#[test]
fn each_download_goes_over_https_alone_and_ends_30_seconds_after_the_last_byte() {
    let world = World::with("words", "0.8.0");
    world.release("0.9.0");
    world.update(&[]).assert_done();
    let asked = fs::read_to_string(world.at("asked")).unwrap();
    assert_eq!(asked.lines().count(), 2);
    for line in asked.lines() {
        for words in [
            "--disable ",
            " --fail ",
            " --proto =https ",
            " --proto-redir =https ",
            " --connect-timeout 30 ",
            " --speed-limit 1 --speed-time 30 ",
            " https://github.com/Pleand-inc/hanji/releases/",
        ] {
            assert!(line.contains(words), "{words} in {line}");
        }
    }
}

#[test]
fn a_file_that_cannot_be_read_is_told_with_its_cause() {
    let world = World::with("unreadable", "0.8.0");
    let folder = world.at("release");
    World::put_the_files(&folder, ("0.9.0", b"a package"));
    set_mode(&folder.join("SHA256SUMS"), 0);
    let words = ["--from", text_of(&folder)];
    world.assert_refused(&words, NOT_INSTALLED);
    let cause = world.update(&words).done.unwrap_err().cause().unwrap();
    assert!(cause.contains("Permission denied"), "{cause}");
}
