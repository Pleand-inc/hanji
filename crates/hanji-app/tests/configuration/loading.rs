#![cfg(test)]

use hanji_app::app::Description;
use hanji_app::configuration::layers::Layers;
use hanji_app::configuration::loading::ReadFiles;
use hanji_app::configuration::names::PartName;
use hanji_app::configuration::request::{Effect, Origin, TabRequest};
use hanji_app::configuration::runtime::Start;
use hanji_app::configuration::tree::Trees;
use hanji_lisp::{Content, Kind};

use crate::world::{
    DEFAULT, World, failure_of, fault_of, key, language, part_with, read, read_of_the_user, tab,
    three_tabs, tree_of, view_of, works,
};

const BROKEN: &str = "(define-command 'review";
const REVIEW: &str = "(define-command 'review (lambda () (open-tab :folder \"~/review\")))
                      (bind-key \"cmd+r\" 'review)";

fn starting_with(user: Option<ReadFiles>, copy: Option<ReadFiles>) -> World {
    World::started((DEFAULT, three_tabs()), Start::With { user, copy })
}

fn files(user: &str) -> ReadFiles {
    read(&[("init.scm", user)])
}

fn origins(world: &World) -> Vec<Origin> {
    world
        .effects
        .iter()
        .filter_map(|effect| {
            if let Effect::CameIntoForce { origin, .. } = effect {
                Some(*origin)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn nothing_of_a_configuration_whose_third_file_fails_is_in_force() {
    let init = format!(
        "{REVIEW} {} (define-value 'mine 1) (set-options! :font-size 20)
         (load \"one.scm\") (load \"two.scm\") (load \"three.scm\")",
        part_with("(text \"mine\")")
    );
    let user = read(&[
        ("init.scm", init.as_str()),
        ("one.scm", "(define one 1)"),
        ("two.scm", "(define two 2)"),
        ("three.scm", "(car '())"),
    ]);

    let world = starting_with(Some(user), None);

    let layers = world.runtime.layers();
    assert!(!world.runtime.binds(&key("cmd+r")));
    assert!(layers.command("review").is_none());
    assert_eq!(world.list()[0], "default list");
    assert_eq!(layers.values.read("mine"), None);
    assert_eq!(layers.options.font_size, Some(14.0));
}

#[test]
fn a_configuration_that_fails_to_load_does_not_come_into_force() {
    let unread = ReadFiles::read(&language(), |_| {
        Content::NotRead("permission denied".to_owned())
    });
    let unknown = files("(frobnicate)");
    let raised = files("(car '())");
    for user in [unread, unknown, raised] {
        assert_eq!(origins(&starting_with(Some(user), None)), [Origin::Default]);
    }
}

#[test]
fn a_part_that_is_hidden_now_and_fails_refuses_the_configuration() {
    let mut world = World::with("(define-command 'go (lambda () (set-value! 'list-shown #f)))");
    world.run("go");
    world.forget();

    world.save(&part_with("\n(car '())"));

    assert_eq!(origins(&world), Vec::<Origin>::new());
    assert!(
        world.notices()[0].contains("init.scm:2:1"),
        "{:?}",
        world.notices()
    );
}

#[test]
fn a_part_that_reads_a_name_that_a_tab_does_not_have_refuses_the_configuration() {
    let failure = fault_of("\n(text (get (car (get view :tabs)) :nme))");

    assert_eq!(failure.place.line, 2);
}

#[test]
fn a_part_that_would_fail_without_a_tab_comes_into_force_with_one() {
    let first_name = part_with("(text (get (car (get view :tabs)) :name))");

    let world = World::seeing(&first_name, view_of(vec![tab(1, "결제")]));

    assert_eq!(world.list(), ["결제"]);
}

#[test]
fn a_copy_that_works_takes_the_place_of_broken_files() {
    let copy = format!(
        "{REVIEW} {} (set-options! :font-size 20)",
        part_with("(text \"mine\")")
    );

    let world = starting_with(Some(files(BROKEN)), Some(files(&copy)));

    assert_eq!(origins(&world), [Origin::Copy]);
    assert!(world.runtime.binds(&key("cmd+r")));
    assert_eq!(world.list(), ["mine"]);
    assert_eq!(world.runtime.layers().options.font_size, Some(20.0));
    assert_eq!(world.notices().len(), 1);
}

#[test]
fn without_a_copy_that_works_the_default_configuration_is_in_force() {
    for copy in [None, Some(files("(function-of-an-older-version)"))] {
        let world = starting_with(Some(files(BROKEN)), copy);

        assert_eq!(origins(&world), [Origin::Default]);
        assert!(world.runtime.binds(&key("cmd+t")));
        assert_eq!(world.notices().len(), 1);
    }
}

#[test]
fn a_user_without_a_configuration_has_the_default_one() {
    let world = starting_with(None, None);

    assert_eq!(origins(&world), [Origin::Default]);
    assert_eq!(world.notices(), Vec::<String>::new());
}

#[test]
fn files_that_go_away_bring_the_default_configuration_back() {
    let mut world = World::with(REVIEW);

    world.runtime.take_the_files(None);
    world.settle();

    assert!(!world.runtime.binds(&key("cmd+r")));
    assert_eq!(world.notices(), Vec::<String>::new());
}

#[test]
fn a_file_that_is_not_loaded_is_not_read() {
    let user = read(&[("init.scm", REVIEW), ("old.scm", BROKEN)]);
    assert_eq!(user.asked, ["init.scm"]);

    assert_eq!(origins(&starting_with(Some(user), None)), [Origin::User]);
}

#[test]
fn a_file_that_cannot_be_read_is_named() {
    let user = ReadFiles::read(&language(), |_| {
        Content::NotRead("permission denied".to_owned())
    });

    let world = starting_with(Some(user), None);

    assert!(
        world.notices()[0].contains("init.scm"),
        "{:?}",
        world.notices()
    );
}

#[test]
fn the_file_of_the_settings_works_without_a_first_file() {
    let user = read_of_the_user(&[("settings.scm", "(set-options! :font-size 16)")]);

    let world = starting_with(user, None);

    assert_eq!(origins(&world), [Origin::User]);
    let options = &world.runtime.layers().options;
    assert_eq!(options.font_size, Some(16.0));
    assert_eq!(options.new_tab_folder.as_deref(), Some("~/"));
}

#[test]
fn the_file_of_the_settings_is_read_after_the_first_file() {
    let user = read_of_the_user(&[
        ("init.scm", &format!("{REVIEW} (define text-size 16)")),
        ("settings.scm", "(set-options! :font-size text-size)"),
    ]);

    let world = starting_with(user, None);

    assert_eq!(world.runtime.layers().options.font_size, Some(16.0));
    assert!(world.runtime.binds(&key("cmd+r")));
}

#[test]
fn a_file_of_the_settings_that_the_first_file_loads_is_evaluated_once() {
    let user = read_of_the_user(&[
        ("init.scm", "(load \"settings.scm\")"),
        (
            "settings.scm",
            "(set-options! :font-size 16) (log-message \"evaluated\")",
        ),
    ]);

    let world = starting_with(user, None);

    assert_eq!(world.runtime.layers().options.font_size, Some(16.0));
    assert_eq!(world.count_in_the_log("evaluated"), 1);
}

#[test]
fn an_error_in_the_file_of_the_settings_is_told_with_its_line() {
    let user = read_of_the_user(&[
        ("init.scm", REVIEW),
        ("settings.scm", "\n(set-options! :font-sise 16)"),
    ]);

    let world = starting_with(user, None);

    assert_eq!(origins(&world), [Origin::Default]);
    let notice = world.notices().remove(0);
    assert!(notice.contains("settings.scm:2:"), "{notice}");
}

#[test]
fn one_key_of_the_user_leaves_all_else_as_it_is() {
    let world = World::with("(bind-key \"cmd+opt+n\" 'new-tab)");
    let without = starting_with(None, None);

    assert!(world.runtime.binds(&key("cmd+opt+n")));
    for written in ["cmd+t", "cmd+w"] {
        assert_eq!(
            world.runtime.order_of(&key(written)),
            without.runtime.order_of(&key(written))
        );
    }
    assert_eq!(world.runtime.trees(), without.runtime.trees());
    let layers = [&world, &without].map(|world| world.runtime.layers());
    let [with, without]: [&Layers; 2] = layers;
    assert_eq!(with.options, without.options);
    assert_eq!(with.values, without.values);
}

#[test]
fn a_key_of_the_user_runs_a_default_command() {
    let mut world = World::with("(bind-key \"cmd+opt+n\" 'new-tab)");

    world.press("cmd+opt+n");

    assert_eq!(world.requests().len(), 1);
}

#[test]
fn what_the_user_sets_takes_the_place_of_the_default_one() {
    let mut world = World::with(
        "(define-command 'mine (lambda () (close-window)))
         (bind-key \"cmd+t\" 'mine)
         (define-part :tab-bar (lambda (view) (text \"my bar\")))
         (set-options! :font-size 20)
         (define-value 'list-shown #f)",
    );

    let layers = world.runtime.layers();
    assert_eq!(layers.options.font_size, Some(20.0));
    assert_eq!(layers.options.new_tab_folder.as_deref(), Some("~/"));
    assert_eq!(world.texts(PartName::TabBar), ["my bar"]);
    assert!(!world.runtime.trees().is_shown(PartName::AgentList));
    world.press("cmd+t");
    assert_eq!(world.acts().len(), 1);
    assert_eq!(world.requests(), []);
}

#[test]
fn a_command_of_the_user_that_takes_other_arguments_fails_with_the_key() {
    let failure = failure_of("\n(define-command 'new-tab (lambda (folder) (open-tab)))");

    assert_eq!(failure.kind, Kind::Arguments);
    assert_eq!((failure.place.line, failure.place.column), (2, 1));
    assert!(failure.message.contains("cmd+t"), "{failure}");
}

#[test]
fn a_command_of_the_user_that_a_default_part_cannot_call_fails_with_the_part() {
    let failure = failure_of("\n(define-command 'show (lambda () #t))");

    assert_eq!(failure.kind, Kind::Arguments);
    assert_eq!((failure.place.line, failure.place.column), (2, 1));
    assert!(failure.message.contains(":agent-list"), "{failure}");
}

#[test]
fn a_default_key_runs_the_command_of_the_user_with_that_name() {
    let mut world = World::with("(define-command 'new-tab (lambda () (open-tab :folder \"~/a\")))");

    world.press("cmd+t");

    let requests = world.requests();
    assert!(
        matches!(&requests[..], [TabRequest::Open { folder, .. }] if folder == "~/a"),
        "{requests:?}"
    );
}

#[test]
fn a_function_of_the_user_does_not_change_the_default_parts() {
    let world = World::with("(define (row-of tab) (error \"not this one\"))");

    assert_eq!(world.list(), ["default list", "하나", "둘", "셋"]);
}

#[test]
fn a_function_of_the_default_configuration_is_no_name_of_the_user() {
    let failure = failure_of("(define (mine tab) (row-of tab))");

    assert_eq!(failure.kind, Kind::UnknownName);
    assert_eq!((failure.place.line, failure.place.column), (1, 21));
}

const EACH_THING_ONCE: [&str; 6] = [
    "(define-example \"줄\" :width 240 :height 30 (lambda (appearance) (row)))",
    "(define-command 'new-tab (lambda () #t))",
    "(define-part :tab-bar (lambda (view) (row)))",
    "(define-value 'list-shown #f)",
    "(bind-key \"cmd+t\" 'new-tab)",
    "(set-options! :font-size 20)",
];

#[test]
fn a_thing_that_two_files_set_fails_with_both_places() {
    for form in EACH_THING_ONCE {
        let init = format!("(load \"keys.scm\")\n{form}");
        let user = read(&[("init.scm", init.as_str()), ("keys.scm", form)]);
        let world = starting_with(Some(user), None);

        let failure = world.log().remove(0);
        for text in ["init.scm:2:", ": duplicate: ", "keys.scm:1:"] {
            assert!(failure.contains(text), "{failure}");
        }
    }
}

#[test]
fn a_thing_that_one_file_sets_twice_fails_with_both_lines() {
    let review = "(define-command 'review (lambda () #t))";
    let failure = failure_of(&format!("\n\n{review}\n\n\n\n\n\n{review}")).to_string();

    assert!(failure.starts_with("init.scm:9:"), "{failure}");
    assert!(failure.contains("init.scm:3:"), "{failure}");
}

#[test]
fn a_thing_that_the_default_configuration_sets_may_be_set_once_more() {
    works(&EACH_THING_ONCE.concat());
}

#[test]
fn a_tree_nests_at_most_64_deep() {
    let nested =
        |rows: usize| format!("(fold (lambda (index inner) (row inner)) (row) (iota {rows}))");
    assert_eq!(tree_of(&nested(63)).nodes().len(), 64);

    let failure = fault_of(&nested(64));

    assert_eq!(failure.kind, Kind::Value);
    assert!(failure.expected.contains("64 deep"), "{failure}");
}

#[test]
fn a_file_of_other_bytes_is_a_failure_of_loading() {
    let user = ReadFiles::read(&language(), |_| {
        Content::Bytes(vec![0xFF, 0x00, 0x28, 0xC3, 0x28, 0x5D, 0x1B, 0x22])
    });

    let mut world = starting_with(Some(user), None);

    assert_eq!(world.notices().len(), 1);
    assert!(world.press("cmd+t"));
}

#[test]
fn a_font_that_no_computer_has_does_not_refuse_the_configuration() {
    let world = World::with(&format!(
        "{REVIEW} {} (set-options! :font-families '(\"No Such Font\"))",
        part_with("(text \"mine\")")
    ));

    assert!(world.runtime.binds(&key("cmd+r")));
    assert_eq!(world.list(), ["mine"]);
    let families = world.runtime.layers().options.description().fonts.families;
    assert_eq!(families, ["No Such Font"]);
}

#[test]
fn without_a_text_the_default_configuration_shows_the_terminals_alone() {
    let start = Start::With {
        user: None,
        copy: None,
    };
    let mut world = World::started(("", three_tabs()), start);

    assert!(!world.press("cmd+t"));
    assert_eq!(*world.runtime.trees(), Trees::default());
    let description = world.runtime.layers().options.description();
    assert_eq!(description, Description::default());
}

#[test]
fn text_that_looks_like_code_stays_text() {
    let code = "(close-tab 1)";

    let world = World::seeing("", view_of(vec![tab(1, code)]));

    assert!(world.list().contains(&code.to_owned()));
    assert_eq!(world.requests(), []);
}
