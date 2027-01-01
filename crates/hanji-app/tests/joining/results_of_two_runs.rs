#![cfg(test)]

use std::collections::BTreeSet;
use std::env::temp_dir;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process;
use std::time::{Duration, Instant};

use hanji_configuration::offers;
use hanji_lisp::{Described, Group};
use hanji_protocol::answer::Outcome;
use hanji_protocol::viewer::FromViewer;

use crate::english_system::{AppOnAnEnglishSystem, PICTURE};
use crate::pressed_keys::command;
use crate::what_the_names_reach::{is_in_force_with_the_saved_option, stands_in_the_settings};

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-app");
const PATIENCE: Duration = Duration::from_secs(60);
const KEY: u8 = 2;
const CLIPBOARD: u8 = 10;
const READ_THE_CLIPBOARD: u8 = 9;

const STAND_AT_THE_TOP_AS_THEY_ARE: [&str; 3] = ["define", "load", "refusal-reason"];
const WRITTEN: &str = r##"
(define (written value)
  (cond
    ((refused? value) (symbol->string (refusal-reason value)))
    ((boolean? value) (if value "#t" "#f"))
    ((number? value) (number->string value))
    ((string? value) value)
    ((symbol? value) (symbol->string value))
    ((null? value) "()")
    ((pair? value)
     (string-append "(" (written (car value)) " . " (written (cdr value)) ")"))
    ((table? value)
     (string-join
       (map (lambda (name)
              (string-append (symbol->string name) " " (written (get value name))))
            (keys value))
       ", "))
    ((procedure? value) "a function")
    (else "a value of the app")))"##;
const ONE_ENVIRONMENT: &str = "LANG=ko_KR.UTF-8 LC_ALL=ko_KR.UTF-8 TZ=Asia/Seoul USER=one \
     LOGNAME=one SHELL=/bin/zsh TERM=dumb EDITOR=vi ONLY_HERE=1";
const ANOTHER_ENVIRONMENT: &str = "LANG=C LC_ALL=C TZ=America/New_York USER=another \
     LOGNAME=another SHELL=/bin/bash TERM=xterm-256color EDITOR=nano ONLY_THERE=2";

fn is_logged(name: &Described) -> bool {
    !STAND_AT_THE_TOP_AS_THEY_ARE.contains(&name.name.as_str())
}

fn call_that_logs(name: &Described) -> String {
    let Described { name, example, .. } = name;
    format!("(log-message (string-append \"{name} gives \" (written {example})))")
}

fn calls_that_log(names: &[Described], is_called: impl Fn(&Described) -> bool) -> String {
    names
        .iter()
        .filter(|name| is_logged(name) && is_called(name))
        .map(call_that_logs)
        .collect::<Vec<_>>()
        .join("\n")
}

fn configuration(names: &[Described]) -> String {
    let as_they_are: Vec<&str> = names
        .iter()
        .filter(|name| !is_logged(name))
        .map(|name| name.example.as_str())
        .collect();
    let as_they_are = as_they_are.join("\n");
    let in_a_file = calls_that_log(names, |name| {
        matches!(
            name.allowed,
            Group::Everywhere | Group::Loading | Group::LoadingAndRunning
        )
    });
    let in_the_settings = calls_that_log(names, stands_in_the_settings);
    let in_a_part = calls_that_log(names, |name| {
        matches!(name.allowed, Group::Building | Group::BuildingAndRunning)
            && !stands_in_the_settings(name)
    });
    let in_a_command = calls_that_log(names, |name| {
        matches!(
            name.allowed,
            Group::Running | Group::LoadingAndRunning | Group::BuildingAndRunning
        )
    });
    format!(
        "{WRITTEN}
         (define-command 'close-window (lambda () (close-window)))
         {as_they_are}
         {in_a_file}
         (define-part :window
           (lambda (view)
             (begin
               {in_a_part}
               (row (agent-list :width 200) (agent-terminal :grow 1)))))
         (define-part :settings
           (lambda (view options) (begin {in_the_settings} (column))))
         (define-command 'show-the-settings (lambda () (open-settings)))
         (define-command 'leave-the-settings (lambda () (close-settings)))
         (define-command 'call-each
           (lambda ()
             (begin
               (log-message
                 (string-append \"refusal-reason gives \"
                   (written (refusal-reason (select-tab 99)))))
               {in_a_command}
               (log-message \"each name was called\"))))
         (bind-key \"cmd+y\" 'show-the-settings)
         (bind-key \"cmd+u\" 'leave-the-settings)
         (bind-key \"cmd+g\" 'call-each)"
    )
}

fn new_home() -> PathBuf {
    let home = temp_dir().join(format!("hr-{}", process::id()));
    fs::create_dir_all(home.join("holder")).unwrap();
    fs::create_dir_all(home.join(".config/hanji")).unwrap();
    home
}

fn program_with(environment: &str, home: &Path) -> PathBuf {
    let program = home.join("with-an-environment");
    let text = format!("#!/bin/sh\nexec /usr/bin/env {environment} '{PROGRAM}' \"$@\"\n");
    fs::write(&program, text).unwrap();
    fs::set_permissions(&program, Permissions::from_mode(0o700)).unwrap();
    program
}

fn bytes_of(text: &str) -> Vec<u8> {
    let length = u32::try_from(text.len()).unwrap().to_le_bytes();
    [length.as_slice(), text.as_bytes()].concat()
}

fn press_command_and(app: &mut AppOnAnEnglishSystem, letter: &str) {
    let key = command(letter);
    let letters = &key.letters;
    let texts = [
        &key.text,
        &letters.given,
        &letters.without_modifiers,
        &letters.with_shift,
        &letters.with_command,
    ];
    let texts: Vec<u8> = texts.into_iter().flat_map(|text| bytes_of(text)).collect();
    let [code, modifiers] = [
        key.code.to_le_bytes().to_vec(),
        key.modifiers.0.to_le_bytes().to_vec(),
    ];
    app.tell(KEY, &[vec![1], code, modifiers, texts].concat());
}

fn answer_what_was_asked(app: &mut AppOnAnEnglishSystem) {
    for message in app.holder.heard.split_off(0) {
        let is_a_change = matches!(message, FromViewer::ChangeTabs(_) | FromViewer::Start(_));
        if is_a_change && let Some(request) = message.request() {
            app.holder.answer(request, Outcome::Accepted);
        }
    }
    for message in app.heard.split_off(0) {
        if let [READ_THE_CLIPBOARD, question @ ..] = message.as_slice() {
            let question = question[..4].to_vec();
            app.tell(CLIPBOARD, &[question, vec![1], bytes_of("pasted")].concat());
        }
    }
}

fn wait_for_the_log(
    (app, home): (&mut AppOnAnEnglishSystem, &Path),
    is_done: impl Fn(&str) -> bool,
) -> String {
    let began = Instant::now();
    loop {
        let path = home.join("Library/Logs/hanji/configuration.log");
        let log = fs::read_to_string(path).unwrap_or_default();
        if is_done(&log) {
            return log;
        }
        assert_eq!(app.how_it_ended(), None, "{log}");
        assert!(began.elapsed() < PATIENCE, "{log}");
        app.turn();
        answer_what_was_asked(app);
    }
}

fn results_in(environment: &str, names: &[Described]) -> BTreeSet<String> {
    let home = new_home();
    let folder = home.join(".config/hanji");
    fs::write(folder.join("keys.scm"), "(define read-by-load 1)").unwrap();
    fs::write(folder.join("init.scm"), configuration(names)).unwrap();
    let program = program_with(environment, &home);
    let mut app = AppOnAnEnglishSystem::started_from(&program, home.clone());

    app.wait_until_the_last(PICTURE, &["탭 1"]);
    wait_for_the_log((&mut app, &home), |log| log.contains("is in force"));
    press_command_and(&mut app, "y");
    wait_for_the_log((&mut app, &home), |log| {
        log.contains("terminal-sample gives ")
    });
    press_command_and(&mut app, "u");
    press_command_and(&mut app, "g");
    let log = wait_for_the_log((&mut app, &home), |log| {
        log.contains("each name was called") && is_in_force_with_the_saved_option(log)
    });

    log.lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(_, without_its_time)| without_its_time.to_owned())
        .filter(|line| line.contains(" gives "))
        .collect()
}

#[test]
fn each_name_gives_the_same_in_another_environment_at_another_time() {
    let names = offers::language().unwrap().names().to_vec();

    let one = results_in(ONE_ENVIRONMENT, &names);
    let another = results_in(ANOTHER_ENVIRONMENT, &names);

    let logged = |name: &str| {
        one.iter()
            .any(|line| line.contains(&format!(": {name} gives ")))
    };
    let without_a_result: Vec<&str> = names
        .iter()
        .map(|name| name.name.as_str())
        .filter(|name| !["define", "load"].contains(name) && !logged(name))
        .collect();
    assert_eq!(without_a_result, Vec::<&str>::new());
    assert_eq!(one, another);
}
