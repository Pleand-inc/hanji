#![cfg(test)]

use hanji_configuration::names::PartName;
use hanji_configuration::request::{Effect, Origin};
use hanji_configuration::runtime::{Notifications, Start};
use hanji_configuration::search::Search;

use crate::tools::{checked, conditions_of_the_other_views};
use crate::world::{DEFAULT, World, tab, three_tabs, view_of};

const WRITTEN: &str = "
(define (written given)
  (cond ((string? given) given)
        ((number? given) (number->string given))
        ((symbol? given) (symbol->string given))
        ((list? given) \"a list\")
        ((table? given) \"a table\")
        (given \"#t\")
        (else \"#f\")))
(define (written-option option)
  (string-join
   (map (lambda (name) (written (get option name))) '(:option :value :set-in :refused))
   \" \"))";
const EACH_OPTION: &str = "(column (map (lambda (option) (text (written-option option))) options))";
const OPTIONS: [&str; 21] = [
    ":new-tab-folder",
    ":new-tab-command",
    ":new-tab-resume-command",
    ":start-agents",
    ":start-maximised",
    ":notifications",
    ":font-families",
    ":font-size",
    ":window-padding-x",
    ":bright-bold",
    ":light-colors",
    ":dark-colors",
    ":opacity",
    ":cursor-shape",
    ":cursor-blink",
    ":copy-on-select",
    ":option-key",
    ":quick-terminal-position",
    ":quick-terminal-size",
    ":quick-terminal-autohide",
    ":relay",
];

fn settings_with(node: &str) -> String {
    format!("(define-part :settings (lambda (view options) {node}))")
}

fn settings_that_fail_when(condition: &str) -> String {
    settings_with(&format!("(if {condition} (car '()) (row))"))
}

fn option_that(fails: &str) -> String {
    settings_that_fail_when(&format!("(any (lambda (option) {fails}) options)"))
}

fn default_that_tells_the_options() -> String {
    format!("{DEFAULT} {WRITTEN} {}", settings_with(EACH_OPTION))
}

fn world_that_tells_the_options(files: &[(&str, &str)]) -> World {
    let default = default_that_tells_the_options();
    let without_files = Start::With {
        user: None,
        copy: None,
    };
    let mut world = World::started((&default, three_tabs()), without_files);
    world.save_the_files(files);
    world
}

fn open(world: &mut World, notifications: Notifications) {
    world.runtime.set_the_settings(Some(notifications));
    world.settle();
}

fn told(world: &World, option: &str) -> String {
    let lines = world.texts(PartName::Settings).into_iter();
    let mut lines = lines.filter(|line| line.split(' ').next() == Some(option));
    lines.next().unwrap()
}

fn came_into_force(world: &World) -> bool {
    let mut effects = world.effects.iter();
    effects.any(|effect| {
        matches!(
            effect,
            Effect::CameIntoForce {
                origin: Origin::User,
                ..
            }
        )
    })
}

#[test]
fn the_function_gets_a_table_for_each_option_with_the_file_that_sets_it() {
    let mut world = world_that_tells_the_options(&[
        (
            "init.scm",
            "(set-options! :font-size 15) (load \"look/cursor.scm\")",
        ),
        ("look/cursor.scm", "(set-options! :cursor-shape :bar)"),
        (
            "settings.scm",
            "(set-options! :opacity 0.9 :relay \"wss://Relay.Example.org\")",
        ),
    ]);

    open(&mut world, Notifications::AreAllowed);

    let lines = world.texts(PartName::Settings);
    let names = lines.iter().map(|line| line.split(' ').next().unwrap());
    assert_eq!(names.collect::<Vec<_>>(), OPTIONS);
    for (option, wanted) in [
        (":font-size", "15 init.scm #f"),
        (":cursor-shape", ":bar look/cursor.scm #f"),
        (":opacity", "0.9 #f #f"),
        (":window-padding-x", "0 #f #f"),
        (":new-tab-folder", "~/ #f #f"),
        (":start-agents", ":when-shown #f #f"),
        (":light-colors", "a table #f #f"),
        (":relay", "Relay.Example.org #f #f"),
    ] {
        assert_eq!(told(&world, option), format!("{option} {wanted}"));
    }
}

#[test]
fn an_option_that_a_line_sets_is_told_with_the_file_of_the_line() {
    let mut world = world_that_tells_the_options(&[
        ("init.scm", "(set-options! :opacity 0.9)"),
        (
            "hanjirc",
            "set font-size 15\nset cursor-shape box\nlook paper",
        ),
        ("looks/paper", "set terminal-cursor #ff8800"),
    ]);

    open(&mut world, Notifications::AreAllowed);

    for (option, wanted) in [
        (":font-size", "15 hanjirc #f"),
        (":cursor-shape", ":block #f #f"),
        (":light-colors", "a table looks/paper #f"),
        (":dark-colors", "a table looks/paper #f"),
        (":opacity", "0.9 init.scm #f"),
    ] {
        assert_eq!(told(&world, option), format!("{option} {wanted}"));
    }
}

#[test]
fn the_options_of_the_default_configuration_are_told_with_its_name() {
    let files = [("settings.scm", "(set-options! :font-size 16)")];
    let mut world = world_that_tells_the_options(&files);

    world.runtime.choose_the_default(true);
    open(&mut world, Notifications::AreAllowed);

    assert_eq!(
        told(&world, ":font-size"),
        ":font-size 14 :default-configuration #f"
    );
    let lines = world.texts(PartName::Settings);
    let mut lines = lines.iter();
    assert!(lines.all(|line| line.ends_with(" :default-configuration #f")));
}

#[test]
fn the_notifications_alone_are_told_as_refused_and_only_while_macos_refuses_them() {
    let mut world = world_that_tells_the_options(&[]);
    for (notifications, refused) in [
        (Notifications::AreRefused, vec![":notifications"]),
        (Notifications::AreAllowed, vec![]),
    ] {
        open(&mut world, notifications);

        let lines = world.texts(PartName::Settings);
        let told = lines.iter().filter(|line| line.ends_with(" #t"));
        let names: Vec<&str> = told.map(|line| line.split(' ').next().unwrap()).collect();
        assert_eq!(names, refused);
    }
}

#[test]
fn the_size_that_can_be_chosen_is_that_of_the_window_and_one_of_a_file_is_not() {
    for (init, wanted) in [
        ("", ":font-size 16 #f #f"),
        ("(set-options! :font-size 15)", ":font-size 15 init.scm #f"),
    ] {
        let mut world = world_that_tells_the_options(&[("init.scm", init)]);
        open(&mut world, Notifications::AreAllowed);

        world.change_the_view(|view| view.font_size = 16.0);

        assert_eq!(told(&world, ":font-size"), wanted);
    }
}

#[test]
fn the_settings_get_the_view_too() {
    let of_the_user = settings_with("(text (get (car (get view :tabs)) :name))");
    let mut world = World::seeing(&of_the_user, view_of(vec![tab(1, "결제")]));

    open(&mut world, Notifications::AreAllowed);

    assert_eq!(world.texts(PartName::Settings), ["결제"]);
}

#[test]
fn of_the_find_bar_and_the_settings_only_the_open_one_is_built() {
    let bar = "(define-part :find-bar
                 (lambda (view search)
                   (begin (log-message \"bar\") (row (text :find-field #t \"\")))))";
    let settings = settings_with("(begin (log-message \"settings\") (row))");
    let mut world = World::with(&format!("{bar} {settings}"));
    for (search, notifications, wanted) in [
        (None, None, [0, 0]),
        (Some(Search::default()), None, [1, 0]),
        (None, Some(Notifications::AreAllowed), [0, 1]),
        (None, None, [0, 0]),
    ] {
        world.runtime.set_the_search(search);
        world.runtime.set_the_settings(notifications);
        world.settle();
        world.forget();

        world.change_the_view(|view| view.tabs[0].tab.name.push('!'));

        let built = ["bar", "settings"].map(|part| world.count_in_the_log(part));
        assert_eq!(built, wanted, "{notifications:?}");
    }
}

#[test]
fn settings_that_fail_keep_the_configuration_out() {
    let over_20 =
        option_that("(and (eq? (get option :option) :font-size) (> (get option :value) 20))");
    for fails in [
        settings_with("(car '())"),
        format!("(set-options! :font-size 24) {over_20}"),
    ] {
        let mut world = World::with("");
        world.forget();

        world.save(&fails);

        assert!(!came_into_force(&world), "{fails}");
        let notices = world.notices();
        assert!(notices[0].contains("init.scm:1:"), "{notices:?}");
    }
}

#[test]
fn settings_that_would_fail_with_another_size_come_into_force() {
    let mut world = World::with("");
    world.forget();

    world.save(&option_that(
        "(and (eq? (get option :option) :font-size) (> (get option :value) 20))",
    ));

    assert!(came_into_force(&world));
}

#[test]
fn an_option_that_two_files_set_is_told_with_both_places() {
    let mut world = World::with("");
    world.save_the_files(&[("settings.scm", "(set-options! :font-size 16)")]);
    world.forget();

    world.save_the_files(&[
        ("init.scm", "(set-options! :font-size 15)"),
        ("settings.scm", "(set-options! :font-size 16)"),
    ]);

    assert!(!came_into_force(&world));
    assert_eq!(world.runtime.layers().options.font_size, Some(16.0));
    let notice = world.notices().remove(0);
    for part in [
        "같은 이름을 두 번 정했어요",
        "init.scm:1:",
        "settings.scm:1:",
    ] {
        assert!(notice.contains(part), "{notice}");
    }
}

#[test]
fn the_check_names_the_options_with_which_the_settings_fail() {
    let is_the_notifications = "(eq? (get option :option) :notifications)";
    for (number, (fails, told)) in [
        (
            "(string? (get option :set-in))".to_owned(),
            "every option set in `init.scm`",
        ),
        (
            format!("(and {is_the_notifications} (not (get option :set-in)) (not (get option :refused)))"),
            "and every option free",
        ),
        (
            "(eq? (get option :set-in) :default-configuration)".to_owned(),
            "every option under `:default-configuration`",
        ),
        ("(get option :refused)".to_owned(), "the notifications refused"),
    ]
    .into_iter()
    .enumerate()
    {
        let (output, text) = checked(&format!("settings-options-{number}"), &option_that(&fails));

        assert!(text.contains(told), "{fails}: {text}");
        assert_eq!(output.status, 1);
    }
}

#[test]
fn settings_that_fail_with_one_view_alone_are_found_with_it() {
    let without_a_tab = ("(null? (get view :tabs))".to_owned(), "that has no tab");
    let conditions = conditions_of_the_other_views()
        .into_iter()
        .chain([without_a_tab]);
    for (number, (condition, view)) in conditions.enumerate() {
        let fails = settings_that_fail_when(&condition);

        let (output, text) = checked(&format!("settings-view-{number}"), &fails);

        assert!(text.contains(view), "{condition}: {text}");
        assert!(text.contains("and every option free"), "{text}");
        assert_eq!(output.status, 1);
    }
}
