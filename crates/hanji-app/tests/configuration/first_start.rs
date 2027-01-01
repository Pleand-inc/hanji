#![cfg(test)]

use std::io::ErrorKind;

use hanji_configuration::names::PartName;
use hanji_configuration::request::{Act, Effect, FolderRequest, NotKept};
use hanji_configuration::runtime::Start;

use crate::saving::requests_of_the_folder;
use crate::tools::{checked, conditions_of_the_other_views};
use crate::world::{
    DEFAULT, World, command_with, failure_of, is_true, part_with, read_of_the_user, tab,
    three_tabs, view_of, word, works,
};

const HOME_ALONE: [&str; 1] = ["~/"];
const STARTS: &str = "(start-in \"~/shop\")";

fn first_start_with(node: &str) -> String {
    format!("(define-part :first-start (lambda (view folders) {node}))")
}

fn first_start_that_fails_when(condition: &str) -> String {
    first_start_with(&format!("(if {condition} (car '()) (row))"))
}

fn offer(world: &mut World, folders: Option<&[&str]>) {
    let folders = folders.map(|folders| folders.iter().map(|one| (*one).to_owned()).collect());
    world.runtime.set_the_folders_to_start_in(folders);
    world.settle();
}

fn reason_of_the_refusal() -> String {
    format!("(set-value! 'seen (refusal-reason {STARTS}))")
}

fn starts_in_the_shop(is_kept: bool) -> Act {
    Act::StartIn {
        folder: "~/shop".to_owned(),
        is_kept,
    }
}

#[test]
fn the_function_gets_the_view_and_the_folders_in_their_order() {
    let node = "(row (text (get (car (get view :tabs)) :name)) (map text folders))";
    let view = view_of(vec![tab(1, "결제")]);
    let mut world = World::seeing(&first_start_with(node), view);

    offer(&mut world, Some(&["/usr/share", "~/shop", "~/"]));

    let texts = world.texts(PartName::FirstStart);
    assert_eq!(texts, ["결제", "/usr/share", "~/shop", "~/"]);
}

#[test]
fn the_part_is_built_only_while_folders_are_offered() {
    let built = first_start_with("(begin (log-message \"built\") (row))");
    let mut world = World::with(&built);
    for (folders, wanted) in [(None, 0), (Some(&HOME_ALONE[..]), 1), (None, 0)] {
        offer(&mut world, folders);
        world.forget();

        world.change_the_view(|view| view.tabs[0].tab.name.push('!'));

        assert_eq!(world.count_in_the_log("built"), wanted, "{folders:?}");
        let is_shown = world.runtime.trees().of(PartName::FirstStart).is_some();
        assert_eq!(is_shown, folders.is_some());
    }
}

#[test]
fn a_first_start_that_fails_keeps_the_configuration_out() {
    let mut world = World::with(&part_with("(text \"mine\")"));

    world.save(&first_start_with("(car '())"));

    assert_eq!(world.list(), ["mine"]);
    let notices = world.notices();
    assert!(notices[0].contains("init.scm:1:"), "{notices:?}");
}

#[test]
fn a_first_start_that_fails_with_more_folders_alone_comes_into_force() {
    works(&first_start_that_fails_when("(> (length folders) 1)"));
}

#[test]
fn a_first_start_that_fails_with_one_list_alone_is_found_with_it() {
    for (count, told) in [
        (1, "the home folder alone"),
        (4, "three folders used before"),
    ] {
        let fails = first_start_that_fails_when(&format!("(= (length folders) {count})"));

        let (output, text) = checked(&format!("first-start-folders-{count}"), &fails);

        assert!(text.contains(told), "{count}: {text}");
        assert_eq!(output.status, 1);
    }
}

#[test]
fn a_first_start_that_fails_with_one_view_alone_is_found_with_it() {
    let without_a_tab = ("(null? (get view :tabs))".to_owned(), "that has no tab");
    let conditions = conditions_of_the_other_views()
        .into_iter()
        .chain([without_a_tab]);
    for (number, (condition, view)) in conditions.enumerate() {
        let fails = first_start_that_fails_when(&condition);

        let (output, text) = checked(&format!("first-start-view-{number}"), &fails);

        assert!(text.contains(view), "{condition}: {text}");
        assert!(text.contains("and the home folder alone"), "{text}");
        assert_eq!(output.status, 1);
    }
}

#[test]
fn a_folder_to_start_in_is_given_to_the_folder_of_the_configuration_and_then_to_the_app() {
    let world = World::after(&format!("(set-value! 'seen {STARTS})"));

    let kept = FolderRequest::StartIn("~/shop".to_owned());
    assert_eq!(requests_of_the_folder(&world), [kept]);
    assert!(is_true(&world.seen()));
    assert_eq!(world.acts(), [starts_in_the_shop(true)]);
    assert!(world.effects.contains(&Effect::ReadTheConfigurationAgain));
    assert_eq!(world.notices(), Vec::<String>::new());
}

#[test]
fn a_folder_that_was_not_kept_is_refused_and_given_to_the_app_all_the_same() {
    let mut world = World::with_the_command(&reason_of_the_refusal());
    world.answer_of_the_folder = Err(NotKept::NotSaved(ErrorKind::PermissionDenied));

    world.run("go");

    assert_eq!(world.seen(), word("not-saved"));
    assert_eq!(world.acts(), [starts_in_the_shop(false)]);
}

#[test]
fn a_folder_that_a_file_of_the_person_sets_is_refused_and_written_nowhere() {
    let init = command_with(&reason_of_the_refusal());
    let sets_it = format!("{init} (set-options! :new-tab-folder \"~/\")");
    let start = Start::With {
        user: read_of_the_user(&[("init.scm", &sets_it)]),
        copy: None,
    };
    let mut world = World::started((DEFAULT, three_tabs()), start);

    world.run("go");

    assert_eq!(world.seen(), word("set-in-a-file"));
    assert_eq!(requests_of_the_folder(&world), []);
    assert_eq!(world.acts(), [starts_in_the_shop(false)]);
}

#[test]
fn a_folder_that_the_option_does_not_take_is_the_error_of_the_option() {
    let world = World::after("(start-in 3)");

    let of_the_form = failure_of("(set-options! :new-tab-folder 3)");
    let failure = world.failure();
    for part in [&of_the_form.message, &of_the_form.expected] {
        assert!(failure.contains(part.as_str()), "{failure}");
    }
    assert_eq!(requests_of_the_folder(&world), []);
    assert_eq!(world.acts(), []);
}
