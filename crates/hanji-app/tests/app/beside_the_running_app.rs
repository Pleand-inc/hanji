#![cfg(test)]

use std::fs;
use std::io::{ErrorKind, Read};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{self, Child, Command, Output, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-app");
const FOLDER_OF_THE_HOLDER: &str = "Library/Application Support/hanji";
const LAST_FILE_OF_A_CONFIGURATION_IN_FORCE: &str =
    "Library/Application Support/hanji/configuration.relay";
const LOG: &str = "Library/Logs/hanji/configuration.log";
const PATIENCE: Duration = Duration::from_secs(20);
const MOST_BYTES_OF_A_FIRST_MESSAGE: usize = 4_096;
const COMMANDS: &str = "(define-command 'go
                          (lambda () (begin (log-message \"called\") (open-tab))))
                        (bind-key \"cmd+r\" 'go)";
const WINDOW_WITH_A_CLICK: &str = "(define-part :agent-list
                                     (lambda (view) (row :on-click '(go) (text \"결제\"))))
                                   (define-window-example \"창\" (table))";

struct HomeWithAHolder {
    path: PathBuf,
    holder: UnixListener,
}

impl HomeWithAHolder {
    fn named(name: &str) -> Self {
        let path = PathBuf::from(format!("/tmp/hanji-{name}-{}", process::id()));
        let folder = path.join(FOLDER_OF_THE_HOLDER);
        fs::create_dir_all(&folder).unwrap();
        let holder = UnixListener::bind(folder.join("holder.sock")).unwrap();
        Self { path, holder }
    }

    fn program_with(&self, argument: &str) -> Command {
        let mut command = Command::new(PROGRAM);
        command.arg(argument).env("HOME", &self.path);
        command
    }

    fn run(&self, argument: &str) -> Output {
        self.program_with(argument).output().unwrap()
    }

    fn log(&self) -> String {
        fs::read_to_string(self.path.join(LOG)).unwrap_or_default()
    }

    fn gets_a_connection(&self) -> bool {
        self.holder.set_nonblocking(true).unwrap();
        match self.holder.accept() {
            Ok(_) => true,
            Err(cause) => {
                assert_eq!(cause.kind(), ErrorKind::WouldBlock);
                false
            }
        }
    }
}

impl Drop for HomeWithAHolder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.path).unwrap_or_default();
    }
}

struct RunningApp {
    program: Child,
    connection: UnixStream,
}

impl RunningApp {
    fn in_the(home: &HomeWithAHolder) -> Self {
        let program = home
            .program_with("--folder")
            .arg(home.path.join(FOLDER_OF_THE_HOLDER))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (mut connection, _) = home.holder.accept().unwrap();
        connection.set_read_timeout(Some(PATIENCE)).unwrap();
        let mut first = [0; MOST_BYTES_OF_A_FIRST_MESSAGE];
        assert!(connection.read(&mut first).unwrap() > 0);
        let began = Instant::now();
        let last = home.path.join(LAST_FILE_OF_A_CONFIGURATION_IN_FORCE);
        while !(home.log().contains("in force") && last.exists()) {
            assert!(began.elapsed() < PATIENCE, "no configuration is in force");
            sleep(Duration::from_millis(10));
        }
        Self {
            program,
            connection,
        }
    }

    fn sends_something_to_the_holder(&mut self) -> bool {
        self.connection.set_nonblocking(true).unwrap();
        match self.connection.read_exact(&mut [0; 1]) {
            Ok(()) => true,
            Err(cause) => {
                assert_eq!(cause.kind(), ErrorKind::WouldBlock);
                false
            }
        }
    }
}

impl Drop for RunningApp {
    fn drop(&mut self) {
        self.program.kill().unwrap_or_default();
        self.program.wait().map_or_default(drop);
    }
}

#[test]
fn a_check_beside_the_app_and_the_holder_asks_nothing_of_them_and_calls_no_command() {
    let home = HomeWithAHolder::named("check");
    let folder = home.path.join(".config/hanji");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("init.scm"), COMMANDS).unwrap();
    let mut app = RunningApp::in_the(&home);
    let log = home.log();

    let checked = home.run("check");

    assert!(checked.status.success());
    assert_eq!(String::from_utf8(checked.stdout).unwrap(), "init.scm\n");
    assert_eq!(String::from_utf8(checked.stderr).unwrap(), "");
    assert!(!home.gets_a_connection());
    assert!(!app.sends_something_to_the_holder());
    assert_eq!(home.log(), log);
    assert!(app.program.try_wait().unwrap().is_none());
}

fn all_below(folder: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    let mut all = Vec::new();
    let mut left = vec![folder.to_owned()];
    while let Some(inside) = left.pop() {
        for entry in fs::read_dir(inside).unwrap() {
            let path = entry.unwrap().path();
            let bytes = path.is_file().then(|| fs::read(&path).unwrap());
            if path.is_dir() {
                left.push(path.clone());
            }
            all.push((path, bytes));
        }
    }
    all.sort();
    all
}

fn declares_the_window_with_a_click(home: &Path) {
    let folder = home.join(".config/hanji");
    fs::create_dir_all(&folder).unwrap();
    let init = format!("{COMMANDS} {WINDOW_WITH_A_CLICK}");
    fs::write(folder.join("init.scm"), init).unwrap();
}

fn assert_the_window_is_drawn(drawn: Output) {
    assert!(drawn.status.success());
    let document = String::from_utf8(drawn.stdout).unwrap();
    assert!(document.contains(">결제</div>"), "{document}");
    assert_eq!(String::from_utf8(drawn.stderr).unwrap(), "");
}

#[test]
fn a_drawing_beside_the_app_and_the_holder_touches_nothing() {
    let home = HomeWithAHolder::named("draw");
    declares_the_window_with_a_click(&home.path);
    let present = home.path.join("present");
    fs::create_dir_all(&present).unwrap();
    fs::write(present.join("notes.txt"), "notes").unwrap();
    let mut app = RunningApp::in_the(&home);
    let held = all_below(&home.path);

    let drawn = home
        .program_with("draw")
        .arg("창")
        .current_dir(&present)
        .output()
        .unwrap();

    assert_the_window_is_drawn(drawn);
    assert!(!home.gets_a_connection());
    assert!(!app.sends_something_to_the_holder());
    assert_eq!(all_below(&home.path), held);
    assert!(app.program.try_wait().unwrap().is_none());
}

#[test]
fn the_lines_are_printed_beside_the_app_and_the_holder_without_asking_them() {
    let home = HomeWithAHolder::named("lines");
    let folder = home.path.join(".config/hanji");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("hanjirc"), "set font-size 20").unwrap();
    let mut app = RunningApp::in_the(&home);
    let held = all_below(&home.path);

    let printed = home.run("lines");

    assert_eq!(printed.status.code(), Some(0));
    let text = String::from_utf8(printed.stdout).unwrap();
    assert!(
        text.lines().any(|line| line == "set font-size 14"),
        "{text}"
    );
    assert!(!home.gets_a_connection());
    assert!(!app.sends_something_to_the_holder());
    assert_eq!(all_below(&home.path), held);
    assert!(app.program.try_wait().unwrap().is_none());
}

#[test]
fn a_drawing_without_a_holder_and_an_app_starts_neither() {
    let folder = PathBuf::from(format!("/tmp/hanji-draw-alone-{}", process::id()));
    let home = folder.join("home");
    declares_the_window_with_a_click(&home);
    let held = all_below(&home);

    let drawn = Command::new(PROGRAM)
        .args(["draw", "창"])
        .env("HOME", &home)
        .current_dir(&folder)
        .output()
        .unwrap();

    assert_the_window_is_drawn(drawn);
    assert_eq!(all_below(&home), held);
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_form_as_the_argument_of_the_program_is_no_argument() {
    let home = HomeWithAHolder::named("form");

    let refused = home.run("(close-tab 1)");

    assert!(!refused.status.success());
    assert_eq!(refused.stdout, b"");
    assert_eq!(
        String::from_utf8(refused.stderr).unwrap(),
        "hanji-app: (close-tab 1) is no argument\n"
    );
    assert!(!home.gets_a_connection());
    assert_eq!(home.log(), "");
}
