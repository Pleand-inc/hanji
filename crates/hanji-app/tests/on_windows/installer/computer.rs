#![cfg(test)]

use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::ErrorKind;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus};
use std::thread;
use std::time::{Duration, Instant};

use super::made::{Made, Marks, marks_of_the_files_in, marks_of_the_files_with};
use crate::room::Room;
use crate::stage::{PATIENCE, Stage, answer_of_powershell, wait_until};
use crate::starts_of_the_user::{start_of_hanji_at_the_sign_in, take_the_start_of_hanji_away};
use crate::three_programs::person::Person;
use crate::three_programs::tab::Tab;

const COMPUTER_OF_GITHUB: &str = "GITHUB_ACTIONS";
const START_OF_A_FILE_OF_THE_UNINSTALLER: &str = "unins000.";
const RUNS_CMD: &str = "set new-tab-command cmd.exe\nset new-tab-folder ~/\n";
const KEY_OF_THE_NOTIFICATIONS: &str =
    r"HKCU:\Software\Classes\AppUserModelId\kr.co.salesmaker.hanji";
const ENTRIES_OF_THE_INSTALLED_APPS: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\*";
const APPS_OF_32_BITS: &str =
    r"HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*";
const WITHOUT_PAGES: &str = "/VERYSILENT";
const SHARED_WITH_NOBODY: u32 = 0;
const PAUSE: Duration = Duration::from_millis(50);

pub struct Computer {
    pub person: Person,
}

#[derive(PartialEq, Eq, Debug)]
pub struct Installed {
    pub files: Marks,
    pub apps: Vec<String>,
    pub entries_of_the_start_menu: Vec<PathBuf>,
    pub key_of_the_notifications: String,
    pub start_at_the_sign_in: String,
}

fn folder_in(variable: &str) -> PathBuf {
    env::var_os(variable).unwrap().into()
}

pub fn installed_folder() -> PathBuf {
    folder_in("LOCALAPPDATA").join("Programs").join("hanji")
}

pub fn folder_of_the_replaced() -> PathBuf {
    installed_folder().join("replaced")
}

pub fn folder_of_the_tabs() -> PathBuf {
    folder_in("LOCALAPPDATA").join("hanji")
}

fn folder_of_the_settings() -> PathBuf {
    folder_in("APPDATA").join("hanji")
}

pub fn file_of_the_settings() -> PathBuf {
    folder_of_the_settings().join("hanjirc")
}

fn start_menu_in(variable: &str) -> PathBuf {
    folder_in(variable).join(r"Microsoft\Windows\Start Menu")
}

pub fn entry_of_the_start_menu() -> PathBuf {
    start_menu_in("APPDATA").join("Programs").join("hanji.lnk")
}

fn uninstaller() -> PathBuf {
    installed_folder().join("unins000.exe")
}

pub fn lines_of(command: &str) -> Vec<String> {
    let told = answer_of_powershell(command);
    told.lines().map(str::to_owned).collect()
}

fn apps_with_the_name_hanji_among(entries: &str) -> Vec<String> {
    lines_of(&format!(
        "Get-ItemProperty -Path '{entries}' -ErrorAction SilentlyContinue \
         | Where-Object {{ $_.DisplayName -like '*hanji*' }} \
         | ForEach-Object {{ \"$($_.DisplayName) $($_.DisplayVersion)\" }}; exit 0"
    ))
}

pub fn apps_of_the_user() -> Vec<String> {
    apps_with_the_name_hanji_among(&format!(r"HKCU:\{ENTRIES_OF_THE_INSTALLED_APPS}"))
}

pub fn apps_of_the_computer() -> Vec<String> {
    let mut apps =
        apps_with_the_name_hanji_among(&format!(r"HKLM:\{ENTRIES_OF_THE_INSTALLED_APPS}"));
    apps.extend(apps_with_the_name_hanji_among(APPS_OF_32_BITS));
    apps
}

fn entries_with_the_name_hanji_in(start_menu: &Path) -> Vec<PathBuf> {
    let told = lines_of(&format!(
        "Get-ChildItem -Recurse -Path '{}' -Filter '*hanji*' | ForEach-Object {{ $_.FullName }}",
        start_menu.display()
    ));
    told.into_iter().map(PathBuf::from).collect()
}

pub fn entries_of_the_user() -> Vec<PathBuf> {
    entries_with_the_name_hanji_in(&start_menu_in("APPDATA"))
}

pub fn entries_of_all_users() -> Vec<PathBuf> {
    entries_with_the_name_hanji_in(&start_menu_in("ProgramData"))
}

pub fn write_the_key_of_the_notifications() {
    answer_of_powershell(&format!(
        "[void](New-Item -Force -Path '{KEY_OF_THE_NOTIFICATIONS}'); \
         Set-ItemProperty -Path '{KEY_OF_THE_NOTIFICATIONS}' -Name DisplayName -Value hanji"
    ));
}

pub fn name_in_the_key_of_the_notifications() -> String {
    answer_of_powershell(&format!(
        "if (Test-Path '{KEY_OF_THE_NOTIFICATIONS}') \
         {{ \"the name $((Get-ItemProperty '{KEY_OF_THE_NOTIFICATIONS}').DisplayName)\" }}"
    ))
}

pub fn marks_of_the_installed_files() -> Marks {
    marks_of_the_files_with(
        |name| !name.starts_with(START_OF_A_FILE_OF_THE_UNINSTALLER),
        &installed_folder(),
    )
}

pub fn what_is_installed() -> Installed {
    Installed {
        files: marks_of_the_files_in(&installed_folder()),
        apps: apps_of_the_user(),
        entries_of_the_start_menu: entries_of_the_user(),
        key_of_the_notifications: name_in_the_key_of_the_notifications(),
        start_at_the_sign_in: start_of_hanji_at_the_sign_in(),
    }
}

pub fn held_alone(file: &Path) -> File {
    OpenOptions::new()
        .read(true)
        .share_mode(SHARED_WITH_NOBODY)
        .open(file)
        .unwrap()
}

fn remove_the_folder(folder: &Path) {
    wait_until("the end of a folder", || match fs::remove_dir_all(folder) {
        Ok(()) => true,
        Err(cause) => cause.kind() == ErrorKind::NotFound,
    });
}

pub fn end_of(mut started: Child, log: &Path) -> ExitStatus {
    let mut ended = None;
    let begun = Instant::now();
    while ended.is_none() && begun.elapsed() < PATIENCE {
        thread::sleep(PAUSE);
        ended = started.try_wait().unwrap();
    }
    ended.unwrap_or_else(|| {
        let written = fs::read(log).unwrap_or_default();
        panic!("it goes on: {}", String::from_utf8_lossy(&written))
    })
}

fn take_hanji_and_its_folders_away() {
    answer_of_powershell(&format!(
        "Get-Process hanji*, OpenConsole*, unins000*, _unins* -ErrorAction SilentlyContinue \
         | Stop-Process -Force -ErrorAction SilentlyContinue; \
         Get-ItemProperty -Path 'HKCU:\\{ENTRIES_OF_THE_INSTALLED_APPS}' -ErrorAction SilentlyContinue \
         | Where-Object {{ $_.DisplayName -like 'hanji*' }} \
         | ForEach-Object {{ Remove-Item -Recurse -Path $_.PSPath }}; \
         Remove-Item -Recurse -ErrorAction SilentlyContinue -Path '{KEY_OF_THE_NOTIFICATIONS}'; \
         Remove-Item -ErrorAction SilentlyContinue -Path '{}'; exit 0",
        entry_of_the_start_menu().display()
    ));
    take_the_start_of_hanji_away();
    for folder in [
        installed_folder(),
        folder_of_the_tabs(),
        folder_of_the_settings(),
    ] {
        remove_the_folder(&folder);
    }
}

impl Computer {
    pub fn without_hanji(name: &str) -> Self {
        assert!(
            env::var_os(COMPUTER_OF_GITHUB).is_some(),
            "this test takes the hanji of the user away, so it runs on a computer of GitHub alone"
        );
        take_hanji_and_its_folders_away();
        fs::create_dir_all(folder_of_the_settings()).unwrap();
        fs::write(file_of_the_settings(), RUNS_CMD).unwrap();
        let room = Room::for_the_test(&format!("installed-{name}"));
        let stage = Stage::in_the_room(room, installed_folder(), folder_of_the_tabs());
        Self {
            person: Person::on(stage),
        }
    }

    pub fn with_the_installed(name: &str, made: &Made) -> Self {
        let computer = Self::without_hanji(name);
        computer.installs(made);
        computer
    }

    pub fn starts_the_installer(&self, made: &Made, words: &[&str]) -> Child {
        Command::new(made.installer())
            .args([WITHOUT_PAGES, "/NORESTART"])
            .args(words)
            .arg(format!("/LOG={}", self.log().display()))
            .spawn()
            .unwrap()
    }

    pub fn log(&self) -> PathBuf {
        self.person.stage.room.at("installer.log")
    }

    pub fn installs(&self, made: &Made) {
        let installer = self.starts_the_installer(made, &["/SUPPRESSMSGBOXES"]);
        let status = end_of(installer, &self.log());
        let log = fs::read(self.log()).unwrap_or_default();
        assert!(
            status.success(),
            "{status}: {}",
            String::from_utf8_lossy(&log)
        );
    }

    pub fn starts_the_uninstaller(&self, words: &[&str]) -> Child {
        Command::new(uninstaller())
            .args(words)
            .arg(format!("/LOG={}", self.log().display()))
            .spawn()
            .unwrap()
    }

    pub fn is_uninstalled_without_a_question(&self) -> ExitStatus {
        let uninstaller = self.starts_the_uninstaller(&[WITHOUT_PAGES]);
        end_of(uninstaller, &self.log())
    }

    pub fn opens_hanji(&mut self) -> Tab {
        self.person
            .opens_hanji_by_the_entry(&entry_of_the_start_menu())
    }

    pub fn opens_hanji_at_a_prompt(&mut self) -> Tab {
        let mut tab = self.opens_hanji();
        tab.until_it_shows_a_prompt();
        tab
    }

    pub fn opens_hanji_and_prints(&mut self, line: &str) -> Tab {
        let mut tab = self.opens_hanji_at_a_prompt();
        self.person.types_the_line(&format!("echo {line}"));
        tab.until_it_has_the_line(line);
        tab
    }

    pub fn holder(&self) -> String {
        self.person.stage.holder()
    }
}

impl Drop for Computer {
    fn drop(&mut self) {
        if !thread::panicking() {
            take_hanji_and_its_folders_away();
        }
    }
}
