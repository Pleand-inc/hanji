#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use crate::room::Room;
use crate::workflow::{RELEASE, bash_as_github_starts_it, job, step};

const RELEASED: [&str; 2] = ["v0.2.0", "v0.9.1"];

struct Repository {
    room: Room,
}

fn git(folder: &Path, words: &[&str]) -> String {
    let told = Command::new("git")
        .args(words)
        .current_dir(folder)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(told.status.success(), "{told:?}");
    String::from_utf8(told.stdout).unwrap().trim().to_owned()
}

impl Repository {
    fn whose_remote_has_the_tags(name: &str, tags: &[&str]) -> Self {
        let repository = Self::without_its_remote(name);
        git(repository.room.path(), &["init", "--quiet", "remote"]);
        let remote = repository.room.at("remote");
        let tagged = git(&remote, &["hash-object", "-w", "--stdin"]);
        for tag in tags {
            git(
                &remote,
                &["update-ref", &format!("refs/tags/{tag}"), &tagged],
            );
        }
        repository
    }

    fn without_its_remote(name: &str) -> Self {
        let room = Room::for_the_test(&format!("version-{name}"));
        git(room.path(), &["init", "--quiet", "checkout"]);
        git(
            &room.at("checkout"),
            &["remote", "add", "origin", "../remote"],
        );
        Self { room }
    }

    fn looks_at(&self, version: &str) -> Output {
        let checkout = self.room.at("checkout");
        let manifest = format!(
            "[workspace.package]\nversion = \"{version}\"\n\n[dependencies]\nother = {{ version = \"9.9.9\" }}\n"
        );
        fs::write(checkout.join("Cargo.toml"), manifest).unwrap();
        let look = step(job(RELEASE, "look"), "Fail when the version is not new");
        bash_as_github_starts_it(look, &checkout).output().unwrap()
    }
}

#[test]
fn a_version_is_new_without_a_tag_and_above_each_released_one() {
    for (name, tags) in [("first", [].as_slice()), ("higher", &RELEASED)] {
        let ran = Repository::whose_remote_has_the_tags(name, tags).looks_at("0.10.0");

        assert!(ran.status.success(), "{ran:?}");
    }
}

#[test]
fn a_version_that_is_released_or_lower_or_no_three_numbers_fails_and_is_named() {
    let repository = Repository::whose_remote_has_the_tags("not-new", &RELEASED);
    for version in ["0.9.1", "0.2.0", "0.3.0", "1.0.0-rc.1"] {
        let ran = repository.looks_at(version);

        assert!(!ran.status.success(), "{version}");
        let said = String::from_utf8(ran.stdout).unwrap();
        assert!(
            said.contains(&format!("the version {version} is not new")),
            "{said}"
        );
    }
}

#[test]
fn a_tag_that_is_not_v_and_three_numbers_is_not_counted() {
    let tags = ["v0.9.1", "0.11.0", "vendor-1"];

    let ran = Repository::whose_remote_has_the_tags("others", &tags).looks_at("0.10.0");

    assert!(ran.status.success(), "{ran:?}");
}

#[test]
fn a_remote_that_does_not_answer_fails_the_look() {
    let ran = Repository::without_its_remote("silent").looks_at("0.10.0");

    assert!(!ran.status.success(), "{ran:?}");
}
