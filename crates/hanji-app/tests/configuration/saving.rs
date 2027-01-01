#![cfg(test)]

use std::io::ErrorKind;

use hanji_configuration::chosen_options::ChosenOptions;
use hanji_configuration::definitions::Order;
use hanji_configuration::request::{
    Act, CameFrom, Effect, FolderRequest, FolderSource, NotKept, OnceTheFolderIsReady, TabRequest,
};
use hanji_configuration::runtime::Start;
use hanji_lisp::Data;
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::Command;

use crate::world::{
    DEFAULT, World, command_with, failure_of, is_true, order, read_of_the_user, text, three_tabs,
    word,
};

const THE_SETTINGS_WERE_NOT_SAVED: &str =
    "설정을 저장하지 못했어요. 디스크의 빈 공간과 폴더의 권한을 확인해 주세요";
const THE_FILE_WAS_NOT_READ: &str =
    "settings.scm을 읽지 못해서 저장하지 못했어요. 파일을 지우고 다시 시도해 주세요";
const THE_CONFIGURATION_IS_ON_THIS_COMPUTER: &str =
    "설정은 이 컴퓨터에 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요";
const SIZE: &str = "(save-option :font-size 16)";
const NOT_SAVED: NotKept = NotKept::NotSaved(ErrorKind::StorageFull);

fn reason_of(call: &str) -> String {
    format!("(set-value! 'seen (refusal-reason {call}))")
}

pub fn requests_of_the_folder(world: &World) -> Vec<FolderRequest> {
    let effects = world.effects.iter();
    effects
        .filter_map(|effect| {
            if let Effect::AskTheFolder { request, .. } = effect {
                Some(request.clone())
            } else {
                None
            }
        })
        .collect()
}

fn told_when_the_folder_answers(not_kept: NotKept, body: &str) -> World {
    let mut world = World::with_the_command(body);
    world.answer_of_the_folder = Err(not_kept);
    world.run("go");
    world
}

fn command(words: &[&str]) -> Command {
    Command {
        program: words[0].to_owned(),
        arguments: words[1..].iter().map(|word| (*word).to_owned()).collect(),
    }
}

#[test]
fn a_value_is_given_to_the_folder_and_the_files_are_read_again() {
    let world = World::after(&format!("(set-value! 'seen {SIZE})"));

    let kept = FolderRequest::Keep {
        option: ":font-size".to_owned(),
        value: Data::Integer(16),
    };
    assert_eq!(requests_of_the_folder(&world), [kept]);
    assert!(is_true(&world.seen()));
    assert!(world.effects.contains(&Effect::ReadTheConfigurationAgain));
    assert_eq!(world.notices(), Vec::<String>::new());
}

#[test]
fn a_relay_and_none_are_given_to_the_folder_as_they_are_written() {
    for (written, value) in [
        (
            "\"wss://relay.example.org\"",
            text("wss://relay.example.org"),
        ),
        ("#f", Data::Boolean(false)),
    ] {
        let world = World::after(&format!("(save-option :relay {written})"));

        let kept = FolderRequest::Keep {
            option: ":relay".to_owned(),
            value,
        };
        assert_eq!(requests_of_the_folder(&world), [kept], "{written}");
    }
}

#[test]
fn a_name_and_a_value_that_no_option_takes_end_with_the_error_of_the_form() {
    for option in [
        ":font-size 5",
        ":font-sise 16",
        ":copy-on-select \"yes\"",
        ":new-tab-command '()",
        ":dark-colors (table :cursor \"red\")",
        ":relay \"relay.example.org:443\"",
    ] {
        let world = World::after(&format!("(save-option {option})"));

        let of_the_form = failure_of(&format!("(set-options! {option})"));
        let failure = world.failure();
        for part in [&of_the_form.message, &of_the_form.expected] {
            assert!(failure.contains(part.as_str()), "{option}: {failure}");
        }
        assert_eq!(requests_of_the_folder(&world), []);
    }
}

#[test]
fn an_option_of_a_file_of_the_person_is_refused_and_one_of_the_settings_is_not() {
    let init = command_with(&reason_of(SIZE));
    let sets = "(set-options! :font-size 15)";
    let loads = "(load \"look.scm\")";
    for (files, is_refused) in [
        (vec![("init.scm", format!("{init} {sets}"))], true),
        (
            vec![
                ("init.scm", format!("{init} {loads}")),
                ("look.scm", sets.to_owned()),
            ],
            true,
        ),
        (
            vec![
                ("init.scm", init.clone()),
                ("settings.scm", sets.to_owned()),
            ],
            false,
        ),
    ] {
        let files: Vec<(&str, &str)> = files
            .iter()
            .map(|(name, text)| (*name, text.as_str()))
            .collect();
        let start = Start::With {
            user: read_of_the_user(&files),
            copy: None,
        };
        let mut world = World::started((DEFAULT, three_tabs()), start);

        world.run("go");

        assert_eq!(world.seen() == word("set-in-a-file"), is_refused);
        assert_eq!(requests_of_the_folder(&world).is_empty(), is_refused);
    }
}

#[test]
fn a_value_is_refused_while_the_default_configuration_is_chosen() {
    let default = format!("{DEFAULT} {}", command_with(&reason_of(SIZE)));
    let mut world = World::started((&default, three_tabs()), Start::WithTheDefault);
    world.runtime.choose_the_default(true);
    world.settle();

    world.run("go");

    assert_eq!(world.seen(), word("default-configuration"));
    assert_eq!(requests_of_the_folder(&world), []);
}

#[test]
fn a_value_that_the_folder_did_not_keep_is_refused_with_its_reason_and_told() {
    for (not_kept, reason, sentence) in [
        (NOT_SAVED, "not-saved", THE_SETTINGS_WERE_NOT_SAVED),
        (NotKept::NotRead, "not-read", THE_FILE_WAS_NOT_READ),
    ] {
        let world = told_when_the_folder_answers(not_kept, &reason_of(SIZE));
        assert_eq!(world.seen(), word(reason));
        assert_eq!(world.notices(), Vec::<String>::new());

        let world = told_when_the_folder_answers(not_kept, SIZE);
        assert_eq!(world.notices(), [sentence]);
        assert_eq!(world.count_in_the_log(reason), 1);
        assert!(!world.effects.contains(&Effect::ReadTheConfigurationAgain));
    }
}

#[test]
fn a_size_that_was_saved_ends_the_size_of_the_window_once_it_is_in_force() {
    let init = command_with(SIZE);
    let size = "(set-options! :font-size 16)";
    let files = [("init.scm", init.as_str()), ("settings.scm", size)];
    for (runs_the_command, wanted) in [(true, vec![Act::GoBackToTheDescribedSize]), (false, vec![])]
    {
        let start = Start::With {
            user: read_of_the_user(&files),
            copy: None,
        };
        let mut world = World::started((DEFAULT, three_tabs()), start);
        if runs_the_command {
            world.run("go");
        }
        assert_eq!(world.acts(), []);

        world.save_the_files(&files);

        assert_eq!(world.acts(), wanted);
    }
}

#[test]
fn the_first_file_is_opened_once_the_folder_is_ready() {
    let world = World::after("(set-value! 'seen (edit-configuration))");

    let ready = FolderRequest::MakeReady(OnceTheFolderIsReady::OpensTheFirstFile);
    assert_eq!(requests_of_the_folder(&world), [ready]);
    assert_eq!(world.acts(), [Act::OpenTheFirstFile]);
    assert!(is_true(&world.seen()));
}

#[test]
fn an_operation_whose_folder_cannot_be_made_is_refused_and_opens_nothing() {
    for call in ["(edit-configuration)", "(open-tab-in-configuration)"] {
        let world = told_when_the_folder_answers(NOT_SAVED, &reason_of(call));

        assert_eq!(world.seen(), word("not-saved"), "{call}");
        assert_eq!(world.acts(), [], "{call}");
        assert_eq!(world.requests(), [], "{call}");

        let world = told_when_the_folder_answers(NOT_SAVED, call);
        assert_eq!(world.notices(), [THE_SETTINGS_WERE_NOT_SAVED], "{call}");
    }
}

#[test]
fn a_tab_in_the_folder_of_the_configuration_has_the_commands_of_the_options() {
    let mut world = World::with(&format!(
        "(set-options! :new-tab-command '(\"codex\")
                       :new-tab-resume-command '(\"codex\" \"resume\" \"{{session}}\"))
         {}",
        command_with("(set-value! 'seen (open-tab-in-configuration))")
    ));
    let folder = "~/settings of hanji";
    world.change_the_view(|view| view.folder_of_the_configuration = folder.to_owned());

    world.run("go");

    let opened = TabRequest::Open {
        folder: folder.to_owned(),
        folder_source: FolderSource::TheCall,
        start: command(&["codex"]),
        resume: Some(command(&["codex", "resume", "{session}"])),
    };
    let ready = FolderRequest::MakeReady(OnceTheFolderIsReady::AsksForATab(opened.clone()));
    assert_eq!(requests_of_the_folder(&world), [ready]);
    assert_eq!(world.requests(), [opened]);
    assert_eq!(world.seen(), Data::Integer(100));
    assert_eq!(world.acts(), [Act::ShowTheNewTab(TabNumber(100))]);
}

#[test]
fn no_tab_for_the_configuration_is_asked_for_on_another_computer() {
    let call = "(open-tab-in-configuration)";
    let on_another = |body: &str| {
        let mut world = World::with_the_command(body);
        world.change_the_view(|view| view.shows_another_computer = true);
        world.run("go");
        world
    };

    let world = on_another(&reason_of(call));
    assert_eq!(world.seen(), word("other-computer"));
    assert_eq!(requests_of_the_folder(&world), []);
    assert_eq!(world.requests(), []);

    let notices = on_another(call).notices();
    assert_eq!(notices, [THE_CONFIGURATION_IS_ON_THIS_COMPUTER]);
}

#[test]
fn the_settings_are_opened_and_closed_with_and_without_a_tab() {
    let calls = "(set-value! 'seen (list (open-settings) (close-settings)))";
    for tabs in [three_tabs().tabs, Vec::new()] {
        let mut world = World::with_the_command(calls);
        world.change_the_view(|view| {
            view.selected = tabs.first().map(|held| held.tab.number);
            view.tabs = tabs;
        });

        world.run("go");

        assert_eq!(world.seen(), Data::List(vec![Data::Boolean(true); 2]));
        let acts = [Act::OpenOrCloseTheSettings, Act::CloseTheSettings];
        assert_eq!(world.acts(), acts);
    }
}

#[test]
fn a_menu_of_the_fonts_opens_for_a_command_that_exists() {
    let uses = "(define-command 'use-font (lambda (part family) family))";
    let with = |body: &str| {
        let mut world = World::with(&format!("{uses} {}", command_with(body)));
        world.run("go");
        world
    };
    let opened = |world: &World| {
        let effects = world.effects.iter();
        let opened = effects
            .filter(|effect| matches!(effect, Effect::OpenTheMenuOfTheFonts { .. }))
            .cloned();
        opened.collect::<Vec<Effect>>()
    };

    let world = with("(set-value! 'seen (choose-font 'use-font \"본문\"))");
    let menu = Effect::OpenTheMenuOfTheFonts {
        order: Order {
            arguments: vec![text("본문")],
            ..order("use-font")
        },
        came_from: CameFrom::Elsewhere,
    };
    assert_eq!(opened(&world), [menu]);
    assert!(is_true(&world.seen()));

    let world = with("(choose-font 'use-fnt \"본문\")");
    let failure = world.failure();
    assert!(failure.contains("`use-font`"), "{failure}");
    assert_eq!(opened(&world), []);
}

#[test]
fn the_menu_bar_runs_the_shipped_command_and_a_key_that_of_the_person() {
    let own = "(define-command 'new-tab (lambda () (log-message \"mine\")))";
    let mut world = World::with(own);

    world.run("new-tab");
    assert_eq!(world.count_in_the_log("mine"), 1);
    assert_eq!(world.requests(), []);

    world.runtime.run_for_the_menu_bar(order("new-tab"));
    world.settle();
    assert_eq!(world.count_in_the_log("mine"), 1);
    assert_eq!(world.requests().len(), 1);
}

#[test]
fn the_chosen_options_are_written_one_on_a_line_in_the_order_of_the_table() {
    let size = ChosenOptions::default().with((":font-size", &Data::Integer(15)));
    assert_eq!(
        size.text().unwrap(),
        "(set-options! :font-size 15)\n".to_owned()
    );

    let both = size.with((":notifications", &Data::Boolean(false)));
    let written = "(set-options!\n :notifications #f\n :font-size 15)\n";
    assert_eq!(both.text().unwrap(), written);

    let changed = both.with((":font-size", &Data::Integer(16)));
    assert_eq!(changed.text().unwrap(), written.replace("15", "16"));
}

#[test]
fn each_kind_of_a_written_value_stays_at_a_choice() {
    let held = "(set-options!
 :new-tab-folder \"~/작업 \\\"하나\\\"\"
 :new-tab-command '(\"codex\" \"--full\")
 :new-tab-resume-command #f
 :start-agents :at-once
 :font-size 12.5
 :light-colors (table :cursor \"#ff0000\" :palette '(\"#000000\")))";

    let chosen = ChosenOptions::read(held).unwrap();
    let with_another = chosen
        .clone()
        .with((":copy-on-select", &Data::Boolean(false)));
    let written = with_another.text().unwrap();

    for part in [
        ":new-tab-folder \"~/작업 \\\"하나\\\"\"",
        ":new-tab-command '(\"codex\" \"--full\")",
        ":new-tab-resume-command #f",
        ":start-agents :at-once",
        ":font-size 12.5",
        ":cursor \"#ff0000\"",
        ":palette '(\"#000000\")",
        ":copy-on-select #f",
    ] {
        assert!(written.contains(part), "{part}: {written}");
    }
    assert_eq!(ChosenOptions::read(&written), Some(with_another));
}

#[test]
fn a_file_with_anything_but_one_form_of_written_values_is_not_read() {
    for (other, is_read) in [
        ("", true),
        ("\n; 아직 없음\n", true),
        ("(set-options!)", true),
        ("(set-options! :font-size 15)", true),
        ("(bind-key \"cmd+r\" 'new-tab)", false),
        (
            "(set-options! :font-size 15) (bind-key \"cmd+r\" 'new-tab)",
            false,
        ),
        (
            "(set-options! :font-size 15) (set-options! :opacity 1)",
            false,
        ),
        ("(set-options! :opacity (/ 9 10))", false),
        ("(set-options! :new-tab-command (claude-command))", false),
        ("(set-options! :font-size size)", false),
        ("(set-options! :font-size)", false),
        ("(set-options! :font-size 15 :font-size 16)", false),
        ("(set-options! \"size\" 15)", false),
        ("(set-options! :font-size 15", false),
        ("15", false),
    ] {
        assert_eq!(ChosenOptions::read(other).is_some(), is_read, "{other}");
    }
}
