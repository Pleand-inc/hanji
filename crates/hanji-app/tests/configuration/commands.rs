#![cfg(test)]

use hanji_app::configuration::names::PartName;
use hanji_app::configuration::request::{Act, TabRequest};
use hanji_app::configuration::sentences::TOO_MANY_WAIT;
use hanji_lisp::{Data, Kind};
use hanji_protocol::numbers::TabNumber;

use crate::world::{Answer, World, failure_of, fault_of, order, part_with};

const REVIEW: &str = "(define-command 'review (lambda () (open-tab :folder \"~/review\")))";
const CLICKS: [&str; 2] = [":on-click", ":on-secondary-click"];

#[test]
fn a_key_runs_a_command_of_the_user() {
    let mut world = World::with(&format!("{REVIEW} (bind-key \"cmd+r\" 'review)"));

    assert!(world.press("cmd+r"));

    let requests = world.requests();
    assert!(
        matches!(&requests[..], [TabRequest::Open { folder, .. }] if folder == "~/review"),
        "{requests:?}"
    );
}

#[test]
fn a_key_and_a_click_give_the_command_their_argument() {
    let mut world = World::with(&format!(
        "(define-value 'seen '())
         (define-command 'select-tab-at
           (lambda (place) (set-value! 'seen (cons place (value 'seen)))))
         (bind-key \"cmd+2\" 'select-tab-at 2)
         {}",
        part_with("(row :height 20 :on-click '(select-tab-at 2))")
    ));

    world.press("cmd+2");
    world.click(PartName::AgentList, &[]);

    assert_eq!(world.seen(), Data::List(vec![Data::Integer(2); 2]));
}

#[test]
fn a_key_that_names_no_command_fails_at_the_name() {
    let failure = failure_of(&format!("{REVIEW}\n(bind-key \"cmd+r\" 'reveiw)"));

    assert_eq!((failure.place.line, failure.place.column), (2, 19));
    assert!(failure.to_string().contains("`review`"), "{failure}");
}

#[test]
fn a_key_with_an_argument_too_many_fails_at_its_form() {
    let failure = failure_of(&format!("{REVIEW}\n(bind-key \"cmd+r\" 'review 1)"));

    assert_eq!(failure.kind, Kind::Arguments);
    assert_eq!((failure.place.line, failure.place.column), (2, 1));
}

#[test]
fn a_click_that_names_no_command_fails_at_its_text() {
    for click in CLICKS {
        let part = part_with(&format!("\n(text {click} '(reveiw) \"a\")"));
        let failure = failure_of(&format!("{REVIEW}{part}"));

        assert_eq!((failure.place.line, failure.place.column), (2, 1));
        assert!(failure.to_string().contains("`review`"), "{failure}");
    }
}

#[test]
fn a_click_with_an_argument_too_many_fails_at_its_text() {
    for click in CLICKS {
        let failure = fault_of(&format!("\n(text {click} '(new-tab 1) \"a\")"));

        assert_eq!(failure.kind, Kind::Arguments, "{click}");
        assert_eq!((failure.place.line, failure.place.column), (2, 1));
    }
}

#[test]
fn two_keys_in_a_row_run_one_after_the_other() {
    let mut world = World::with("");
    world.answers.push_back(Answer::Waits);
    world.press("cmd+t");
    world.press("cmd+w");
    assert_eq!(world.requests().len(), 1);

    world.accept_what_waits();

    assert_eq!(
        world.requests()[1..],
        [TabRequest::Close {
            tab: TabNumber(100),
            is_confirmed: false,
        }]
    );
}

#[test]
fn a_key_past_the_64_that_wait_runs_nothing_and_says_so() {
    let mut world = World::with("");
    world.answers.push_back(Answer::Waits);
    world.run("new-tab");
    for _ in 0..64 {
        world.runtime.run(order("close-shown"));
    }

    world.press("cmd+t");
    assert_eq!(world.notices(), vec![TOO_MANY_WAIT.to_owned()]);
    world.accept_what_waits();

    let is_opened = |request: &&TabRequest| matches!(request, TabRequest::Open { .. });
    assert_eq!(world.requests().iter().filter(is_opened).count(), 1);
}

#[test]
fn a_click_past_the_64_that_wait_runs_nothing_and_says_so() {
    let mut world = World::with("(define-command 'nothing (lambda () #t))");
    world.answers.push_back(Answer::Waits);
    world.run("new-tab");
    for _ in 0..64 {
        world.runtime.run(order("nothing"));
    }

    let the_row_of_the_second_tab = [2];
    world.click(PartName::AgentList, &the_row_of_the_second_tab);
    assert_eq!(world.notices(), vec![TOO_MANY_WAIT.to_owned()]);
    world.accept_what_waits();
    assert_eq!(world.acts(), vec![Act::ShowTheNewTab(TabNumber(100))]);

    world.click(PartName::AgentList, &the_row_of_the_second_tab);
    assert_eq!(world.acts().last(), Some(&Act::ShowTheTab(TabNumber(2))));
}
