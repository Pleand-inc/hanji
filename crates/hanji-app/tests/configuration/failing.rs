#![cfg(test)]

use std::time::Duration;

use hanji_configuration::layout::Scrolls;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::shape::Area;
use hanji_configuration::request::{Act, LastingNotice, Notice};
use hanji_configuration::runtime::Start;
use hanji_configuration::sentences::{Failed, GONE_AFTER_A_RELOAD, TOO_MANY_WAIT};
use hanji_configuration::tree::{PlaceName, Trees};
use hanji_configuration::view::{Connection, View};
use hanji_lisp::{Failure, Kind, Place};
use hanji_protocol::answer::{Refusal, WouldStop};
use hanji_protocol::numbers::TabNumber;

use crate::world::{
    Answer, DEFAULT, World, command_with, is_true, order, part_with, read, tab, three_tabs,
    view_of, with_an_open_drawer,
};

const OF_THE_USER: &str = "화면의 한 부분을 그리지 못했어요. 그 부분은 기본 모양으로 보여요";
const OF_THE_DEFAULT: &str = "화면의 한 부분을 그리지 못했어요. 그 부분은 비어 있어요";
const AT_A_RELOAD: &str = "설정을 적용하지 못했어요. 앞의 설정을 그대로 써요";
const WITH_THE_COPY: &str = "설정을 적용하지 못했어요. 마지막으로 적용된 설정을 써요";
const WITH_THE_DEFAULT: &str = "설정을 적용하지 못했어요. 기본 설정을 써요";
const OF_A_COMMAND: &str = "명령을 끝내지 못했어요";
const LINES_BEFORE_THE_ERROR: &str = "\n\n\n\n\n\n\n\n\n\n\n    ";
const LONGEST_WAIT_OF_A_COMMAND: Duration = Duration::from_secs(15);

fn refuses_long_names() -> String {
    part_with(
        "(column
           (map (lambda (tab)
                  (if (= (get tab :id) 100) (car '()) (text (get tab :name))))
                (get view :tabs)))",
    )
}

fn started_with(default: &str, view: View) -> World {
    let start = Start::With {
        user: None,
        copy: None,
    };
    World::started((default, view), start)
}

fn default_with(part: &str, function: &str) -> String {
    let begin = format!("(define-part {part}");
    let (before, after) = DEFAULT.split_once(&begin).unwrap();
    let end = after
        .find("\n(define-part")
        .or_else(|| after.find("\n(bind-key"));
    let (_, rest) = after.split_at(end.unwrap());
    format!("{before}{begin} {function}){rest}")
}

fn last_notice(world: &World) -> String {
    world.notices().pop().unwrap()
}

fn lists_drawn_after(world: &mut World, command: &str) -> Vec<Vec<String>> {
    let mut drawn = vec![world.list()];
    world.runtime.run(order(command));
    while world.runtime.has_work() || world.runtime.wants_a_frame() {
        world.advance();
        drawn.push(world.list());
    }
    drawn.dedup();
    drawn
}

#[test]
fn a_part_that_fails_on_a_new_tab_gives_way_to_the_default_part() {
    let mut world = World::with(&format!(
        "(define-part :tab-bar (lambda (view) (text \"my bar\")))
         (bind-key \"cmd+r\" 'new-tab) {}",
        refuses_long_names()
    ));
    let of_the_user = ["하나", "둘", "셋"];

    let drawn = lists_drawn_after(&mut world, "new-tab");

    let of_the_default = ["default list", "하나", "둘", "셋", ""];
    assert_eq!(drawn, [&of_the_user[..], &of_the_default[..]]);
    assert_eq!(world.texts(PartName::TabBar), ["my bar"]);
    world.forget();
    assert!(world.press("cmd+r"));
    assert_eq!(world.requests().len(), 1);
}

const WIDE: &str = "(define-value 'list-width 200)
    (define-command 'break (lambda () (set-value! 'list-width \"wide\")))
    (define-command 'mend (lambda () (set-value! 'list-width 200)))
    (define-part :agent-list (lambda (view) (row (text :width (value 'list-width) \"mine\"))))";

#[test]
fn a_part_that_fails_on_a_value_stays_replaced() {
    let mut world = World::with(WIDE);
    let of_the_default = ["default list", "하나", "둘", "셋"];

    let drawn = lists_drawn_after(&mut world, "break");
    assert_eq!(drawn, [&["mine"][..], &of_the_default[..]]);

    let drawn = lists_drawn_after(&mut world, "mend");
    assert_eq!(drawn, [of_the_default]);
}

#[test]
fn a_replaced_part_is_not_called_again() {
    let mut world = World::with(WIDE);
    world.run("break");
    assert_eq!(world.notices().len(), 1);

    world.change_the_view(|view| "결제".clone_into(&mut view.tabs[0].tab.name));

    assert!(world.list().contains(&"결제".to_owned()));
    assert_eq!(world.notices().len(), 1);
}

#[test]
fn a_corrected_part_is_shown_again() {
    let mut world = World::with(WIDE);
    world.run("break");

    world.save(&part_with("(text \"corrected\")"));

    assert_eq!(world.list(), ["corrected"]);
}

const FAILS: &str = "(lambda (view) (begin (log-message \"built\") (car '())))";

fn area_of(world: &World, name: PlaceName) -> Option<Area> {
    let plan = world.plan();
    plan.place_of(&plan.layout(&Scrolls::default()), name)
}

#[test]
fn the_agent_terminal_fills_the_window_when_the_default_window_fails() {
    let world = started_with(&default_with(":window", FAILS), three_tabs());

    assert_eq!(
        area_of(&world, PlaceName::AgentTerminal),
        Some(Area::at_the_origin(three_tabs().size))
    );
}

#[test]
fn the_drawer_takes_two_fifths_when_the_default_window_fails() {
    let view = view_of(vec![with_an_open_drawer(tab(1, "하나"))]);
    let world = started_with(&default_with(":window", FAILS), view.clone());

    let whole = Area::at_the_origin(view.size);
    let agent = Area {
        height: 480.0,
        ..whole
    };
    let drawer = Area {
        y: 480.0,
        height: 320.0,
        ..whole
    };
    assert_eq!(area_of(&world, PlaceName::AgentTerminal), Some(agent));
    assert_eq!(area_of(&world, PlaceName::Drawer), Some(drawer));
}

#[test]
fn the_place_of_a_default_part_that_fails_is_empty() {
    for (part, broken, other) in [
        (":agent-list", PartName::AgentList, PartName::TabBar),
        (":tab-bar", PartName::TabBar, PartName::AgentList),
    ] {
        let mut world = started_with(&default_with(part, FAILS), three_tabs());

        assert_eq!(world.runtime.trees().of(broken), None, "{part}");
        assert!(world.runtime.trees().of(other).is_some(), "{part}");
        assert!(area_of(&world, PlaceName::AgentTerminal).is_some());
        assert!(world.press("cmd+t"));
    }
}

#[test]
fn a_command_that_fails_leaves_what_it_did() {
    let mut world = World::after("(open-tab) (set-value! 'list-shown #f) (/ 1 0)");

    assert!(world.runtime.view().tab(TabNumber(100)).is_some());
    assert!(!is_true(&world.value("list-shown")));
    assert_eq!(world.notices().len(), 1);
    world.forget();
    assert!(world.press("cmd+t"));
    assert_eq!(world.requests().len(), 1);
}

fn notices_after(refusal: Refusal, body: &str) -> World {
    let mut world = World::with_the_command(body);
    world.answers.push_back(Answer::Refuses(refusal));
    world.run("go");
    world
}

#[test]
fn a_refused_new_tab_is_told_in_its_own_text() {
    let world = notices_after(Refusal::TooManyTabs, "(open-tab)");

    assert_eq!(
        world.notices(),
        ["탭은 64개까지 열 수 있어요. 탭을 닫고 다시 시도해 주세요"]
    );
}

#[test]
fn a_reason_without_a_text_is_told_by_its_name() {
    let world = World::after("(focus :drawer)");

    let notice = last_notice(&world);
    assert!(notice.starts_with("명령이 거절됐어요"), "{notice}");
    assert!(notice.contains("drawer-closed"), "{notice}");
}

#[test]
fn a_question_that_is_open_is_told_by_no_notice() {
    let needs = Refusal::NeedsConfirmation(WouldStop::TheAgent);
    let world = notices_after(needs, "(close-tab 1)");

    assert!(world.runtime.question().is_some());
    assert_eq!(world.notices(), Vec::<String>::new());
}

#[test]
fn a_lost_connection_is_told_by_no_notice() {
    let view = View {
        connection: Connection::Lost,
        ..three_tabs()
    };
    let mut world = World::seeing(&command_with("(open-tab)"), view);

    world.run("go");

    assert_eq!(world.notices(), Vec::<String>::new());
}

#[test]
fn a_refusal_that_the_command_handled_is_told_by_no_notice() {
    let world = notices_after(
        Refusal::TooManyTabs,
        "(if (refused? (open-tab)) 'handled 'opened)",
    );

    assert_eq!(world.notices(), Vec::<String>::new());
}

#[test]
fn a_refusal_before_the_end_of_the_command_is_in_the_log_alone() {
    let world = notices_after(
        Refusal::TooManyTabs,
        "(open-tab :folder \"~/a\") (open-tab :folder \"~/b\")",
    );

    assert_eq!(world.notices(), Vec::<String>::new());
    assert_eq!(world.count_in_the_log("too-many-tabs"), 1);
}

#[test]
fn a_failed_reload_is_told_with_its_place() {
    let mut world = World::with("");

    world.save(&format!("{LINES_BEFORE_THE_ERROR}frobnicate"));

    assert_eq!(
        last_notice(&world),
        format!("{AT_A_RELOAD}. init.scm:12:5 모르는 이름이에요")
    );
}

fn at_the_start(copy: Option<&str>) -> World {
    let files = |text: &str| Some(read(&[("init.scm", text)]));
    let start = Start::With {
        user: files("(car '())"),
        copy: copy.and_then(files),
    };
    World::started((DEFAULT, three_tabs()), start)
}

#[test]
fn a_failure_at_the_start_is_told_with_what_is_in_force() {
    for (copy, sentence) in [
        (Some("(define a 1)"), WITH_THE_COPY),
        (None, WITH_THE_DEFAULT),
        (Some("(cdr '())"), WITH_THE_DEFAULT),
    ] {
        let notice = last_notice(&at_the_start(copy));
        assert!(notice.starts_with(sentence), "{notice}");
    }
}

#[test]
fn a_part_that_fails_is_told_with_what_stands_in_its_place() {
    let mut of_the_user = World::with(WIDE);
    of_the_user.run("break");
    let of_the_default = started_with(&default_with(":agent-list", FAILS), three_tabs());

    assert!(last_notice(&of_the_user).starts_with(OF_THE_USER));
    assert!(last_notice(&of_the_default).starts_with(OF_THE_DEFAULT));
}

#[test]
fn each_other_end_of_a_command_is_told_in_its_sentence() {
    assert!(last_notice(&World::after("(car '())")).starts_with(OF_A_COMMAND));

    let mut world = World::with("(define-command 'review (lambda () #t))");
    world.answers.push_back(Answer::Waits);
    world.run("new-tab");
    for _ in 0..65 {
        world.runtime.run(order("review"));
    }
    world.settle();
    assert_eq!(last_notice(&world), TOO_MANY_WAIT);
    world.save("");
    world.accept_what_waits();
    assert_eq!(last_notice(&world), GONE_AFTER_A_RELOAD);
}

fn failing_in_another_file(form: &str) -> World {
    let user = read(&[("init.scm", "(load \"list.scm\")"), ("list.scm", form)]);
    let start = Start::With {
        user: Some(user),
        copy: None,
    };
    World::started((DEFAULT, three_tabs()), start)
}

#[test]
fn each_failure_is_told_with_its_place_in_another_file() {
    let error = format!("{LINES_BEFORE_THE_ERROR}(car '())");
    let mut part = failing_in_another_file(&format!(
        "(define-command 'hide (lambda () (set-value! 'list-shown #f)))
(define-part :tab-bar (lambda (view) (if (value 'list-shown) (row) {}",
        error.replacen('\n', "", 1) + ")))"
    ));
    part.run("hide");
    let mut command = failing_in_another_file(&format!("(define-command 'go (lambda (){error}))"));
    command.run("go");

    let at_the_start = failing_in_another_file(&error);
    for notice in [&at_the_start, &part, &command].map(last_notice) {
        assert!(
            notice.contains("list.scm:12:5 값의 종류가 맞지 않아요"),
            "{notice}"
        );
    }
}

#[test]
fn a_default_window_that_fails_is_told_and_not_built_again() {
    let mut world = started_with(&default_with(":window", FAILS), three_tabs());
    assert!(last_notice(&world).starts_with(OF_THE_DEFAULT));

    world.change_the_view(|view| view.tabs.truncate(2));

    assert_eq!(world.count_in_the_log("log-message: built"), 1);
    assert_eq!(world.notices().len(), 1);
    assert_eq!(*world.runtime.trees(), Trees::default());
}

#[test]
fn the_notice_of_a_part_lasts_until_a_configuration_comes_into_force() {
    let mut world = World::with(WIDE);
    world.forget();
    world.run("break");
    assert!(matches!(
        &world.told()[..],
        [Notice::Lasts(LastingNotice::PartFailed, _)]
    ));
    world.forget();

    world.save("");

    assert!(
        world
            .told()
            .contains(&Notice::Ended(LastingNotice::PartFailed))
    );
}

#[test]
fn the_notice_of_a_later_failure_takes_the_place_of_the_earlier_one() {
    let mut world = World::with("");
    world.forget();

    for line in 0..10 {
        world.save(&format!("{}(car '())", "\n".repeat(line)));
    }

    let told = world.told();
    assert!(
        told.iter()
            .all(|notice| matches!(notice, Notice::Lasts(LastingNotice::ConfigurationFailed, _)))
    );
    assert!(last_notice(&world).contains("init.scm:10:1"));
}

#[test]
fn the_notice_of_a_command_does_not_last() {
    let world = World::after("(car '())");

    let told = world.told();
    assert!(matches!(told.last(), Some(Notice::Happened(_))), "{told:?}");
}

#[test]
fn a_notice_ends_with_the_place_and_the_words_for_the_kind() {
    for (kind, words) in [
        (Kind::Read, "쓰는 법에 맞지 않아요"),
        (Kind::File, "파일을 읽지 못했어요"),
        (Kind::UnknownName, "모르는 이름이에요"),
        (Kind::NotYetDefined, "아직 정의하지 않은 이름이에요"),
        (Kind::Duplicate, "같은 이름을 두 번 정했어요"),
        (Kind::Arguments, "값의 개수가 맞지 않아요"),
        (Kind::Type, "값의 종류가 맞지 않아요"),
        (Kind::Value, "쓸 수 없는 값이에요"),
        (Kind::Number, "계산할 수 없는 수예요"),
        (Kind::NotAllowedHere, "여기에서는 쓸 수 없어요"),
        (Kind::Raised, "설정이 스스로 멈췄어요"),
        (Kind::LimitSteps, "계산이 너무 길어요"),
        (Kind::LimitDepth, "너무 깊이 겹쳤어요"),
        (Kind::LimitMemory, "메모리를 너무 많이 썼어요"),
        (Kind::LimitWaiting, "답을 너무 오래 기다렸어요"),
        (Kind::Internal, "hanji 안에서 문제가 생겼어요"),
    ] {
        let failure = Failure {
            kind,
            place: Place {
                file: "init.scm".to_owned(),
                line: 12,
                column: 5,
                end_line: 12,
                end_column: 9,
            },
            first_set_at: None,
            message: "a message".to_owned(),
            expected: String::new(),
            found: String::new(),
            nearest: None,
            calls: Vec::new(),
        };
        assert_eq!(
            Failed::Command.because_of(&failure),
            format!("{OF_A_COMMAND}. init.scm:12:5 {words}")
        );
    }
}

#[test]
fn what_an_error_says_beyond_its_kind_is_in_the_log_alone() {
    let mut of_a_name = World::with("");
    of_a_name.save("(opne-tab)");
    let of_a_command = World::after("(error \"no such window\" 3)");

    for (world, words, said) in [
        (&of_a_name, "모르는 이름이에요", "open-tab"),
        (&of_a_command, "설정이 스스로 멈췄어요", "no such window"),
    ] {
        let notice = last_notice(world);
        assert!(notice.ends_with(words), "{notice}");
        assert!(world.count_in_the_log(said) > 0, "{:?}", world.log());
    }
}

fn word_of_the_kind(failure: &str) -> String {
    failure.split(": ").nth(1).unwrap_or(failure).to_owned()
}

#[test]
fn a_failure_of_a_file_has_the_word_of_its_kind() {
    for (init, word) in [
        ("[x 1]", "read"),
        ("(load \"missing.scm\")", "file"),
        ("(opne-tab)", "unknown-name"),
        ("(later) (define (later) 1)", "not-yet-defined"),
        ("(define a 1) (define a 1)", "duplicate"),
        ("(car)", "arguments"),
        ("(get (table) :a)", "value"),
        ("(/ 1 0)", "number"),
        ("(open-tab)", "not-allowed-here"),
    ] {
        let mut world = World::with("");

        world.save(init);

        assert_eq!(word_of_the_kind(&world.failure()), word, "{init}");
    }
}

#[test]
fn a_command_past_a_limit_fails_with_the_word_of_that_limit() {
    for (body, word) in [
        ("(let on () (on))", "limit-steps"),
        ("(let on () (+ 1 (on)))", "limit-depth"),
        (
            "(let on ((text \"0123456789\")) (on (string-append text text)))",
            "limit-memory",
        ),
        ("(open-tab)", "limit-waiting"),
    ] {
        let mut world = World::with_the_command(body);
        world.answers.push_back(Answer::Waits);

        world.run("go");
        world.wait(LONGEST_WAIT_OF_A_COMMAND);

        assert_eq!(word_of_the_kind(&world.failure()), word, "{body}");
    }
}

#[test]
fn the_operations_of_a_tab_that_does_not_exist_are_refused() {
    let world = World::after("(select-tab 999999)");

    assert!(last_notice(&world).contains("no-such-tab"));
    assert_eq!(world.acts(), Vec::<Act>::new());
}
