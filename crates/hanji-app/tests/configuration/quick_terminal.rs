#![cfg(test)]

use hanji_configuration::request::{Act, Effect, EndOfTheRows};
use hanji_configuration::view::View;

use crate::world::{World, command_with, is_true, view_of, word};

const NOT_HERE: &str = "빠른 터미널에서는 할 수 없어요. 탭이 있는 창에서 해 주세요";
const THAT_NEED_THE_MAIN_WINDOW: [&str; 21] = [
    "(open-tab)",
    "(close-tab 1)",
    "(move-tab 1 2)",
    "(name-tab 1 \"review\")",
    "(open-drawer 1)",
    "(close-drawer 1)",
    "(send-text 1 :agent \"ls\")",
    "(select-tab 1)",
    "(focus :drawer)",
    "(edit-name 1)",
    "(open-command-palette)",
    "(open-settings)",
    "(close-settings)",
    "(show-menu (list (list \"새 탭\" 'new-tab)))",
    "(used-folders)",
    "(choose-folder \"폴더를 골라 주세요\" 'open-tab-in)",
    "(choose-font 'use-font-family)",
    "(save-option :font-size 16)",
    "(start-in \"~/\")",
    "(edit-configuration)",
    "(open-tab-in-configuration)",
];

fn after(body: &str) -> World {
    let view = View {
        is_the_quick_terminal: true,
        ..view_of(Vec::new())
    };
    let mut world = World::seeing(&command_with(body), view);
    world.forget();
    world.run("go");
    world
}

fn does_nothing(effect: &Effect) -> bool {
    matches!(effect, Effect::Tell(_) | Effect::Log(_))
}

#[test]
fn each_operation_that_needs_the_main_window_is_refused() {
    for operation in THAT_NEED_THE_MAIN_WINDOW {
        let world = after(&format!("(set-value! 'seen (refusal-reason {operation}))"));

        assert_eq!(world.seen(), word("quick-terminal"), "{operation}");
        assert_eq!(world.notices(), [NOT_HERE], "{operation}");
        assert!(world.effects.iter().all(does_nothing), "{operation}");
    }
}

#[test]
fn each_operation_on_the_terminal_acts_on_the_quick_terminal() {
    for (operation, act) in [
        ("(copy)", Act::Copy),
        ("(paste)", Act::Paste),
        ("(scroll-by -5)", Act::ScrollBy(-5)),
        ("(scroll-to :end)", Act::ScrollTo(EndOfTheRows::End)),
        ("(set-font-size! 16)", Act::SetTheSizeOfTheFont(16.0)),
        ("(open-find)", Act::OpenTheFindBar),
        ("(close-window)", Act::CloseTheWindow),
        ("(toggle-quick-terminal)", Act::ShowOrHideTheQuickTerminal),
    ] {
        let world = after(&format!("(set-value! 'seen {operation})"));

        assert!(is_true(&world.seen()), "{operation}");
        assert_eq!(world.acts(), [act], "{operation}");
        assert_eq!(world.notices(), [""; 0], "{operation}");
    }
}

#[test]
fn a_line_is_logged_and_both_windows_read_the_configuration_after_the_command() {
    let world = after("(begin (reload-configuration) (log-message \"from the quick terminal\"))");

    assert_eq!(world.count_in_the_log("from the quick terminal"), 1);
    assert_eq!(world.notices(), [""; 0]);
    let after_the_command: Vec<&Effect> = world
        .effects
        .iter()
        .skip_while(|effect| !matches!(effect, Effect::Log(_)))
        .skip(1)
        .collect();
    assert_eq!(
        after_the_command,
        [
            &Effect::ReadTheConfigurationAgain,
            &Effect::LetTheOtherWindowReadIt
        ]
    );
}

#[test]
fn a_command_that_ends_without_a_word_for_want_of_a_tab_is_told() {
    let toggles_the_drawer = "(let ((id (get (view) :selected))) (when id (open-drawer id)))";

    assert_eq!(after(toggles_the_drawer).notices(), [NOT_HERE]);
}

#[test]
fn a_command_that_changed_a_value_is_told_nothing() {
    assert_eq!(after("(set-value! 'seen #t)").notices(), [""; 0]);
}
