#![cfg(windows)]
#![cfg(test)]

#[path = "program_on_windows/front.rs"]
mod front;
#[path = "program_on_windows/orders.rs"]
mod orders;
#[path = "program_on_windows/stage.rs"]
mod stage;
#[path = "program_on_windows/windows_of_a_process.rs"]
mod windows_of_a_process;

use std::fs;
use std::path::{self, Path, PathBuf};
use std::process::{self, Command};

use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::told::{Answer, Told};
use winsafe::{HKEY, HWND, RegistryValue, co};

use front::{alone_at_the_keyboard, process_and_title_of_what_is_in_front};
use orders::send;
use stage::{Stage, wait_until};
use windows_of_a_process::visible_windows_of;

const POWERSHELL: &str = "powershell.exe";
const COMMAND_OF_A_CLASS: &str = "\\shell\\open\\command";
const MARK_OF_A_KIND_OF_ADDRESS: &str = "URL Protocol";
const VALUE_OF_THE_MARK: &str = "of a test";
const WINDOWS_OF_THE_EXPLORER: &str = "(New-Object -ComObject Shell.Application).Windows()";
const EACH_FOLDER_WITH_WHAT_IS_SELECTED: &str = "ForEach-Object { $folder = $_.Document.Folder.Self.Path; $selected = @($_.Document.SelectedItems() | ForEach-Object { $_.Path }); $folder + '|' + ($selected -join '|') }";

fn named(what: &str) -> String {
    format!("hanji-{what}-{}", process::id())
}

fn text_of(path: &Path) -> String {
    path.to_str().unwrap().to_owned()
}

fn folder_of(stage: &Stage) -> PathBuf {
    path::absolute(&stage.folder).unwrap()
}

fn answer_of_powershell(command: &str) -> String {
    let told = Command::new(POWERSHELL)
        .args(["-NoProfile", "-Command", command])
        .output()
        .unwrap();
    String::from_utf8_lossy(&told.stdout).into_owned()
}

fn command_that_writes_what_it_gets(file: &Path) -> String {
    let file = file.display();
    format!(
        "{POWERSHELL} -NoProfile -Command \"& {{ Set-Content -LiteralPath '{file}' -NoNewline -Value $args[0] }} '%1'\""
    )
}

fn folders_of_the_explorer_with_what_is_selected() -> String {
    answer_of_powershell(&format!(
        "{WINDOWS_OF_THE_EXPLORER} | {EACH_FOLDER_WITH_WHAT_IS_SELECTED}"
    ))
}

fn hanji_is_in_front(stage: &Stage) -> bool {
    process_and_title_of_what_is_in_front().is_some_and(|(process, _)| process == stage.hanji.id())
}

struct ClassOfATest(String);

impl ClassOfATest {
    fn named(name: &str) -> Self {
        Self(format!("Software\\Classes\\{name}"))
    }

    fn of_a_kind_of_address(name: &str) -> Self {
        let class = Self::named(name);
        class.set(("", Some(MARK_OF_A_KIND_OF_ADDRESS)), VALUE_OF_THE_MARK);
        class
    }

    fn set(&self, (below, name): (&str, Option<&str>), value: &str) {
        let (key, _) = HKEY::CURRENT_USER
            .RegCreateKeyEx(
                &format!("{}{below}", self.0),
                None,
                co::REG_OPTION::NON_VOLATILE,
                co::KEY::SET_VALUE,
                None,
            )
            .unwrap();
        key.RegSetValueEx(name, RegistryValue::Sz(value.to_owned()))
            .unwrap();
    }
}

impl Drop for ClassOfATest {
    fn drop(&mut self) {
        HKEY::CURRENT_USER
            .RegDeleteTree(Some(&self.0))
            .unwrap_or_default();
    }
}

struct FolderInTheExplorer(PathBuf);

impl FolderInTheExplorer {
    fn has_selected(&self, item: &Path) -> bool {
        let awaited = format!("{}|{}", self.0.display(), item.display());
        folders_of_the_explorer_with_what_is_selected()
            .lines()
            .any(|line| line.trim() == awaited)
    }

    fn is_in_front(&self) -> bool {
        let name = self.0.file_name().unwrap().to_string_lossy();
        process_and_title_of_what_is_in_front()
            .is_some_and(|(_, title)| title.contains(name.as_ref()))
    }
}

impl Drop for FolderInTheExplorer {
    fn drop(&mut self) {
        let folder = self.0.display();
        answer_of_powershell(&format!(
            "{WINDOWS_OF_THE_EXPLORER} | Where-Object {{ $_.Document.Folder.Self.Path -eq '{folder}' }} | ForEach-Object {{ $_.Quit() }}"
        ));
    }
}

struct WindowsThatName(String);

impl WindowsThatName {
    fn processes(&self) -> String {
        let name = &self.0;
        format!("Get-Process | Where-Object {{ $_.MainWindowTitle -like '*{name}*' }}")
    }

    fn are_there(&self) -> bool {
        let command = format!("{} | ForEach-Object {{ $_.Id }}", self.processes());
        !answer_of_powershell(&command).trim().is_empty()
    }
}

impl Drop for WindowsThatName {
    fn drop(&mut self) {
        let command = format!(
            "{} | ForEach-Object {{ $_.CloseMainWindow() }}",
            self.processes()
        );
        answer_of_powershell(&command);
    }
}

fn answer_of_the_opening(stage: &Stage) -> Answer {
    stage.last_told(|told| {
        let Told::Opened(answer) = told else {
            return None;
        };
        Some(answer)
    })
}

fn folder_shown_on_the_order_with_selected(stage: &Stage, item: &Path) -> FolderInTheExplorer {
    let folder = FolderInTheExplorer(item.parent().unwrap().to_owned());

    send(stage, &Order::ShowInTheFinder(text_of(item)));

    let is_selected = wait_until(|| folder.has_selected(item));
    let shown = folders_of_the_explorer_with_what_is_selected();
    assert!(is_selected, "the explorer shows {shown:?}");
    folder
}

fn is_minimised(stage: &Stage) -> bool {
    visible_windows_of(stage.hanji.id())
        .iter()
        .any(HWND::IsIconic)
}

#[test]
fn an_address_of_a_kind_with_a_program_reaches_that_program_as_it_was_ordered() {
    alone_at_the_keyboard("opens", |stage| {
        let kind = named("kind");
        let got = folder_of(stage).join("got");
        let class = ClassOfATest::of_a_kind_of_address(&kind);
        class.set(
            (COMMAND_OF_A_CLASS, None),
            &command_that_writes_what_it_gets(&got),
        );
        let address = format!("{kind}:a%20b?c=1&d=2");
        let order = Order::Open {
            number: 7,
            address: address.clone(),
        };

        send(stage, &order);

        let opened = Answer {
            number: 7,
            is_done: true,
        };
        assert_eq!(answer_of_the_opening(stage), opened);
        let has_got_it = wait_until(|| fs::read_to_string(&got).is_ok_and(|got| got == address));
        assert!(has_got_it, "the program got {:?}", fs::read_to_string(&got));
    });
}

#[test]
fn an_address_whose_program_is_not_there_is_told_as_not_opened_and_windows_shows_nothing() {
    alone_at_the_keyboard("opens-nothing", |stage| {
        let kind = named("kind-without-its-program");
        let missing = folder_of(stage).join("missing.exe");
        let class = ClassOfATest::of_a_kind_of_address(&kind);
        class.set(
            (COMMAND_OF_A_CLASS, None),
            &format!("\"{}\" \"%1\"", missing.display()),
        );
        let address = format!("{kind}:nothing");

        send(stage, &Order::Open { number: 8, address });

        let not_opened = Answer {
            number: 8,
            is_done: false,
        };
        assert_eq!(answer_of_the_opening(stage), not_opened);
        let in_front = process_and_title_of_what_is_in_front();
        assert!(hanji_is_in_front(stage), "in front is {in_front:?}");
    });
}

#[test]
fn a_file_that_would_run_is_selected_in_a_window_of_the_explorer_in_front_and_does_not_run() {
    alone_at_the_keyboard("shows", |stage| {
        let folder = folder_of(stage).join(named("shown"));
        fs::create_dir_all(&folder).unwrap();
        let written = folder.join("ran");
        let file = folder.join("run.cmd");
        fs::write(&file, format!("echo ran> \"{}\"\r\n", written.display())).unwrap();

        let shown = folder_shown_on_the_order_with_selected(stage, &file);

        let is_in_front = wait_until(|| shown.is_in_front());
        let in_front = process_and_title_of_what_is_in_front();
        assert!(is_in_front, "in front is {in_front:?}");
        assert!(!written.exists());
    });
}

#[test]
fn a_file_at_a_path_with_a_space_and_a_comma_is_selected() {
    alone_at_the_keyboard("shows-a-comma", |stage| {
        let folder = folder_of(stage).join("shown, here");
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("a b.txt");
        fs::write(&file, "").unwrap();

        drop(folder_shown_on_the_order_with_selected(stage, &file));
    });
}

#[test]
fn a_folder_is_selected_in_the_folder_that_holds_it() {
    alone_at_the_keyboard("shows-a-folder", |stage| {
        let inside = folder_of(stage).join("shown").join("inside");
        fs::create_dir_all(&inside).unwrap();

        drop(folder_shown_on_the_order_with_selected(stage, &inside));
    });
}

#[test]
fn a_file_opens_in_the_program_for_txt_also_when_its_ending_has_a_program() {
    alone_at_the_keyboard("plain-text", |stage| {
        let ending = named("ending");
        let ran = folder_of(stage).join("ran");
        let of_the_ending = ClassOfATest::named(&format!(".{ending}"));
        let class = ClassOfATest::named(&named("class"));
        of_the_ending.set(("", None), &named("class"));
        class.set(
            (COMMAND_OF_A_CLASS, None),
            &command_that_writes_what_it_gets(&ran),
        );
        let names = [
            format!("{}.scm", named("first")),
            format!("{}.{ending}", named("second")),
        ];

        for name in names {
            let file = folder_of(stage).join(&name);
            fs::write(&file, "(define a 1)\r\n").unwrap();
            let opened = WindowsThatName(name);
            send(stage, &Order::OpenAsPlainText(text_of(&file)));
            assert!(
                wait_until(|| opened.are_there()),
                "no window names {}",
                opened.0
            );
        }

        assert!(!ran.exists());
    });
}

#[test]
fn the_window_is_minimised_on_the_order_and_the_app_is_told_when_it_is_back() {
    alone_at_the_keyboard("minimises", |stage| {
        send(stage, &Order::Act(Act::MinimiseTheWindow));

        let is_gone = wait_until(|| is_minimised(stage) && !stage.last_state(|_| true).is_visible);
        assert!(is_gone, "told {:?}", stage.told());

        send(stage, &Order::Act(Act::ShowTheWindow));

        let is_back = wait_until(|| !is_minimised(stage) && stage.last_state(|_| true).is_visible);
        assert!(is_back, "told {:?}", stage.told());
    });
}
