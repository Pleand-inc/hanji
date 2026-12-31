#![cfg(test)]

use std::fs::{self, File};
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::sync::mpsc::{TryRecvError, channel};
use std::thread;

use hanji_app::update::Wanted;

use crate::world::{App, World, files_in, run, set_mode, text_of};

const ANOTHER_SIGNATURE: &str =
    "받은 앱의 서명이 지금 쓰는 앱과 달라서 바꾸지 않았어요. README의 방법으로 설치해 주세요";
const NOT_ALLOWED: &str = "macOS가 hanji를 바꾸지 못하게 했어요. 관리자로 실행했는지, 시스템 설정의 개인정보 보호 및 보안 > 앱 관리에서 이 터미널을 허용했는지 확인해 주세요";
const EVERY_RIGHT: u32 = 0o777;
const WRITTEN_BY_THE_GROUP: u32 = 0o020;
const WRITTEN_BY_OTHERS: u32 = 0o002;
const READ_BY_EACH: u32 = 0o444;

#[test]
fn the_new_app_belongs_to_the_group_of_the_apps_which_can_write_it() {
    let world = World::with("rights", "0.8.0");
    world.release("0.9.0");
    world.update(&[]).assert_done();
    let group = fs::metadata(world.at("Applications")).unwrap().gid();
    let app = world.app();
    let files = files_in(&app).into_iter().map(|file| app.join(file));
    let folders = ["", "Contents", "Contents/MacOS", "Contents/Resources"];
    for place in files.chain(folders.map(|folder| app.join(folder))) {
        let found = fs::metadata(&place).unwrap();
        let mode = found.mode() & EVERY_RIGHT;
        assert_eq!(found.gid(), group, "{}", place.display());
        assert_eq!(mode & WRITTEN_BY_THE_GROUP, WRITTEN_BY_THE_GROUP);
        assert_eq!(mode & WRITTEN_BY_OTHERS, 0);
        assert_eq!(mode & READ_BY_EACH, READ_BY_EACH);
    }
}

#[test]
fn each_listing_of_the_app_is_of_one_whole_app() {
    let world = World::with("whole", "0.8.0");
    world.release("0.9.0");
    let app = world.app();
    let app = app.as_path();
    let before = files_in(app);
    let (ends, is_ended) = channel::<()>();
    let listings = thread::scope(|scope| {
        let listing = scope.spawn(move || {
            let mut listings = Vec::new();
            while is_ended.try_recv() == Err(TryRecvError::Empty) {
                let folder = fs::metadata(app).unwrap().ino();
                let files = files_in(app);
                if fs::metadata(app).unwrap().ino() == folder {
                    listings.push(files);
                }
            }
            listings
        });
        world.update(&[]).assert_done();
        drop(ends);
        listing.join().unwrap()
    });
    let after = files_in(app);
    assert_ne!(before, after);
    assert!(listings.contains(&before));
    for files in listings {
        assert!(files == before || files == after, "{files:?}");
    }
}

#[test]
fn a_program_that_runs_keeps_the_file_that_it_has_open() {
    let world = World::with("open-file", "0.8.0");
    world.release("0.9.0");
    let place = world.app().join("Contents/Info.plist");
    let before = fs::read_to_string(&place).unwrap();
    let mut open = File::open(&place).unwrap();
    world.update(&[]).assert_done();
    let mut read = String::new();
    open.read_to_string(&mut read).unwrap();
    assert_eq!(read, before);
    assert_ne!(fs::read_to_string(&place).unwrap(), before);
}

#[test]
fn an_app_that_another_one_signed_or_that_was_changed_is_refused() {
    let world = World::with("signature", "0.8.0");
    let of_another = App {
        identifier: "org.example.another",
        ..App::of("0.9.0")
    };
    world.release_with("0.9.0", &world.package_of(of_another));
    world.assert_refused(&[], ANOTHER_SIGNATURE);
    let scratch = world.at("scratch");
    let app = scratch.join("root/Hanji.app");
    App::of("0.9.0").put_at(&app);
    fs::write(app.join("Contents/Resources/only-in-0.9.0"), "changed").unwrap();
    world.release_with("0.9.0", &World::package_from(&scratch));
    world.assert_refused(&[], ANOTHER_SIGNATURE);
}

#[test]
fn an_older_app_under_a_newer_name_is_refused() {
    let world = World::with("older-app", "0.9.0");
    world.release_with("0.10.0", &world.package_of(App::of("0.8.0")));
    world.assert_refused(
        &[],
        "받은 파일이 릴리스에 적힌 파일과 달라서 설치하지 않았어요",
    );
}

#[test]
fn an_app_for_a_newer_macos_is_refused() {
    let world = World::with("newer-macos", "0.8.0");
    let for_a_newer_one = App {
        oldest_macos: "1000.1",
        ..App::of("0.9.0")
    };
    world.release_with("0.9.0", &world.package_of(for_a_newer_one));
    world.assert_refused(&[], "0.9.0 버전은 macOS 1000.1부터 쓸 수 있어요");
}

#[test]
fn a_person_who_may_not_write_the_apps_or_exchange_the_app_is_told() {
    let world = World::with("rights-of-the-person", "0.8.0");
    world.release("0.9.0");
    set_mode(&world.at("Applications"), 0o555);
    world.assert_refused(&[], NOT_ALLOWED);
    set_mode(&world.at("Applications"), 0o755);
    run("/usr/bin/chflags", &["uchg", text_of(&world.app())]);
    world.assert_refused(&[], NOT_ALLOWED);
    run("/usr/bin/chflags", &["nouchg", text_of(&world.app())]);
}

#[test]
fn an_app_from_before_that_stays_is_named_and_holds_the_next_update_back() {
    let mut world = World::with("stays", "0.8.0");
    world.release("0.9.0");
    world.release("0.10.0");
    set_mode(&world.app().join("Contents/Resources"), 0o555);
    let place = world.update(&["0.9.0"]).done.unwrap().unwrap();
    assert_eq!(world.installed_version(), "0.9.0");
    assert!(place.join("Contents/Resources/only-in-0.8.0").exists());
    world.uses("0.9.0");
    assert_eq!(
        world.update(&["0.10.0"]).refusal(),
        format!(
            "이전 버전을 지우지 못했어요. 이 폴더를 지워 주세요: {}",
            place.display()
        )
    );
    assert_eq!(world.installed_version(), "0.9.0");
}

#[test]
fn a_build_in_another_folder_is_not_updated_and_downloads_nothing() {
    let world = World::with("build", "0.8.0");
    world.release("0.9.0");
    let build = world.at("build/Hanji.app");
    App::of("0.8.0").put_at(&build);
    let mut hanji = world.installed();
    hanji.program = build.join("Contents/MacOS/hanji-app");
    let refused = hanji.update(&Wanted::Newest, &mut Vec::new()).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "이 hanji는 설치 파일로 설치한 것이 아니라서 바꾸지 않았어요"
    );
    world.assert_that_nothing_was_asked();
    assert_eq!(world.installed_version(), "0.8.0");
}
