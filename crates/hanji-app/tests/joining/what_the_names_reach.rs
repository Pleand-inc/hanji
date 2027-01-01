#![cfg(test)]

use std::env::temp_dir;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{self, Command, ExitStatus};
use std::time::{Duration, Instant};

use hanji_configuration::names::PartName;
use hanji_configuration::offers;
use hanji_configuration::pipe::told::Key;
use hanji_configuration::tree::PlaceName;
use hanji_lisp::{Described, Group};
use hanji_protocol::answer::Outcome;
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::TabChange;
use hanji_protocol::viewer::FromViewer;

use crate::english_system::{AppOnAnEnglishSystem, PICTURE, holds};
use crate::pressed_keys::command;

const PATIENCE: Duration = Duration::from_secs(60);
const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-app");
const SANDBOX: &str = "/usr/bin/sandbox-exec";
const ENDED_BY_THE_SANDBOX: i32 = 9;
const AGENT_OF_THE_TAB: u64 = 10;

const KEY: u8 = 2;
const CLIPBOARD: u8 = 10;
const READ_THE_CLIPBOARD: u8 = 9;
const OPEN_AN_ADDRESS: u8 = 10;
const SHOW_IN_THE_FINDER: u8 = 11;
const OPEN_AS_PLAIN_TEXT: u8 = 23;

const FILES_THAT_ARE_WRITTEN_WHOLE: [&str; 3] = ["settings.scm", "AGENTS.md", "CLAUDE.md"];
const GIVE_INPUT: [&str; 2] = ["send-text", "paste"];
const DEFINE_AT_THE_TOP_ALONE: [&str; 2] = ["define", "refusal-reason"];

struct Home {
    path: PathBuf,
}

impl Drop for Home {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.path).unwrap_or_default();
    }
}

impl Home {
    fn named(name: &str) -> Self {
        let path = temp_dir().join(format!("hn-{name}-{}", process::id()));
        fs::create_dir_all(path.join(".config/hanji")).unwrap();
        fs::create_dir_all(path.join("holder")).unwrap();
        let path = path.canonicalize().unwrap();
        fs::write(path.join("of-another"), "nothing of hanji").unwrap();
        Self { path }
    }

    fn write_the_configuration(&self) {
        let folder = self.path.join(".config/hanji");
        fs::write(folder.join("keys.scm"), "(define read-by-load 1)").unwrap();
        fs::write(folder.join("init.scm"), configuration()).unwrap();
    }

    fn log(&self) -> String {
        let log = self.path.join("Library/Logs/hanji/configuration.log");
        fs::read_to_string(log).unwrap_or_default()
    }

    fn rules_for(&self, program: &str) -> PathBuf {
        let home = self.path.display();
        let folder_of_the_program = Path::new(program).parent().unwrap().display();
        let folders_that_are_watched: Vec<String> = self
            .path
            .join(".config/hanji")
            .ancestors()
            .map(|folder| format!("(literal \"{}\")", folder.display()))
            .collect();
        let folders_that_are_watched = folders_that_are_watched.join(" ");
        let files_that_are_written = FILES_THAT_ARE_WRITTEN_WHOLE
            .map(|file| {
                let file = format!("{home}/.config/hanji/{file}");
                format!("(literal \"{file}\") (literal \"{file}.hanji-new\")")
            })
            .join(" ");
        let rules = format!(
            r#"(version 1)
(allow default)
(deny process-fork process-exec* (with send-signal SIGKILL))
(allow process-exec* (literal "{program}"))
(deny network-outbound (remote ip) (with send-signal SIGKILL))
(deny network-outbound (subpath "/") (with send-signal SIGKILL))
(allow network-outbound (literal "{home}/holder/holder.sock"))
(deny file-read-data file-write* (with send-signal SIGKILL))
(allow file-read-data
  (literal "{program}") (literal "{folder_of_the_program}") {folders_that_are_watched}
  (subpath "/System") (subpath "/usr") (subpath "/Library") (subpath "/dev")
  (subpath "/private/var/db"))
(allow file-write-data (literal "/dev/null") (literal "/dev/dtracehelper"))
(allow file-read-data
  (subpath "{home}/.config/hanji")
  (literal "{home}/holder/pairings"))
(allow file-write-create
  (literal "{home}/Library") (literal "{home}/Library/Logs")
  (literal "{home}/Library/Application Support")
  (literal "{home}/Library/Application Support/hanji"))
(allow file-read-data file-write*
  (subpath "{home}/Library/Application Support/hanji/configuration")
  (subpath "{home}/Library/Application Support/hanji/configuration.new")
  (subpath "{home}/Library/Application Support/hanji/configuration.old")
  (literal "{home}/Library/Application Support/hanji/configuration.relay")
  (literal "{home}/Library/Application Support/hanji/configuration.relay.hanji-new")
  (subpath "{home}/Library/Logs/hanji")
  (literal "{home}/holder/shown-tab")
  (literal "{home}/holder/shown-tab.new")
  (literal "{home}/holder/folders")
  (literal "{home}/holder/folders.new"))
(allow file-write* (literal "{home}/holder/app.sock"))
(allow file-write* (literal "{home}/.config/hanji") {files_that_are_written})
"#
        );
        let path = self.path.join("rules.sb");
        fs::write(&path, rules).unwrap();
        path
    }

    fn end_of(&self, program: &str, words: &[&str]) -> ExitStatus {
        Command::new(SANDBOX)
            .arg("-f")
            .arg(self.rules_for(program))
            .arg(program)
            .args(words)
            .output()
            .unwrap()
            .status
    }

    fn program_that_reaches_nothing_else(&self) -> PathBuf {
        let rules = self.rules_for(PROGRAM);
        let script = self.path.join("inside");
        let text = format!(
            "#!/bin/sh\nexec {SANDBOX} -f '{}' '{PROGRAM}' \"$@\"\n",
            rules.display()
        );
        fs::write(&script, text).unwrap();
        fs::set_permissions(&script, Permissions::from_mode(0o700)).unwrap();
        script
    }
}

fn names() -> Vec<Described> {
    offers::language().unwrap().names().to_vec()
}

fn is_allowed_in_a_part(group: Group) -> bool {
    matches!(
        group,
        Group::Everywhere | Group::Building | Group::BuildingAndRunning
    )
}

fn is_allowed_in_a_command(group: Group) -> bool {
    matches!(
        group,
        Group::Everywhere | Group::Running | Group::LoadingAndRunning | Group::BuildingAndRunning
    )
}

fn is_allowed_in_a_file(group: Group) -> bool {
    matches!(
        group,
        Group::Everywhere | Group::Loading | Group::LoadingAndRunning
    )
}

fn calls_of(is_it: impl Fn(&Described) -> bool) -> String {
    let names = names();
    let examples: Vec<&str> = names
        .iter()
        .filter(|name| is_it(name))
        .map(|name| name.example.as_str())
        .collect();
    examples.join("\n")
}

pub fn stands_in_the_settings(name: &Described) -> bool {
    PlaceName::ALL
        .iter()
        .any(|place| place.word() == name.name && place.stands_in() == PartName::Settings)
}

fn is_called_inside(name: &Described) -> bool {
    !DEFINE_AT_THE_TOP_ALONE.contains(&name.name.as_str())
}

fn gives_input(name: &Described) -> bool {
    GIVE_INPUT.contains(&name.name.as_str())
}

fn configuration() -> String {
    let in_a_file = calls_of(|name| is_allowed_in_a_file(name.allowed));
    let in_the_settings = calls_of(stands_in_the_settings);
    let in_a_part = calls_of(|name| {
        is_allowed_in_a_part(name.allowed)
            && is_called_inside(name)
            && !stands_in_the_settings(name)
    });
    let that_give_input = calls_of(gives_input);
    let others = calls_of(|name| {
        is_allowed_in_a_command(name.allowed) && is_called_inside(name) && !gives_input(name)
    });
    format!(
        "(define-command 'close-window (lambda () (close-window)))
         {in_a_file}
         (define-part :window
           (lambda (view)
             (begin
               {in_a_part}
               (log-message \"each name of a part\")
               (row
                 (agent-list :width 200)
                 (column :grow 1 (agent-terminal :grow 1) (drawer :height (percent 40)))))))
         (define-part :settings
           (lambda (view options)
             (begin {in_the_settings} (log-message \"each name of the settings\") (column))))
         (define-command 'show-the-settings (lambda () (open-settings)))
         (define-command 'leave-the-settings (lambda () (close-settings)))
         (define-command 'give-input
           (lambda () (begin {that_give_input} (log-message \"each name that gives input\"))))
         (define-command 'others
           (lambda ()
             (begin
               (reason-of (select-tab 99))
               {others}
               (log-message \"each other name\"))))
         (bind-key \"cmd+y\" 'show-the-settings)
         (bind-key \"cmd+u\" 'leave-the-settings)
         (bind-key \"cmd+g\" 'give-input)
         (bind-key \"cmd+e\" 'others)"
    )
}

fn bytes_of(text: &str) -> Vec<u8> {
    let length = u32::try_from(text.len()).unwrap().to_le_bytes();
    [length.as_slice(), text.as_bytes()].concat()
}

fn bytes_of_a_press(key: &Key) -> Vec<u8> {
    let letters = &key.letters;
    let texts = [
        &key.text,
        &letters.given,
        &letters.without_modifiers,
        &letters.with_shift,
        &letters.with_command,
    ];
    let texts: Vec<u8> = texts.into_iter().flat_map(|text| bytes_of(text)).collect();
    [
        [1].as_slice(),
        &key.code.to_le_bytes(),
        &key.modifiers.0.to_le_bytes(),
        &texts,
    ]
    .concat()
}

fn answer_to(message: &FromViewer) -> Outcome {
    if let FromViewer::ChangeTabs(asked) = message
        && matches!(asked.change, TabChange::Open(_))
    {
        Outcome::AcceptedWithTab(TabNumber(1))
    } else {
        Outcome::Accepted
    }
}

struct Session {
    app: AppOnAnEnglishSystem,
    answered: usize,
    pasted: usize,
}

impl Session {
    fn answer_the_holder(&mut self) {
        let asked: Vec<_> = self.app.holder.heard[self.answered..]
            .iter()
            .filter(|message| matches!(message, FromViewer::ChangeTabs(_) | FromViewer::Start(_)))
            .filter_map(|message| Some((message.request()?, answer_to(message))))
            .collect();
        self.answered = self.app.holder.heard.len();
        for (request, outcome) in asked {
            self.app.holder.answer(request, outcome);
        }
    }

    fn answer_the_clipboard(&mut self) {
        let questions: Vec<Vec<u8>> = self.app.heard[self.pasted..]
            .iter()
            .filter(|message| message[0] == READ_THE_CLIPBOARD)
            .map(|message| message[1..5].to_vec())
            .collect();
        self.pasted = self.app.heard.len();
        for question in questions {
            let answer = [question, vec![1], bytes_of("pasted")].concat();
            self.app.tell(CLIPBOARD, &answer);
        }
    }

    fn go_on_until(&mut self, home: &Home, is_done: impl Fn(&Self, &str) -> bool) {
        let began = Instant::now();
        loop {
            let log = home.log();
            if is_done(self, &log) {
                return;
            }
            assert_eq!(self.app.how_it_ended(), None, "{log}");
            assert!(began.elapsed() < PATIENCE, "{log}");
            self.app.turn();
            self.answer_the_holder();
            self.answer_the_clipboard();
        }
    }

    fn shows(&self, text: &str) -> bool {
        let picture = self.app.last(PICTURE);
        picture.is_some_and(|picture| holds(picture, text))
    }

    fn press(&mut self, letter: &str) {
        self.app.tell(KEY, &bytes_of_a_press(&command(letter)));
    }

    fn typed(&self) -> String {
        String::from_utf8(self.app.holder.typed_into(AGENT_OF_THE_TAB)).unwrap()
    }

    fn count_of_the_inputs(&self) -> usize {
        let heard = self.app.holder.heard.iter();
        heard
            .filter(|message| matches!(message, FromViewer::Input(_)))
            .count()
    }

    fn asked_of_macos_to_open(&self) -> Vec<&Vec<u8>> {
        let opens = [OPEN_AN_ADDRESS, SHOW_IN_THE_FINDER, OPEN_AS_PLAIN_TEXT];
        let heard = self.app.heard.iter();
        heard
            .filter(|message| opens.contains(&message[0]))
            .collect()
    }
}

fn opens_the_first_file(home: &Home) -> Vec<u8> {
    let first_file = home.path.join(".config/hanji/init.scm");
    let path = bytes_of(first_file.to_str().unwrap());
    [vec![OPEN_AS_PLAIN_TEXT], path].concat()
}

pub fn is_in_force_with_the_saved_option(log: &str) -> bool {
    log.lines()
        .any(|line| line.contains("is in force") && line.contains("settings.scm"))
}

#[test]
fn the_rules_end_a_program_that_reads_starts_or_connects() {
    let home = Home::named("r");
    home.write_the_configuration();
    let of_hanji = home.path.join(".config/hanji/keys.scm");
    let of_another = home.path.join("of-another");

    let read = home.end_of("/bin/cat", &[of_hanji.to_str().unwrap()]);
    assert!(read.success(), "{read}");

    let own: &Path = &home.path.join("new-file");
    let socket = home.path.join("another.sock");
    let _listening = UnixListener::bind(&socket).unwrap();
    for (program, words) in [
        ("/bin/cat", vec![of_another.to_str().unwrap()]),
        ("/usr/bin/touch", vec![own.to_str().unwrap()]),
        ("/usr/bin/env", vec!["/bin/ls"]),
        ("/usr/bin/nc", vec!["-w", "1", "127.0.0.1", "9"]),
        (
            "/usr/bin/nc",
            vec!["-w", "1", "-U", socket.to_str().unwrap()],
        ),
    ] {
        let end = home.end_of(program, &words);
        assert_eq!(end.signal(), Some(ENDED_BY_THE_SANDBOX), "{program}: {end}");
    }
}

#[test]
fn each_name_reaches_the_files_of_the_configuration_and_the_holder_alone() {
    let home = Home::named("n");
    home.write_the_configuration();
    let program = home.program_that_reaches_nothing_else();
    let mut session = Session {
        app: AppOnAnEnglishSystem::started_from(&program, home.path.clone()),
        answered: 0,
        pasted: 0,
    };
    session.go_on_until(&home, |session, _| session.shows("탭 1"));
    session.go_on_until(&home, |_, log| {
        log.contains("is in force") && log.contains("each name of a part")
    });
    session.press("y");
    session.go_on_until(&home, |_, log| log.contains("each name of the settings"));
    session.press("u");
    assert_eq!(session.count_of_the_inputs(), 0);

    session.press("g");
    session.go_on_until(&home, |session, _| session.typed().contains("pasted"));
    assert_eq!(session.typed(), "ls\rpasted");
    let given = session.count_of_the_inputs();

    session.press("e");
    session.go_on_until(&home, |_, log| {
        log.contains("each other name") && is_in_force_with_the_saved_option(log)
    });
    assert_eq!(session.count_of_the_inputs(), given);
    assert_eq!(session.app.how_it_ended(), None);
    let log = home.log();
    let refused: Vec<&str> = log
        .lines()
        .filter(|line| line.contains("refused"))
        .collect();
    assert_eq!(refused.len(), 2, "{refused:?}");
    assert!(refused[0].contains("select-tab"), "{refused:?}");
    assert!(
        refused[1].contains("start-in was refused: set-in-a-file"),
        "{refused:?}"
    );
    let folders = fs::read_to_string(home.path.join("holder/folders"));
    assert_eq!(folders.unwrap(), r#"["~/.config/hanji","~/work"]"#);
    assert_eq!(
        session.asked_of_macos_to_open(),
        [&opens_the_first_file(&home)]
    );
}
