#![cfg(test)]

use std::time::Duration;

use hanji_channel::Code;

use super::shell_of_a_test::{Ended, RunningCommand, run};
use super::trusting::is_open_to_others;
use super::world_with_others::{AT_WORK, WorldWithOthers};

const OPENS: &[&str] = &["access", "on"];
const ANSWER_HERE: &str = "이 컴퓨터의 화면에서 확인해 주세요";
const NOT_CONFIRMED: &str = "확인하지 않아서 그만뒀어요";
const RESTS: &str = "바로 앞의 확인에 답하지 않았어요. ";
const HOW_TO_GO_ON: &str =
    "부터 다시 실행할 수 있어요. hanji 창에서 컴퓨터 선택을 열면 바로 실행할 수 있어요\n";
const SHORT_OF_A_MINUTE: Duration = Duration::from_secs(55);
const PAST_A_MINUTE: Duration = Duration::from_secs(6);
const SHORT_OF_FIVE_MINUTES: Duration = Duration::from_secs(290);
const PAST_FIVE_MINUTES: Duration = Duration::from_secs(11);

fn is_refused_until_a_time(ended: &Ended) -> bool {
    ended.status == Some(1)
        && ended.lines.is_empty()
        && ended.problems.starts_with(RESTS)
        && ended.problems.ends_with(HOW_TO_GO_ON)
}

fn the_person_cancels(others: &mut WorldWithOthers) {
    others.enclave.nobody_confirms();
    let ended = run(others, OPENS);
    assert_eq!(ended.status, Some(1));
    assert_eq!(ended.lines, [ANSWER_HERE]);
    assert_eq!(ended.problems, format!("{NOT_CONFIRMED}\n"));
    assert_eq!(others.trust.numbers_asked_for, 1);
}

fn begins_a_question(others: &mut WorldWithOthers) -> RunningCommand {
    others.enclave.nobody_answers_yet();
    let on = RunningCommand::begin(others, OPENS);
    others.wait_until("a number for the act", |others| {
        others.trust.numbers_given == 1
    });
    others.steps(100);
    on
}

#[test]
fn after_a_question_that_was_cancelled_no_command_asks_and_what_asks_nothing_goes_on() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    the_person_cancels(&mut others);
    let code = Code::draw(412).unwrap().shown();
    let that_ask: [&[&str]; 5] = [
        OPENS,
        OPENS,
        &["create-group"],
        &["add"],
        &["join", "--organization", &code],
    ];
    for words in that_ask {
        let ended = run(&mut others, words);
        assert!(is_refused_until_a_time(&ended), "{words:?}: {ended:?}");
    }
    assert_eq!(others.trust.numbers_asked_for, 1);
    assert_eq!(others.relay.count_of_the_rooms, 0);
    is_open_to_others(&mut others);
    let that_ask_nothing: [&[&str]; 2] = [&["list"], &["access", "off"]];
    for words in that_ask_nothing {
        assert_eq!(run(&mut others, words).status, Some(0), "{words:?}");
    }
}

#[test]
fn commands_ask_again_after_five_minutes() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    the_person_cancels(&mut others);
    others.enclave.the_person_confirms_again();
    others.time_passes(SHORT_OF_FIVE_MINUTES);
    assert!(is_refused_until_a_time(&run(&mut others, OPENS)));
    others.time_passes(PAST_FIVE_MINUTES);
    assert_eq!(run(&mut others, OPENS).status, Some(0));
}

#[test]
fn commands_ask_again_as_soon_as_the_person_opens_the_list_of_computers() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    the_person_cancels(&mut others);
    others.enclave.the_person_confirms_again();
    others.open_the_list();
    others.steps(2);
    assert_eq!(run(&mut others, OPENS).status, Some(0));
}

#[test]
fn a_question_that_nobody_answers_for_a_minute_ends_its_command_and_counts_no_more() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let mut on = begins_a_question(&mut others);
    others.time_passes(SHORT_OF_A_MINUTE);
    others.steps(50);
    assert!(!on.is_ended());
    others.time_passes(PAST_A_MINUTE);
    let ended = on.ends(&mut others);
    assert_eq!(ended.status, Some(1));
    assert_eq!(ended.problems, format!("{NOT_CONFIRMED}\n"));
    others.enclave.the_person_answers();
    others.steps(300);
    assert_eq!(others.trust.acts, []);
    assert!(is_refused_until_a_time(&run(&mut others, OPENS)));
}

#[test]
fn a_command_that_is_ended_while_the_system_asks_does_nothing_and_no_later_one_asks() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let on = begins_a_question(&mut others);
    on.gets_killed(&mut others);
    for _ in 0..3 {
        assert!(is_refused_until_a_time(&run(&mut others, OPENS)));
    }
    others.enclave.the_person_answers();
    others.steps(300);
    assert_eq!(others.enclave.questions().len(), 1);
    assert_eq!(others.trust.acts, []);
}
