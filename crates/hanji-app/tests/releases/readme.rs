#![cfg(test)]

#[cfg(windows)]
use std::fs;
#[cfg(windows)]
use std::process::Command;

#[cfg(windows)]
use crate::room::Room;

const README: &str = include_str!("../../../../README.md");
const START_OF_A_SECTION: &str = "\n## ";

fn section(name: &str) -> &'static str {
    let start = format!("{name}\n");
    let mut sections = README.split(START_OF_A_SECTION);
    sections
        .find(|section| section.starts_with(&start))
        .unwrap()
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
fn the_first_sentence_names_both_systems_and_a_mac_is_led_to_the_build() {
    assert!(README.starts_with("# hanji\n\nA terminal for coding agents on macOS and Windows: "));
    assert!(section("Installing").contains(
        "It holds no file for macOS: on a Mac, build hanji as [Building the app](#building-the-app) says."
    ));
}

#[test]
fn the_newest_installer_and_its_computer_stand_before_the_build() {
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
        section("Installing"),
        &[
            "Windows 11 on an x86_64 processor",
            "<https://github.com/Pleand-inc/hanji/releases/latest/download/hanji-setup.exe>",
        ],
    );
}

#[test]
fn the_checksum_to_compare_with_is_named_beside_the_command() {
    assert_holds_in_this_order(
        section("Installing"),
        &[
            "in PowerShell in the folder of the downloaded file, prints its checksum. `SHA256SUMS` of the",
            "holds the one to compare it with.\n\n```powershell\n",
        ],
    );
}

#[cfg(windows)]
#[test]
fn the_command_of_the_section_prints_the_checksum_as_the_release_writes_it() {
    let room = Room::for_the_test("downloaded");
    fs::write(room.at("hanji-setup.exe"), "abc").unwrap();
    let (_, command) = section("Installing").split_once("```powershell\n").unwrap();
    let (command, _) = command.split_once("\n```").unwrap();

    let told = Command::new("powershell")
        .args(["-NoProfile", "-Command", command])
        .current_dir(room.path())
        .output()
        .unwrap();

    assert_eq!(
        String::from_utf8(told.stdout).unwrap().trim(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn the_warning_of_an_unsigned_installer_and_its_two_buttons_are_named_in_both_languages() {
    assert_holds_in_this_order(
        section("Installing"),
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
fn an_update_keeps_the_tabs_and_the_two_texts_until_the_person_signs_out_are_explained() {
    assert_holds_in_this_order(
        section("Installing"),
        &[
            "Run the installer of the newer version. The tabs that run go on in the holder of the version before",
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
        section("Installing"),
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
        "`THIRD-PARTY-NOTICES.txt` in `%LOCALAPPDATA%\\Programs\\hanji`, the folder of the installed programs, holds the licences of the libraries that the programs for Windows link."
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
