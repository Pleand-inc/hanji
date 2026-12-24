#![cfg(test)]

use hanji_app::configuration::request::{Act, Effect, Notice, Origin, TabRequest};
use hanji_app::configuration::runtime::Start;
use hanji_app::configuration::sentences::GONE_AFTER_A_RELOAD;
use hanji_app::configuration::view::View;
use hanji_lisp::Data;
use hanji_protocol::answer::{Outcome, Refusal, WouldStop};
use hanji_protocol::numbers::TabNumber;

use crate::world::{
    Answer, DEFAULT, World, command_with, is_true, key, order, part_with, read, tab, three_tabs,
    view_of,
};

const LONG: &str = "(let on ((n 0)) (when (< n 20000) (on (+ n 1))))";

fn names_given(world: &World) -> Vec<String> {
    let names = world.requests().into_iter().filter_map(|request| {
        if let TabRequest::Name { name, .. } = request {
            Some(name)
        } else {
            None
        }
    });
    names.collect()
}

fn named_by(name: &str) -> String {
    format!(
        "(define (row-name) \"{name}\")
         (define-command 'go (lambda () (name-tab (open-tab) (row-name))))"
    )
}

#[test]
fn a_file_that_lost_a_parenthesis_leaves_the_configuration_in_force() {
    let mut world = World::with("(bind-key \"cmd+r\" 'new-tab)");
    let trees = world.runtime.trees().clone();

    world.save("(bind-key \"cmd+r\" 'close-shown");

    assert_eq!(
        world.runtime.order_of(&key("cmd+r")),
        Some(order("new-tab"))
    );
    assert_eq!(*world.runtime.trees(), trees);
    assert!(
        world.notices()[0].contains("init.scm:1:"),
        "{:?}",
        world.notices()
    );
}

#[test]
fn a_corrected_file_comes_into_force_and_ends_the_notice() {
    let mut world = World::with("");
    world.save("(bind-key \"cmd+r\" 'new-tab");
    world.forget();

    world.save("(bind-key \"cmd+r\" 'new-tab)");

    assert!(world.runtime.binds(&key("cmd+r")));
    assert!(
        world
            .told()
            .iter()
            .all(|notice| matches!(notice, Notice::Ended(_)))
    );
    assert_eq!(world.told().len(), 2);
}

#[test]
fn a_key_that_was_deleted_runs_nothing() {
    let mut world = World::with("(bind-key \"cmd+r\" 'new-tab)");

    world.save("");

    assert!(!world.runtime.binds(&key("cmd+r")));
}

#[test]
fn a_deleted_key_gives_the_default_one_back() {
    let mut world = World::with("(bind-key \"cmd+t\" 'close-shown)");

    world.save("");

    assert_eq!(
        world.runtime.order_of(&key("cmd+t")),
        Some(order("new-tab"))
    );
}

#[test]
fn a_deleted_command_a_part_and_an_option_give_the_default_ones_back() {
    let mut world = World::with(&format!(
        "(define-command 'review (lambda () #t))
         (define-command 'new-tab (lambda () (close-window)))
         (set-options! :font-size 16) {}",
        part_with("(text \"mine\")")
    ));

    world.save("");
    world.run("new-tab");

    assert_eq!(world.requests().len(), 1);
    assert_eq!(world.list()[0], "default list");
    assert_eq!(world.runtime.layers().options.font_size, Some(14.0));
    world.save("(bind-key \"cmd+r\" 'review)");
    assert!(world.failure().contains("`review`"), "{}", world.failure());
}

#[test]
fn a_reload_asks_nothing_of_the_tabs() {
    let mut world = World::with("");
    world.forget();

    world.save("(set-options! :new-tab-command '(\"codex\") :new-tab-folder \"~/b\")");

    assert_eq!((world.requests(), world.acts()), (Vec::new(), Vec::new()));
    assert_eq!(*world.runtime.view(), three_tabs());
    world.run("new-tab");
    let requests = world.requests();
    assert!(
        matches!(&requests[..], [TabRequest::Open { folder, start, .. }]
            if folder == "~/b" && start.program == "codex"),
        "{requests:?}"
    );
}

const HIDES: &str = "(define-command 'hide (lambda () (set-value! 'list-shown #f)))";

#[test]
fn a_value_with_the_same_first_value_keeps_what_was_set() {
    let mut world = World::with(HIDES);
    world.run("hide");

    world.save(&format!("{HIDES} (define-value 'list-shown #t)"));

    assert!(!is_true(&world.value("list-shown")));
}

#[test]
fn a_value_with_another_first_value_begins_with_it() {
    let declared = |first: i64| {
        format!(
            "(define-value 'list-width {first})
             (define-command 'widen (lambda () (set-value! 'list-width 300)))"
        )
    };
    let mut world = World::with(&declared(240));
    world.run("widen");
    assert_eq!(world.value("list-width"), Data::Integer(300));

    world.save(&declared(200));

    assert_eq!(world.value("list-width"), Data::Integer(200));
}

#[test]
fn a_value_that_was_not_declared_in_between_begins_again() {
    let declared = "(define-value 'mine #t)
                    (define-command 'go (lambda () (set-value! 'mine #f)))";
    let mut world = World::with(declared);
    world.run("go");
    assert!(!is_true(&world.value("mine")));

    world.save("");
    world.save(declared);

    assert!(is_true(&world.value("mine")));
}

#[test]
fn a_command_that_waits_goes_on_with_its_old_functions() {
    let mut world = World::with(&named_by("old"));
    world.answers.push_back(Answer::Waits);
    world.run("go");

    world.save(&named_by("new"));
    world.accept_what_waits();
    world.run("go");

    assert_eq!(names_given(&world), ["old", "new"]);
}

#[test]
fn a_command_that_computes_goes_on_with_its_old_functions() {
    let computes = |name: &str| {
        format!(
            "(define (row-name) \"{name}\")
             (define-command 'go (lambda () {LONG} (name-tab 1 (row-name))))"
        )
    };
    let mut world = World::with(&computes("old"));
    world.runtime.run(order("go"));
    world.advance();

    world.save(&computes("new"));

    assert_eq!(names_given(&world), ["old"]);
}

#[test]
fn the_look_and_the_keys_stay_until_the_waiting_command_has_ended() {
    let mut world = World::with("");
    world.answers.push_back(Answer::Waits);
    world.run("new-tab");

    world.save(&format!(
        "(bind-key \"cmd+r\" 'new-tab) {}",
        part_with("(text \"mine\")")
    ));
    assert_eq!(world.list()[0], "default list");
    assert!(!world.runtime.binds(&key("cmd+r")));

    world.accept_what_waits();
    assert_eq!(world.list(), ["mine"]);
    assert!(world.runtime.binds(&key("cmd+r")));
}

fn reloaded_before_the_turn_of_review(new: &str) -> World {
    let mut world = World::with("(define-command 'review (lambda () (name-tab 1 \"old\")))");
    world.answers.push_back(Answer::Waits);
    world.run("new-tab");
    world.runtime.run(order("review"));
    world.save(new);
    world.accept_what_waits();
    world
}

#[test]
fn a_command_that_waits_for_its_turn_runs_the_new_function() {
    let new = "(define-command 'review (lambda () (name-tab 1 \"new\")))";

    let world = reloaded_before_the_turn_of_review(new);

    assert_eq!(names_given(&world), ["new"]);
}

#[test]
fn a_command_that_is_gone_after_the_reload_does_not_run() {
    let world = reloaded_before_the_turn_of_review("");

    assert_eq!(names_given(&world), Vec::<String>::new());
    assert_eq!(world.notices(), [GONE_AFTER_A_RELOAD]);
}

fn another_computer() -> View {
    View {
        device: "회사 맥".to_owned(),
        ..view_of(vec![tab(3, "셋")])
    }
}

fn change_to_another_computer(world: &mut World) {
    world
        .runtime
        .window_changed_the_computer(another_computer());
    world.settle();
}

fn stopped(command: &str) -> String {
    format!("창이 다른 컴퓨터로 바뀌어서 명령을 멈췄어요: {command}")
}

#[test]
fn a_waiting_command_ends_when_the_window_changes_the_computer() {
    let mut world =
        World::with("(define-command 'review (lambda () (name-tab (open-tab) \"review\")))");
    world.answers.push_back(Answer::Waits);
    world.run("review");

    change_to_another_computer(&mut world);
    let (question, _) = world.waiting.take().unwrap();
    world.tell((question, Outcome::AcceptedWithTab(TabNumber(100))));
    world.settle();

    assert_eq!(names_given(&world), Vec::<String>::new());
    assert_eq!(world.notices(), [stopped("review")]);
    assert_eq!(world.runtime.view().selected, Some(TabNumber(3)));
}

#[test]
fn a_running_command_ends_when_the_window_changes_the_computer() {
    let mut world = World::with(&command_with(&format!("{LONG} (close-tab 3)")));
    world.runtime.run(order("go"));
    world.advance();

    change_to_another_computer(&mut world);

    assert_eq!(world.requests(), []);
    assert_eq!(world.notices(), [stopped("go")]);
}

#[test]
fn a_command_that_waits_for_its_turn_ends_when_the_window_changes_the_computer() {
    let mut world = World::with("");
    world.answers.push_back(Answer::Waits);
    world.run("new-tab");
    world.press("cmd+w");

    change_to_another_computer(&mut world);

    assert_eq!(world.requests().len(), 1);
    assert_eq!(
        world.notices(),
        [stopped("new-tab"), stopped("close-shown")]
    );
}

#[test]
fn what_a_command_did_before_the_change_of_the_computer_stays() {
    let mut world = World::with(&command_with("(open-tab) (open-tab)"));
    world.answers.extend([Answer::Accepts, Answer::Waits]);
    world.run("go");
    world.forget();

    change_to_another_computer(&mut world);

    assert_eq!(world.requests(), []);
}

#[test]
fn an_open_question_is_gone_when_the_window_changes_the_computer() {
    let needs = Refusal::NeedsConfirmation(WouldStop::TheAgent);
    let mut world = World::with(&command_with("(close-tab 3)"));
    world.answers.push_back(Answer::Refuses(needs));
    world.run("go");
    assert!(world.runtime.question().is_some());
    world.forget();

    change_to_another_computer(&mut world);
    world.runtime.answer_the_question(true);
    world.settle();

    assert!(world.runtime.question().is_none());
    assert_eq!(world.requests(), []);
}

const UNREADABLE: &str =
    "(bind-key \"cmd+r\" 'new-tab) (define-part :agent-list (lambda (view) (row)))";

#[test]
fn the_default_configuration_is_chosen_and_left_again() {
    let mut world = World::with(UNREADABLE);
    world.forget();

    world.runtime.choose_the_default(true);
    world.settle();
    assert_eq!(world.list()[0], "default list");
    assert!(!world.runtime.binds(&key("cmd+r")));
    assert_eq!(
        (world.requests(), world.acts()),
        (Vec::new(), Vec::<Act>::new())
    );

    world.runtime.choose_the_default(false);
    world.advance();
    assert!(world.effects.contains(&Effect::ReadTheConfigurationAgain));
    world.save(UNREADABLE);
    assert!(world.runtime.binds(&key("cmd+r")));
}

#[test]
fn a_saved_file_waits_until_the_default_configuration_is_left() {
    let mut chosen_by_the_item = World::with("");
    chosen_by_the_item.runtime.choose_the_default(true);
    chosen_by_the_item.settle();
    let chosen_by_the_argument = World::started((DEFAULT, three_tabs()), Start::WithTheDefault);

    for mut world in [chosen_by_the_item, chosen_by_the_argument] {
        world.save(UNREADABLE);
        assert_eq!(world.list()[0], "default list");
        assert!(!world.press("cmd+r"));

        world.runtime.choose_the_default(false);
        world.save(UNREADABLE);
        world.forget();
        assert!(world.press("cmd+r"));
        assert_eq!(world.requests().len(), 1);
    }
}

#[test]
fn an_app_that_starts_again_uses_the_configuration_of_the_user() {
    let mut world = World::with(UNREADABLE);
    world.runtime.choose_the_default(true);
    world.settle();

    let again = World::with(UNREADABLE);

    assert!(again.runtime.binds(&key("cmd+r")));
}

#[test]
fn an_app_that_starts_with_the_default_configuration_shows_no_failure() {
    let world = World::started((DEFAULT, three_tabs()), Start::WithTheDefault);

    assert_eq!(world.notices(), Vec::<String>::new());
    assert!(world.runtime.is_the_default_chosen());
    assert!(world.effects.iter().any(|effect| matches!(
        effect,
        Effect::CameIntoForce {
            origin: Origin::Default,
            ..
        }
    )));
}

#[test]
fn the_configuration_in_force_is_kept_with_the_files_that_were_read() {
    let user = read(&[("init.scm", "(load \"a.scm\")"), ("a.scm", "(define a 1)")]);
    let start = Start::With {
        user: Some(user),
        copy: None,
    };
    let world = World::started((DEFAULT, three_tabs()), start);

    let kept = world.effects.iter().find_map(|effect| {
        if let Effect::CameIntoForce { files, .. } = effect {
            Some(
                files
                    .iter()
                    .map(|(name, _)| name.as_str())
                    .collect::<Vec<_>>(),
            )
        } else {
            None
        }
    });
    assert_eq!(kept.unwrap(), ["init.scm", "a.scm"]);
}
