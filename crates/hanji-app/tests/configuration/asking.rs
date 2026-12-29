#![cfg(test)]

use std::time::Duration;

use hanji_configuration::request::{Act, Effect, EndOfTheRows, FolderSource, TabRequest, Typed};
use hanji_configuration::runtime::Start;
use hanji_configuration::view::{Condition, Connection, TerminalOfATab, View, ViewedTab};
use hanji_lisp::Data;
use hanji_protocol::answer::{Outcome, Refusal, WouldStop};
use hanji_protocol::numbers::{Numbering, TabNumber, TerminalNumber};
use hanji_protocol::tabs::Command;

use crate::world::{
    Answer, World, claude, command_with, is_true, order, read, tab, three_tabs, view_of,
    with_an_open_drawer, word,
};

fn command(words: &[&str]) -> Command {
    Command {
        program: words[0].to_owned(),
        arguments: words[1..].iter().map(|word| (*word).to_owned()).collect(),
    }
}

fn shipped(words: &[String]) -> Command {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    command(&words)
}

fn world_with_answers(body: &str, answers: Vec<Answer>) -> World {
    let mut world = World::with_the_command(body);
    world.answers = answers.into();
    world.run("go");
    world
}

#[test]
fn a_tab_is_opened_and_named() {
    let world = World::after("(name-tab (open-tab) \"review\")");

    assert_eq!(
        world.requests(),
        vec![
            TabRequest::Open {
                folder: "~/".to_owned(),
                folder_source: FolderSource::TheConfiguration,
                start: shipped(&claude().start),
                resume: Some(shipped(&claude().resume)),
            },
            TabRequest::Name {
                tab: TabNumber(100),
                name: "review".to_owned(),
            },
        ]
    );
}

#[test]
fn a_tab_whose_agent_works_is_refused_at_once_and_the_window_asks() {
    let needs = Answer::Refuses(Refusal::NeedsConfirmation(WouldStop::TheAgent));
    let world = world_with_answers(
        "(set-value! 'seen (refusal-reason (close-tab 1)))",
        vec![needs],
    );

    assert_eq!(world.seen(), word("needs-confirmation"));
    assert_eq!(world.runtime.question().unwrap().tab, TabNumber(1));
}

#[test]
fn the_view_after_an_answer_holds_the_new_tab() {
    let world = World::after(
        "(let ((id (open-tab)))
           (set-value! 'seen (any (lambda (tab) (= (get tab :id) id)) (get (view) :tabs))))",
    );

    assert!(is_true(&world.seen()));
}

#[test]
fn a_tab_with_a_command_of_its_own_has_no_resume_command_and_is_shown() {
    let world = World::after("(open-tab :command '(\"codex\"))");

    assert_eq!(
        world.requests(),
        vec![TabRequest::Open {
            folder: "~/".to_owned(),
            folder_source: FolderSource::TheConfiguration,
            start: command(&["codex"]),
            resume: None,
        }]
    );
    assert_eq!(world.acts(), vec![Act::ShowTheNewTab(TabNumber(100))]);
}

#[test]
fn a_tab_has_the_folder_and_the_resume_command_that_the_call_gives() {
    let world = World::after(
        "(open-tab :folder \"~/b\" :command '(\"codex\")
                   :resume-command '(\"codex\" \"resume\" \"{session}\"))",
    );

    assert_eq!(
        world.requests(),
        vec![TabRequest::Open {
            folder: "~/b".to_owned(),
            folder_source: FolderSource::TheCall,
            start: command(&["codex"]),
            resume: Some(command(&["codex", "resume", "{session}"])),
        }]
    );
}

#[test]
fn a_tab_without_a_folder_or_a_start_command_is_not_asked_for() {
    for (body, option) in [
        ("(open-tab :command '(\"codex\"))", ":new-tab-folder"),
        ("(open-tab :folder \"~/a\")", ":new-tab-command"),
    ] {
        let start = Start::With {
            user: Some(read(&[("init.scm", &command_with(body))])),
            copy: None,
        };
        let mut world = World::started(("", three_tabs()), start);

        world.run("go");

        let failure = world.failure();
        assert!(failure.contains(": value: "), "{body}: {failure}");
        assert!(failure.contains(option), "{body}: {failure}");
        assert_eq!(world.requests(), []);
    }
}

#[test]
fn a_tab_closes_without_a_question() {
    let world = World::after("(set-value! 'seen (close-tab 2))");

    assert!(is_true(&world.seen()));
    assert!(world.runtime.view().tab(TabNumber(2)).is_none());
    assert!(world.runtime.question().is_none());
}

#[test]
fn the_tab_is_closed_when_the_user_confirms() {
    let needs = Answer::Refuses(Refusal::NeedsConfirmation(WouldStop::Both));
    let mut world = world_with_answers("(close-tab 1)", vec![needs]);
    world.forget();

    world.runtime.answer_the_question(true);
    world.advance();

    assert_eq!(
        world.requests(),
        vec![TabRequest::Close {
            tab: TabNumber(1),
            is_confirmed: true,
        }]
    );
    assert!(world.runtime.view().tab(TabNumber(1)).is_none());
}

#[test]
fn each_of_the_other_operations_gives_true() {
    let world = World::after(
        "(set-value! 'seen
           (list (move-tab 3 1) (name-tab 3 #f) (open-drawer 3) (close-drawer 3)))",
    );

    assert_eq!(world.seen(), Data::List(vec![Data::Boolean(true); 4]));
    let third = TabNumber(3);
    assert_eq!(
        world.requests(),
        vec![
            TabRequest::Move {
                tab: third,
                place_from_1: 1,
            },
            TabRequest::Name {
                tab: third,
                name: String::new(),
            },
            TabRequest::OpenDrawer(third),
            TabRequest::CloseDrawer(third),
        ]
    );
}

#[test]
fn the_view_after_each_operation_holds_its_change() {
    let world = World::after(
        "(let ((third (lambda () (find (lambda (tab) (= (get tab :id) 3)) (get (view) :tabs))))
               (first (lambda () (get (car (get (view) :tabs)) :id))))
           (move-tab 3 1)
           (let ((place (first)))
             (name-tab 3 \"review\")
             (let ((name (get (third) :name)))
               (open-drawer 3)
               (let ((open (get (third) :drawer)))
                 (close-drawer 3)
                 (let ((closed (get (third) :drawer)))
                   (close-tab 3)
                   (set-value! 'seen (list place name open closed (third))))))))",
    );

    assert_eq!(
        world.seen(),
        Data::List(vec![
            Data::Integer(3),
            Data::Text("review".to_owned()),
            Data::Boolean(true),
            Data::Boolean(false),
            Data::Boolean(false),
        ])
    );
}

#[test]
fn text_for_the_agent_is_sent_without_waiting() {
    let world = World::after("(set-value! 'seen (send-text 2 :agent \"ls\"))");

    assert!(is_true(&world.seen()));
    assert_eq!(
        world.acts(),
        vec![Act::Type {
            terminal: TerminalNumber(20),
            pieces: vec![Typed::Text("ls".to_owned())],
        }]
    );
}

#[test]
fn a_line_for_the_shell_ends_with_the_key_enter() {
    let view = view_of(vec![with_an_open_drawer(tab(1, "하나"))]);
    let mut world = World::seeing(&command_with("(send-text 1 :drawer \"ls\\n\")"), view);

    world.run("go");

    assert_eq!(
        world.acts(),
        vec![Act::Type {
            terminal: TerminalNumber(11),
            pieces: vec![Typed::Text("ls".to_owned()), Typed::Enter],
        }]
    );
}

fn reason_without_a_program(condition: Condition, terminal: &str) -> World {
    let view = view_of(vec![ViewedTab {
        condition,
        ..tab(1, "하나")
    }]);
    let body = format!("(set-value! 'seen (refusal-reason (send-text 1 {terminal} \"ls\")))");
    let mut world = World::seeing(&command_with(&body), view);
    world.run("go");
    world
}

#[test]
fn an_agent_that_has_ended_gets_no_text() {
    let world = reason_without_a_program(Condition::Ended, ":agent");

    assert_eq!(world.seen(), word("not-running"));
    assert_eq!(world.acts(), []);
}

#[test]
fn an_agent_that_was_not_started_and_a_missing_shell_get_no_text() {
    for (condition, terminal) in [(Condition::Off, ":agent"), (Condition::Running, ":drawer")] {
        let world = reason_without_a_program(condition, terminal);

        assert_eq!(world.seen(), word("not-running"), "{terminal}");
        assert!(world.acts().is_empty(), "{terminal}");
    }
}

#[test]
fn a_text_past_the_limit_is_not_sent() {
    let world = World::after(
        "(send-text 1 :agent
           (fold (lambda (index text) (string-append text text)) \"0123456789abcdef\" (iota 13)))",
    );

    assert!(world.failure().contains(": value: "), "{}", world.failure());
    assert!(world.failure().contains("64 KiB"), "{}", world.failure());
    assert_eq!(world.acts(), []);
}

#[test]
fn a_command_goes_on_with_its_branch_for_a_refusal() {
    let world = world_with_answers(
        "(set-value! 'seen (if (refused? (open-tab)) 'refused 'opened))",
        vec![Answer::Refuses(Refusal::TooManyTabs)],
    );

    assert_eq!(world.seen(), word("refused"));
}

#[test]
fn a_command_goes_on_with_its_branch_for_an_opened_tab() {
    let world = World::after("(set-value! 'seen (if (refused? (open-tab)) 'refused 'opened))");

    assert_eq!(world.seen(), word("opened"));
}

#[test]
fn without_the_holder_a_request_is_refused_at_once() {
    let view = View {
        connection: Connection::Lost,
        ..three_tabs()
    };
    let body = "(set-value! 'seen (refusal-reason (open-tab)))";
    let mut world = World::seeing(&command_with(body), view);

    world.run("go");

    assert_eq!(world.seen(), word("disconnected"));
    assert_eq!(world.requests(), []);
}

#[test]
fn each_reason_is_read_as_a_symbol() {
    let refusals = [
        Refusal::TerminalUnknown,
        Refusal::AlreadyRunning,
        Refusal::TooManyShown,
        Refusal::SizeRefused,
        Refusal::CountRefused,
        Refusal::HistoryChanged(Numbering(1)),
        Refusal::FolderMissing {
            folder: "~/a".to_owned(),
        },
        Refusal::CommandMissing {
            program: "codex".to_owned(),
        },
        Refusal::ShellNotStarted,
        Refusal::StartTimedOut,
        Refusal::NoTerminal,
        Refusal::NoMemory,
        Refusal::NeedsConfirmation(WouldStop::TheAgent),
        Refusal::NoSuchTab,
        Refusal::NoSuchPlace,
        Refusal::NameTooLong,
        Refusal::TooManyTabs,
        Refusal::SessionRefused,
        Refusal::TellRefused,
        Refusal::TextTooLong,
        Refusal::TextEmpty,
        Refusal::SessionUnknown,
        Refusal::NotRunning,
        Refusal::StatusMissing,
        Refusal::AgentBlocked,
        Refusal::PasteNotMarked,
        Refusal::InputFull,
    ];
    for refusal in refusals {
        let reason = refusal.to_string();
        let world = world_with_answers(
            "(set-value! 'seen (refusal-reason (open-tab)))",
            vec![Answer::Refuses(refusal)],
        );
        assert_eq!(world.seen(), word(&reason));
    }
    let of_the_app = [
        ("(focus :drawer)", "drawer-closed"),
        ("(edit-name 9)", "no-such-tab"),
    ];
    for (call, reason) in of_the_app {
        let world = World::after(&format!("(set-value! 'seen (refusal-reason {call}))"));
        assert_eq!(world.seen(), word(reason));
    }
}

#[test]
fn a_refusal_that_is_used_as_a_tab_is_an_error_with_its_reason() {
    let world = world_with_answers(
        "(name-tab (open-tab) \"review\")",
        vec![Answer::Refuses(Refusal::TooManyTabs)],
    );

    assert!(world.failure().contains(": type: "), "{}", world.failure());
    assert!(
        world.failure().contains("too-many-tabs"),
        "{}",
        world.failure()
    );
    assert_eq!(world.requests().len(), 1);
}

#[test]
fn the_list_shows_a_new_status_while_a_command_waits() {
    let mut world = World::with_the_command("(set-value! 'seen (open-tab))");
    world.answers.push_back(Answer::Waits);
    world.run("go");

    world.change_the_view(|view| "결제".clone_into(&mut view.tabs[1].tab.name));
    world.wait(Duration::from_secs(2));
    assert!(world.list().contains(&"결제".to_owned()));
    assert_eq!(world.seen(), Data::Boolean(false));

    world.accept_what_waits();
    assert_eq!(world.seen(), Data::Integer(100));
}

#[test]
fn a_waiting_command_leaves_the_loop_nothing_to_do() {
    let mut world = World::with_the_command("(open-tab)");
    world.answers.push_back(Answer::Waits);
    world.run("go");

    assert!(!world.runtime.has_work());
    assert!(world.runtime.next_change().is_some());
}

#[test]
fn a_start_that_the_holder_gives_up_is_a_refusal() {
    let mut world = World::with_the_command("(set-value! 'seen (refusal-reason (open-tab)))");
    world.answers.push_back(Answer::Waits);
    world.run("go");
    world.wait(Duration::from_secs(10));

    let (question, _) = world.waiting.take().unwrap();
    world.tell((question, Outcome::Refused(Refusal::StartTimedOut)));
    world.settle();

    assert_eq!(world.seen(), word("start-timed-out"));
}

#[test]
fn a_command_ends_after_15_seconds_without_an_answer_and_the_next_one_runs() {
    let mut world = World::with_the_command("(open-tab)");
    world.answers.push_back(Answer::Waits);
    world.run("go");
    world.runtime.run(order("new-tab"));

    world.wait(Duration::from_millis(14_999));
    assert_eq!(world.requests().len(), 1);
    world.wait(Duration::from_millis(1));

    assert_eq!(world.count_in_the_log("limit-waiting"), 1);
    assert_eq!(world.count_in_the_log("may still do"), 1);
    assert_eq!(world.requests().len(), 2);
}

#[test]
fn the_waits_of_one_command_add_up() {
    let mut world = World::with_the_command("(begin (open-tab) (open-tab) (open-tab))");
    world
        .answers
        .extend([Answer::Waits, Answer::Waits, Answer::Waits]);
    world.run("go");
    for _ in 0..2 {
        world.wait(Duration::from_secs(6));
        world.accept_what_waits();
    }

    world.wait(Duration::from_millis(2_999));
    assert_eq!(world.count_in_the_log("limit-waiting"), 0);
    world.wait(Duration::from_millis(1));
    assert_eq!(world.count_in_the_log("limit-waiting"), 1);
}

#[test]
fn the_second_viewer_is_not_asked_when_a_tab_is_shown() {
    let world = World::after("(select-tab 2)");

    assert_eq!(world.acts(), vec![Act::ShowTheTab(TabNumber(2))]);
    assert_eq!(world.requests(), []);
}

#[test]
fn a_closed_drawer_gets_no_keys() {
    let world = World::after("(set-value! 'seen (refusal-reason (focus :drawer)))");

    assert_eq!(world.seen(), word("drawer-closed"));
    assert_eq!(world.acts(), []);
}

fn world_with_a_drawer(body: &str) -> World {
    let view = view_of(vec![with_an_open_drawer(tab(1, "하나"))]);
    let mut world = World::seeing(&command_with(body), view);
    world.run("go");
    world
}

#[test]
fn the_keys_are_given_to_each_terminal() {
    let world = world_with_a_drawer("(set-value! 'seen (list (focus :drawer) (focus :agent)))");

    assert_eq!(world.seen(), Data::List(vec![Data::Boolean(true); 2]));
    assert_eq!(
        world.acts(),
        vec![
            Act::GiveTheKeysTo(TerminalOfATab::Drawer),
            Act::GiveTheKeysTo(TerminalOfATab::Agent),
        ]
    );
}

#[test]
fn no_operation_on_the_app_asks_the_holder() {
    let world = world_with_a_drawer(
        "(set-value! 'seen
           (list (select-tab 1) (focus :drawer) (copy) (paste) (scroll-by 1) (scroll-to :end)
                 (set-font-size! 16) (edit-name 1) (close-window) (reload-configuration)
                 (open-find) (toggle-quick-terminal)))",
    );

    assert_eq!(world.seen(), Data::List(vec![Data::Boolean(true); 12]));
    assert_eq!(world.requests(), []);
}

#[test]
fn the_find_bar_is_opened_over_a_tab_alone() {
    let with_a_tab = view_of(vec![tab(1, "하나")]);
    let cases = [
        (with_a_tab, Data::Boolean(false), vec![Act::OpenTheFindBar]),
        (view_of(Vec::new()), word("no-tab-shown"), Vec::new()),
    ];
    for (view, refusal, acts) in cases {
        let call = "(let ((given (open-find)))
                      (set-value! 'seen (and (refused? given) (refusal-reason given))))";
        let mut world = World::seeing(&command_with(call), view);

        world.run("go");

        assert_eq!((world.seen(), world.acts()), (refusal, acts));
    }
}

#[test]
fn a_name_is_edited_where_a_list_of_the_user_shows_it() {
    let mut world = World::with(
        "(define-part :agent-list (lambda (view) (row (text :name-of 3 \"review\"))))
         (define-command 'go (lambda () (edit-name 3)))",
    );

    world.run("go");

    assert_eq!(world.acts(), vec![Act::EditTheNameOf(TabNumber(3))]);
}

#[test]
fn a_name_that_no_text_shows_is_not_edited() {
    let mut world = World::with(&format!(
        "(define-part :agent-list (lambda (view) (row))) {}",
        command_with("(set-value! 'seen (refusal-reason (edit-name 3)))")
    ));

    world.run("go");

    assert_eq!(world.seen(), word("no-name-shown"));
}

#[test]
fn text_is_copied_and_pasted_by_the_window() {
    assert_eq!(
        World::after("(begin (copy) (paste))").acts(),
        vec![Act::Copy, Act::Paste]
    );
}

#[test]
fn the_rows_are_moved_to_an_end() {
    assert_eq!(
        World::after("(begin (scroll-to :start) (scroll-to :end))").acts(),
        vec![
            Act::ScrollTo(EndOfTheRows::Start),
            Act::ScrollTo(EndOfTheRows::End),
        ]
    );
}

#[test]
fn the_rows_are_moved_by_a_count() {
    assert_eq!(
        World::after("(begin (scroll-by -5) (scroll-by 2))").acts(),
        vec![Act::ScrollBy(-5), Act::ScrollBy(2)]
    );
}

#[test]
fn the_size_of_the_font_is_set_until_the_option_changes() {
    let mut world = World::after("(set-font-size! 16)");
    assert_eq!(world.acts(), vec![Act::SetTheSizeOfTheFont(16.0)]);

    world.save("(set-options! :font-size 18)");

    let description = world.runtime.layers().options.description();
    assert_eq!(description.fonts.size, Some(18.0));
}

#[test]
fn a_command_closes_the_window() {
    assert_eq!(
        World::after("(close-window)").acts(),
        vec![Act::CloseTheWindow]
    );
}

#[test]
fn the_configuration_is_read_after_the_command_has_ended() {
    let world = World::after("(begin (reload-configuration) (name-tab 3 \"review\"))");

    let is_named = |effect: &Effect| matches!(effect, Effect::Ask { .. });
    let is_read = |effect: &Effect| *effect == Effect::ReadTheConfigurationAgain;
    let named = world.effects.iter().position(is_named).unwrap();
    let read = world.effects.iter().position(is_read).unwrap();
    assert!(named < read);
}

#[test]
fn a_place_that_does_not_exist_is_refused_by_the_holder() {
    let world = world_with_answers(
        "(set-value! 'seen (list (refusal-reason (move-tab 1 5))
                                 (refusal-reason (move-tab 1 9000000000))))",
        vec![Answer::Refuses(Refusal::NoSuchPlace); 2],
    );

    let move_to = |place_from_1: u32| TabRequest::Move {
        tab: TabNumber(1),
        place_from_1,
    };
    assert_eq!(world.requests(), vec![move_to(5), move_to(u32::MAX)]);
    let reason = word("no-such-place");
    assert_eq!(world.seen(), Data::List(vec![reason.clone(), reason]));
}

#[test]
fn a_number_that_no_font_and_no_place_has_changes_nothing() {
    for body in [
        "(set-font-size! 200)",
        "(set-font-size! 5)",
        "(move-tab 3 0)",
    ] {
        let world = World::after(body);

        assert!(world.failure().contains(": value: "), "{body}");
        assert_eq!(world.runtime.view(), &three_tabs(), "{body}");
        assert_eq!(world.requests(), Vec::new(), "{body}");
        assert_eq!(world.acts(), Vec::new(), "{body}");
    }
}
