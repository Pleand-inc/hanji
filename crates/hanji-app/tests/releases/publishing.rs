#![cfg(test)]

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use crate::room::{Room, mode_of, set_mode};
use crate::workflow::{RELEASE, bash_as_github_starts_it, job, step};

const RIGHT_TO_START: u32 = 0o100;
const HANDED: [(&str, &str); 2] = [
    ("hanji-setup-1.2.3.exe", "the bytes of an installer"),
    ("hanji-setup-1.2.3.pkg", "the bytes of a package"),
];
const NEWEST: [&str; 2] = ["hanji-setup.exe", "hanji-setup.pkg"];
const CHECKSUMS: &str = "SHA256SUMS";
const GH_THAT_WRITES_ITS_WORDS: &str = "#!/bin/sh\nprintf '%s\\n' \"$@\" > ../words-of-gh\n";

struct Published {
    room: Room,
}

impl Published {
    fn in_the_room(name: &str) -> Self {
        let room = Room::for_the_test(name);
        for folder in ["release", "programs"] {
            fs::create_dir(room.at(folder)).unwrap();
        }
        let gh = room.at("programs").join("gh");
        fs::write(&gh, GH_THAT_WRITES_ITS_WORDS).unwrap();
        set_mode(&gh, mode_of(&gh) | RIGHT_TO_START);
        let published = Self { room };
        for (name, bytes) in HANDED {
            fs::write(published.file(name), bytes).unwrap();
        }
        for name in [
            "Write the second names and the checksums",
            "Publish the release with its files",
        ] {
            published.runs_the_step(name);
        }
        published
    }

    fn file(&self, name: &str) -> PathBuf {
        self.room.at("release").join(name)
    }

    fn path_with_that_gh(&self) -> OsString {
        let before = env::var_os("PATH").unwrap();
        let folders = [self.room.at("programs")]
            .into_iter()
            .chain(env::split_paths(&before));
        env::join_paths(folders).unwrap()
    }

    fn runs_the_step(&self, name: &str) {
        let step = step(job(RELEASE, "publish"), name);
        let ran = bash_as_github_starts_it(step, &self.room.at("release"))
            .env("PATH", self.path_with_that_gh())
            .env("GITHUB_REPOSITORY", "owner/repository")
            .env("GITHUB_SHA", "0123abc")
            .output()
            .unwrap();
        assert!(ran.status.success(), "{ran:?}");
    }

    fn checks_its_sums(&self) -> Output {
        Command::new("sha256sum")
            .args(["--check", CHECKSUMS])
            .current_dir(self.room.at("release"))
            .output()
            .unwrap()
    }
}

fn names_to_install() -> [&'static str; 4] {
    [HANDED[0].0, HANDED[1].0, NEWEST[0], NEWEST[1]]
}

#[test]
fn a_release_is_the_latest_one_at_the_pushed_commit_with_each_file_twice_and_the_checksums() {
    let published = Published::in_the_room("files-of-a-release");

    let words = fs::read_to_string(published.room.at("words-of-gh")).unwrap();
    let words: Vec<&str> = words.lines().collect();
    let (options, files) = words.split_at(11);
    assert_eq!(
        options,
        [
            "release",
            "create",
            "v1.2.3",
            "--repo",
            "owner/repository",
            "--target",
            "0123abc",
            "--title",
            "hanji 1.2.3",
            "--generate-notes",
            "--latest",
        ]
    );
    assert_eq!(
        files,
        [names_to_install().as_slice(), &[CHECKSUMS]].concat()
    );
    for ((_, bytes), newest) in HANDED.into_iter().zip(NEWEST) {
        assert_eq!(fs::read_to_string(published.file(newest)).unwrap(), bytes);
    }
}

#[test]
fn the_checksums_name_each_file_to_install_and_tell_a_changed_one() {
    let published = Published::in_the_room("checksums-of-a-release");

    let ran = published.checks_its_sums();
    let said = String::from_utf8(ran.stdout).unwrap();
    assert!(ran.status.success(), "{said}");
    let expected = names_to_install().map(|name| format!("{name}: OK"));
    assert_eq!(said.lines().collect::<Vec<_>>(), expected);

    for name in names_to_install() {
        let bytes = fs::read(published.file(name)).unwrap();
        fs::write(published.file(name), "other bytes").unwrap();
        let ran = published.checks_its_sums();
        assert!(!ran.status.success());
        let said = String::from_utf8(ran.stdout).unwrap();
        assert!(said.contains(&format!("{name}: FAILED")), "{said}");
        fs::write(published.file(name), bytes).unwrap();
    }
}
