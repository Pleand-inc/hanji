#![cfg(test)]

use std::fs;
use std::process::Command;

use crate::room::Room;

const README: &str = include_str!("../../../../README.md");
const START_OF_A_SECTION: &str = "\n## ";
const START_OF_A_PART: &str = "\n### ";
const CHECKSUM_OF_ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn starts_with_the_name(text: &str, name: &str) -> bool {
    text.lines().next() == Some(name)
}

fn section(name: &str) -> &'static str {
    let mut sections = README.split(START_OF_A_SECTION);
    sections
        .find(|section| starts_with_the_name(section, name))
        .unwrap()
}

fn part_of_the_installing(name: &str) -> &'static str {
    let mut parts = section("Installing").split(START_OF_A_PART);
    parts.find(|part| starts_with_the_name(part, name)).unwrap()
}

fn assert_holds_in_this_order(text: &str, parts: &[&str]) {
    let mut rest = text;
    for part in parts {
        let (_, after) = rest
            .split_once(part)
            .unwrap_or_else(|| panic!("{part} is not after the part before it"));
        rest = after;
    }
}

#[test]
fn the_first_sentence_names_both_systems_and_who_builds_on_a_mac_is_led_to_the_build() {
    assert!(README.starts_with("# hanji\n\nA terminal for coding agents on macOS and Windows: "));
    assert!(section("Installing").contains(
        "A release holds a package for macOS and an installer for Windows. Who wants to build hanji from the source on a Mac finds the way in [Building the app](#building-the-app)."
    ));
    assert!(!README.contains("no file for macOS"));
}

#[test]
fn the_newest_files_and_their_computers_stand_before_the_build() {
    let names: Vec<&str> = README
        .split(START_OF_A_SECTION)
        .filter_map(|section| section.lines().next())
        .collect();
    assert!(
        names
            .windows(2)
            .any(|two| two == ["Installing", "Building the app"])
    );
    assert_holds_in_this_order(
        part_of_the_installing("On a Mac"),
        &[
            "macOS 14 and later, on Macs with an Apple processor and on Macs with an Intel processor",
            "<https://github.com/Pleand-inc/hanji/releases/latest/download/hanji-setup.pkg>",
            "The package puts `Hanji.app` into `/Applications` and asks for the password of an administrator.",
        ],
    );
    assert_holds_in_this_order(
        part_of_the_installing("On Windows"),
        &[
            "Windows 11 on an x86_64 processor",
            "<https://github.com/Pleand-inc/hanji/releases/latest/download/hanji-setup.exe>",
        ],
    );
}

#[test]
fn the_checksum_to_compare_with_is_named_beside_each_command() {
    for (part, shell, language) in [
        ("On a Mac", "a terminal", "sh"),
        ("On Windows", "PowerShell", "powershell"),
    ] {
        assert_holds_in_this_order(
            part_of_the_installing(part),
            &[
                &format!(
                    "in {shell} in the folder of the downloaded file, prints its checksum. `SHA256SUMS` of the"
                ),
                &format!("holds the one to compare it with.\n\n```{language}\n"),
            ],
        );
    }
}

#[test]
fn the_command_of_each_system_prints_the_checksum_as_the_release_writes_it() {
    let (part, language, file, shell) = if cfg!(windows) {
        (
            "On Windows",
            "powershell",
            "hanji-setup.exe",
            ["powershell", "-NoProfile", "-Command"].as_slice(),
        )
    } else {
        ("On a Mac", "sh", "hanji-setup.pkg", ["sh", "-c"].as_slice())
    };
    let room = Room::for_the_test("downloaded");
    fs::write(room.at(file), "abc").unwrap();
    let (_, command) = part_of_the_installing(part)
        .split_once(&format!("```{language}\n"))
        .unwrap();
    let (command, _) = command.split_once("\n```").unwrap();

    let told = Command::new(shell[0])
        .args(&shell[1..])
        .arg(command)
        .current_dir(room.path())
        .output()
        .unwrap();

    let told = String::from_utf8(told.stdout).unwrap();
    assert_eq!(told.split_whitespace().next(), Some(CHECKSUM_OF_ABC));
}

#[test]
fn the_way_through_the_settings_is_told_in_its_order_and_in_both_languages() {
    assert_holds_in_this_order(
        part_of_the_installing("On a Mac"),
        &[
            "carries no signature of Apple and was not checked by Apple, so macOS does not open it when you open it for the first time after the download",
            "1. Open the package once",
            "`Privacy & Security` (`개인정보 보호 및 보안`)",
            "`Open Anyway` (`그래도 열기`)",
            "for about an hour after the first try",
            "`Open` (`열기`) in the warning that comes again",
        ],
    );
}

#[test]
fn macos_asks_once_more_after_a_build_of_ones_own_and_not_after_a_newer_package() {
    assert_holds_in_this_order(
        part_of_the_installing("On a Mac"),
        &[
            "If you built hanji on this Mac before, macOS asks once more for each permission",
            "because the releases are signed with another certificate than your build",
            "A newer package does not have macOS ask again.",
        ],
    );
}

#[test]
fn a_newer_version_on_a_mac_comes_by_the_command_or_by_its_package_and_keeps_the_tabs() {
    assert_holds_in_this_order(
        part_of_the_installing("A newer version on a Mac"),
        &[
            "without a page of an installer and without the password of an administrator. hanji has it from 0.7.0 on:\n\n```sh\n/Applications/Hanji.app/Contents/MacOS/hanji-app update\n```",
            "With a version after it, such as `0.8.0`, it installs that one, also a lower one.",
            "Or open the package of the newer version. Each downloaded package carries no signature of Apple, so each one is opened through the system settings as the first one was.",
            "hanji and the programs of its tabs go on meanwhile.",
            "Quit hanji and open it again: the new version runs then, with the same tabs.",
            "After an installation that broke off, hanji can be missing from `/Applications`. Open the package again, and it puts hanji there.",
        ],
    );
}

#[test]
fn the_warning_of_an_unsigned_installer_and_its_two_buttons_are_named_in_both_languages() {
    assert_holds_in_this_order(
        part_of_the_installing("On Windows"),
        &[
            "carries no signature, so Windows shows a warning when it is started for the first time after the download",
            "`Windows protected your PC`, in Korean `Windows의 PC 보호`",
            "`More info` (`추가 정보`)",
            "`Run anyway` (`실행`)",
            "Where Smart App Control is on, Windows does not start the installer.",
        ],
    );
}

#[test]
fn a_newer_version_on_windows_comes_by_the_command_or_by_its_installer_and_what_hanji_shows_until_the_sign_out_is_explained()
 {
    assert_holds_in_this_order(
        part_of_the_installing("A newer version on Windows"),
        &[
            "without a page of the installer. hanji has it from 0.7.0 on:\n\n```powershell\n& \"$env:LOCALAPPDATA\\Programs\\hanji\\hanji-app.exe\" update\n```",
            "With a version after it, such as `0.8.0`, it installs that one, also a lower one.",
            "Or run the installer of the newer version.",
            "The tabs that run go on in the holder of the version before",
            "runs after you signed out of Windows and in again. Until then",
            "`새 버전으로 바꾸지 못했어요. 지금 버전으로 계속 쓸 수 있어요` at each start",
            "does not speak the protocol",
            "`앱과 터미널의 버전이 맞지 않아요. hanji를 새 버전으로 설치해 주세요` in the place of the terminals",
            "Neither text tells of a failed update, and signing out and in ends both.",
        ],
    );
}

#[test]
fn a_removal_ends_the_tabs_and_leaves_two_folders() {
    assert_holds_in_this_order(
        part_of_the_installing("Removing hanji on Windows"),
        &[
            "Remove hanji among the installed apps in the settings of Windows. The programs of the open tabs end then.",
            "`%LOCALAPPDATA%\\hanji` with the tabs and the logs",
            "`%APPDATA%\\hanji` with the configuration",
        ],
    );
}

#[test]
fn the_section_on_the_licence_leads_to_the_notices_of_the_libraries() {
    assert!(section("Licence").contains(
        "`THIRD-PARTY-NOTICES.txt` holds the licences of the libraries that the programs link. On Windows it is in `%LOCALAPPDATA%\\Programs\\hanji`, the folder of the installed programs, and on a Mac in `Contents/Resources` of `Hanji.app`."
    ));
}

#[test]
fn the_section_on_the_build_keeps_its_tools_its_commands_and_the_macs_of_the_app() {
    assert_holds_in_this_order(
        section("Building the app"),
        &[
            "The build needs macOS, Git, Node 26, pnpm, rustup and a compiler for Swift 6.2 or later.",
            "\ngit clone --recursive https://github.com/Pleand-inc/hanji.git\n",
            "\npnpm install\n",
            "pnpm run bundle --make-certificate\n",
            "pnpm run bundle\n",
            "macOS 14 and later, on Macs with an Apple processor and on Macs with an Intel processor",
        ],
    );
}
