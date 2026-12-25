#![cfg(test)]

use std::alloc::System;
use std::env::temp_dir;
use std::fs;
use std::process;
use std::time::Instant;

use cap::Cap;
use hanji_app::configuration::definitions::Order;
use hanji_app::configuration::folder::Folder;
use hanji_app::configuration::loading::ReadFiles;
use hanji_app::configuration::offers;
use hanji_app::configuration::request::Effect;
use hanji_app::configuration::runtime::{Runtime, Start};
use hanji_app::configuration::shipped::{ClaudeCommands, Shipped, SourceFile};
use hanji_app::configuration::view::{Condition, View, ViewedTab};
use hanji_lisp::{Content, Kind, Language};
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::Tab;

#[global_allocator]
static SYSTEM: Cap<System> = Cap::new(System, usize::MAX);

const BYTES_OF_A_FILE_PAST_THE_SIZE: usize = 2 * 1_024 * 1_024;
const EACH_WAY: usize = 1_000;
const SAVES: usize = 100;

const DEFAULT: &str = "
(define-part :tab-bar (lambda (view) (row)))
(define-part :agent-list (lambda (view) (column)))
(define-part :window (lambda (view) (column (tab-bar) (agent-list) (agent-terminal))))";

const OF_THE_USER: &str = r#"
(define (doubled times)
  (let grow ((text "0123456789abcdef") (left times))
    (if (= left 0) text (grow (string-append text text) (- left 1)))))
(define-command 'make-a-mebibyte
  (lambda () (log-message (number->string (string-length (doubled 15))))))
(define-command 'fail (lambda () (error "no tab" (doubled 8))))
(define-command 'pass-the-limit (lambda () (doubled 40)))
(define-part :agent-list
  (lambda (view)
    (begin
      (log-message (get (car (get view :tabs)) :name))
      (column (map (lambda (tab) (text (get tab :name))) (get view :tabs))))))"#;

const THAT_FAILS: &str = "(define names (iota 1000)) (car '())";

struct App {
    runtime: Runtime,
    language: Language,
}

fn view_with_the_name(name: &str) -> View {
    let tab = Tab {
        number: TabNumber(1),
        name: name.to_owned(),
        place: String::new(),
        folder: "~/work".to_owned(),
        agent: TerminalNumber(10),
        drawer: None,
        drawer_is_open: false,
        last_report_was_seen: false,
    };
    View {
        selected: Some(tab.number),
        tabs: vec![ViewedTab {
            tab,
            condition: Condition::Running,
            status: None,
            is_the_shell_running: false,
        }],
        ..View::default()
    }
}

impl App {
    fn started() -> Self {
        let language = offers::language().unwrap();
        let shipped = Shipped {
            files: vec![SourceFile {
                name: "init.scm".to_owned(),
                text: DEFAULT.to_owned(),
            }],
            claude: ClaudeCommands::default(),
        };
        let runtime = Runtime::of(
            (language.clone(), shipped),
            view_with_the_name("first"),
            Start::With {
                user: None,
                copy: None,
            },
        );
        let mut app = Self { runtime, language };
        app.settle();
        app.save(OF_THE_USER);
        assert!(app.settle().contains("the configuration of the user"));
        app
    }

    fn save(&mut self, text: &str) {
        let read = ReadFiles::read(&self.language, |_| Content::Bytes(text.as_bytes().to_vec()));
        self.runtime.take_the_files(Some(read));
    }

    fn run(&mut self, command: &str) {
        self.runtime.run(Order {
            command: command.to_owned(),
            arguments: Vec::new(),
        });
    }

    fn settle(&mut self) -> String {
        let now = Instant::now();
        let mut log = Vec::new();
        while self.runtime.has_work() || self.runtime.wants_a_frame() {
            self.runtime.a_frame_is_due();
            self.runtime.advance(now);
            let effects = self.runtime.effects().into_iter();
            log.extend(effects.filter_map(|effect| {
                if let Effect::Log(text) = effect {
                    Some(text)
                } else {
                    None
                }
            }));
        }
        log.join("\n")
    }
}

fn holds_the_same_after(times: usize, (ending, begin): (&str, impl Fn(&mut App, usize))) {
    let mut app = App::started();
    begin(&mut app, 1);
    assert!(app.settle().contains(ending), "{ending}");
    let bytes_after_the_first = SYSTEM.allocated();

    for time in 2..=times {
        begin(&mut app, time);
        assert!(app.settle().contains(ending), "{ending}, time {time}");
    }

    assert_eq!(SYSTEM.allocated(), bytes_after_the_first, "{ending}");
}

fn commands_leave_nothing_behind() {
    for (command, ending) in [
        ("make-a-mebibyte", "log-message: 524288"),
        ("fail", ": raised: "),
        ("pass-the-limit", ": limit-memory: "),
    ] {
        holds_the_same_after(EACH_WAY, (ending, |app, _| app.run(command)));
    }
}

fn a_loading_that_fails_leaves_nothing_behind() {
    holds_the_same_after(EACH_WAY, (": type: ", |app, _| app.save(THAT_FAILS)));
}

fn a_part_that_is_built_again_leaves_one_tree() {
    holds_the_same_after(
        EACH_WAY,
        ("log-message: name", |app, time| {
            let name = if time.is_multiple_of(2) {
                "name a"
            } else {
                "name b"
            };
            app.runtime.set_the_view(view_with_the_name(name));
        }),
    );
}

fn a_configuration_that_is_saved_again_leaves_one_configuration() {
    let in_force = "the configuration of the user is in force";
    holds_the_same_after(SAVES, (in_force, |app, _| app.save(OF_THE_USER)));
}

fn a_file_past_the_size_is_refused_without_room_for_it() {
    let home = temp_dir().join(format!("hanji-app-memory-{}", process::id()));
    let folder = Folder::of_the_user(&home);
    fs::create_dir_all(&folder.root).unwrap();
    let spaces = " ".repeat(BYTES_OF_A_FILE_PAST_THE_SIZE);
    fs::write(folder.path_of("init.scm"), spaces).unwrap();
    let language = offers::language().unwrap();

    let less_than_the_file = SYSTEM.allocated() + BYTES_OF_A_FILE_PAST_THE_SIZE - 1;
    SYSTEM.set_limit(less_than_the_file).unwrap();
    let read = folder.read(&language);
    SYSTEM.set_limit(usize::MAX).unwrap();

    let failures = read.unwrap().loading.unwrap_err();
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].kind, Kind::Read);
    assert_eq!(failures[0].place.to_string(), "init.scm:1:1");
    assert!(failures[0].message.contains("1 MiB"), "{}", failures[0]);
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn what_an_evaluation_and_a_large_file_hold_is_bounded() {
    commands_leave_nothing_behind();
    a_loading_that_fails_leaves_nothing_behind();
    a_part_that_is_built_again_leaves_one_tree();
    a_configuration_that_is_saved_again_leaves_one_configuration();
    a_file_past_the_size_is_refused_without_room_for_it();
}
