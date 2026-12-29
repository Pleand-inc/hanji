#![cfg(test)]

use std::fs::{self, File};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::{Duration, Instant};

use hanji_app::without_a_holder::NUMBER_OF_THE_REASON;
use hanji_configuration::pipe::elements::{Element, ElementKind};
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::{Appearance, Clipboard, Told};
use hanji_protocol::closing::{Reason, SpokenByTheHolder};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::kind::KindFromViewer;
use hanji_protocol::screen::{Modes, MouseReports};
use hanji_protocol::tabs::Tab;
use hanji_protocol::versions::Versions;
use hanji_protocol::viewer::FromViewer;

use crate::holder_of_a_test::{
    AnswerToAShow, HolderOfATest, NEWER_THAN_THE_APP, VERSION_OF_THE_APP,
};
use crate::names::names_asked_for;
use crate::pressed_keys::{ENTER, command, named};
use crate::reports::colours;
use crate::world::{CORNER_OF_THE_TERMINALS, World, cell, no_modes, row_of, tab, tabs};

const LOST: &str = "터미널과 연결이 끊겼어요. 다시 연결하고 있어요";
const OLD_VERSION_GOES_ON: &str = "새 버전으로 바꾸지 못했어요. 지금 버전으로 계속 쓸 수 있어요";
pub const NOT_STARTED: &str = "터미널을 시작하지 못했어요. 다시 시도해 주세요";
const FILE_MISSING: &str = "앱에 필요한 파일이 없어요. hanji를 다시 설치해 주세요";
pub const VERSION_NOT_COMMON: &str =
    "앱과 터미널의 버전이 맞지 않아요. hanji를 새 버전으로 설치해 주세요";
const TOO_MANY_VIEWERS: &str = "한 번에 16곳에서 볼 수 있어요. 다른 창을 닫고 다시 시도해 주세요";
const NOT_COPIED: &str = "글을 모두 불러오지 못해서 복사하지 못했어요. 다시 복사해 주세요";
const TRY_AGAIN: &str = "다시 시도";
pub const NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN: u32 = 2;
pub const MILLISECONDS_OF_A_TRY: u64 = 5_000;

pub fn told_reason(world: &World) -> Option<String> {
    world.last_elements().into_iter().find(|label| {
        [
            NOT_STARTED,
            FILE_MISSING,
            VERSION_NOT_COMMON,
            TOO_MANY_VIEWERS,
        ]
        .contains(&label.as_str())
    })
}

fn version_not_common() -> Reason {
    Reason::VersionNotCommon(SpokenByTheHolder {
        versions: Versions {
            lowest: 7,
            highest: 9,
        },
        version_of_the_holder: "9.0.0".to_owned(),
    })
}

fn shows_faint_rows(world: &World) -> bool {
    let terminals = &world.session.app.scene.terminals;
    terminals.iter().all(|terminal| terminal.is_lost)
}

fn attached_to(version: &str) -> World {
    let mut holder = HolderOfATest::with(tabs(1));
    holder.version = version.to_owned();
    let mut world = World::unattached(holder, "");
    world.put_the_program("hanji-holder");
    world.begin_the_holder();
    world.show_the_window();
    world
}

#[test]
fn a_lost_holder_leaves_the_faint_rows_and_a_notice() {
    let mut world = World::of(tabs(1));
    world.show(10, &["last"]);
    world.end_the_holder();
    assert_eq!(world.notice(), Some(LOST));
    assert!(shows_faint_rows(&world));
    assert_eq!(world.rows_shown(0)[0], "last");
}

#[test]
fn the_app_attaches_again_within_2_seconds_and_shows_the_present_rows() {
    let mut world = World::of(tabs(1));
    world.show(10, &["before"]);
    world.end_the_holder();
    for _ in 0..30 {
        world.wait(1_000);
    }
    assert_eq!(world.notice(), Some(LOST));
    world.show(10, &["present"]);
    world.begin_the_holder();
    for _ in 0..20 {
        world.wait(100);
    }
    assert_eq!(world.notice(), None);
    assert!(!shows_faint_rows(&world));
    assert_eq!(world.rows_shown(0)[0], "present");
}

#[test]
fn a_reason_that_no_further_try_changes_takes_the_place_of_the_rows() {
    let cases = [
        (version_not_common(), VERSION_NOT_COMMON),
        (Reason::TooManyViewers, TOO_MANY_VIEWERS),
    ];
    for (reason, text) in cases {
        let mut world = World::of(tabs(1));
        world.end_the_holder();
        world.holder.turns_away_with = Some(reason);
        world.begin_the_holder();
        world.wait(1_000);
        world.wait(1_000);
        assert_eq!(told_reason(&world).as_deref(), Some(text));
        assert_eq!(world.notice(), None);
    }
}

#[test]
fn nothing_that_is_given_without_a_connection_is_sent_later() {
    let mut world = World::of(tabs(1));
    world.use_modes(
        10,
        Modes {
            mouse: MouseReports::Presses,
            ..no_modes()
        },
    );
    world.end_the_holder();
    world.forget();
    world.type_text("a");
    world.press_and_let_go(named(ENTER));
    world.press_and_let_go(command("v"));
    world.confirm("한");
    world.click(1, (cell(1, 1), &[]));
    world.begin_the_holder();
    for _ in 0..20 {
        world.wait(100);
    }
    assert!(world.session.focused_terminal().is_some());
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_paste_that_was_on_its_way_is_dropped_with_the_connection() {
    let mut world = World::of(tabs(1));
    world.press_and_let_go(command("v"));
    world.end_the_holder();
    world.forget_the_messages();
    world.begin_the_holder();
    for _ in 0..20 {
        world.wait(100);
    }
    world.give_the_clipboard(Clipboard::Text("ls".to_owned()));
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_handover_is_no_loss_and_sends_what_was_typed_once() {
    let mut world = World::of(tabs(1));
    world.show(10, &["text"]);
    world.forget();
    world.tell(Told::Text("가".to_owned()));
    assert_eq!(world.typed(10), "가");
    world.tell(Told::Text("나".to_owned()));
    world.holder.answers_a_first_message = false;
    let handled = world.holder.count_of_the_messages - 1;
    world.holder.close_with(Reason::HandedOver, handled);
    world.settle();
    world.forget_the_messages();
    world.tell(Told::Text("한글".to_owned()));
    assert_eq!(world.notice(), None);
    assert!(!shows_faint_rows(&world));
    assert_eq!(world.rows_shown(0)[0], "text");
    world.holder.answers_a_first_message = true;
    world.settle();
    assert_eq!(world.typed(10), "나한글");
}

fn kinds_and_what_they_name(world: &World) -> Vec<(KindFromViewer, Vec<u64>)> {
    let named = |message: &FromViewer| match message {
        FromViewer::Show(show) => show.terminals.iter().map(|one| one.terminal.0).collect(),
        FromViewer::Looking(looking) => looking.tab.iter().map(|tab| tab.0).collect(),
        FromViewer::Size(size) => vec![size.terminal.0],
        FromViewer::Taken(taken) => vec![taken.terminal.0],
        FromViewer::Input(input) => vec![input.terminal.0],
        FromViewer::Colours(_)
        | FromViewer::ChangeTabs(_)
        | FromViewer::Start(_)
        | FromViewer::ReadHistory(_)
        | FromViewer::OpenQuickTerminal(_)
        | FromViewer::Session(_)
        | FromViewer::Tell(_)
        | FromViewer::SendText(_)
        | FromViewer::StartReport(_) => Vec::new(),
    };
    let heard = world.holder.heard.iter();
    heard
        .map(|message| (message.kind(), named(message)))
        .collect()
}

#[test]
fn a_handover_tells_the_present_state_and_none_that_was_changed_on_the_way() {
    let mut world = World::of(tabs(3));
    world.forget();
    let handled = world.holder.count_of_the_messages;
    world.holder.answers_a_show_with = AnswerToAShow::Nothing;
    world.change_the_window(|window| window.appearance = Appearance::Dark);
    let present_colours = colours(&world);
    world.press_and_let_go(command("2"));
    let screen = world.screen_of(20, vec![row_of("first")]);
    world.holder.tell(&FromHolder::Screen(screen));
    world.settle();
    world.change_the_window(|window| window.size.height -= 100.0);
    world.type_text("a");
    world.press_and_let_go(command("3"));
    world.type_text("b");
    let sent = kinds_and_what_they_name(&world);
    for message in [
        (KindFromViewer::Colours, vec![]),
        (KindFromViewer::Show, vec![20]),
        (KindFromViewer::Looking, vec![2]),
        (KindFromViewer::Taken, vec![20]),
        (KindFromViewer::Size, vec![20]),
    ] {
        assert!(sent.contains(&message), "{message:?} in {sent:?}");
    }

    world.holder.close_with(Reason::HandedOver, handled);
    world.holder.answers_a_show_with = AnswerToAShow::EveryScreen;
    world.forget_the_messages();
    world.settle();
    assert_eq!(world.holder.count_of_the_attached, 2);
    assert_eq!(colours(&world), present_colours);
    let sent = kinds_and_what_they_name(&world);
    for (kind, named) in [
        (KindFromViewer::Show, vec![vec![30]]),
        (KindFromViewer::Looking, vec![vec![3]]),
        (KindFromViewer::Input, vec![vec![20], vec![30]]),
        (KindFromViewer::Size, vec![]),
    ] {
        let of_the_kind = sent.iter().filter(|(held, _)| *held == kind);
        let told: Vec<Vec<u64>> = of_the_kind.map(|(_, named)| named.clone()).collect();
        assert_eq!(told, named, "{kind:?}");
    }
    assert!(!sent.contains(&(KindFromViewer::Taken, vec![20])));
    assert_eq!(world.holder.typed_into(20), b"a");
    assert_eq!(world.holder.typed_into(30), b"b");
}

fn name_the_shown_tab_b(world: &mut World) {
    world.press_and_let_go(command("r"));
    world.type_text("b");
    world.press_and_let_go(named(ENTER));
}

fn named_b() -> Tab {
    Tab {
        name: "b".to_owned(),
        ..tab(1)
    }
}

fn kinds_of_the_requests(world: &World) -> Vec<KindFromViewer> {
    let heard = world.holder.heard.iter().map(FromViewer::kind);
    heard
        .filter(|kind| [KindFromViewer::ChangeTabs, KindFromViewer::ReadHistory].contains(kind))
        .collect()
}

#[test]
fn requests_on_their_way_at_a_handover_are_sent_once_more_and_answered_once() {
    let on_their_way = [KindFromViewer::ChangeTabs, KindFromViewer::ReadHistory];
    let mut world = World::of(tabs(1));
    world.write_numbered_rows(10, 10);
    world.forget();
    let handled = world.holder.count_of_the_messages;
    world.holder.answers_a_read = false;
    name_the_shown_tab_b(&mut world);
    world.turn_the_wheel(10.0, (cell(1, 1), &[]));
    assert_eq!(kinds_of_the_requests(&world), on_their_way);

    world.holder.close_with(Reason::HandedOver, handled);
    world.holder.answers_a_read = true;
    world.forget_the_messages();
    world.settle();
    world.tell_the_tabs(vec![named_b()]);
    world.holder.accept_the_last();
    world.settle();
    assert_eq!(kinds_of_the_requests(&world), on_their_way);
    assert_eq!(names_asked_for(&world), ["b"]);
    assert_eq!(world.rows_shown(0)[0], "row 0");
    assert!(world.labels().contains(&"b"));
}

#[test]
fn a_request_that_was_handled_without_an_answer_is_given_up_at_the_closing() {
    let mut world = World::of(tabs(1));
    world.write_numbered_rows(10, 200);
    world.holder.answers_a_read = false;
    world.turn_the_wheel(150.0, (cell(1, 1), &[]));
    world.press_at(1, (cell(1, 1), &[]));
    world.drag_to((cell(3, 9), &[]));
    world.let_go_at(1, (cell(3, 9), &[]));
    name_the_shown_tab_b(&mut world);
    assert_eq!(names_asked_for(&world), ["b"]);

    world.holder.answers_a_first_message = false;
    let handled = world.holder.count_of_the_messages;
    world.holder.close_with(Reason::HandedOver, handled);
    world.settle();
    assert_eq!(world.notice(), Some(NOT_COPIED));
    world.holder.tabs = vec![named_b()];
    world.holder.answers_a_first_message = true;
    world.holder.answers_a_read = true;
    world.forget();
    world.settle();
    assert_eq!(names_asked_for(&world), [""; 0]);
    assert!(world.labels().contains(&"b"));
    assert_eq!(world.copied(), [""; 0]);
    assert_eq!(world.rows_shown(0)[0], "row 50");
}

#[test]
fn the_app_connects_at_once_after_a_handover() {
    let mut world = World::of(tabs(1));
    let handled = world.holder.count_of_the_messages;
    world.holder.close_with(Reason::HandedOver, handled);
    world.settle();
    assert_eq!(world.holder.count_of_the_attached, 2);
}

#[test]
fn an_older_holder_is_asked_once_to_hand_over() {
    let world = attached_to("0.0.9");
    assert_eq!(world.holder.count_of_the_handovers, 1);
    assert_eq!(world.notice(), Some(OLD_VERSION_GOES_ON));
    assert_eq!(world.shown_tab(), Some(1));
    let ready = world.folder.join("h/hanji-holder.next");
    assert_eq!(fs::read_to_string(ready).unwrap(), "hanji-holder");
}

#[test]
fn an_old_version_that_comes_back_after_a_handover_is_told() {
    let mut world = attached_to("0.0.9");
    world.wait(6_000);
    assert_eq!(world.notice(), None);
    let handled = world.holder.count_of_the_messages;
    world.holder.close_with(Reason::HandedOver, handled);
    world.settle();
    assert_eq!(world.notice(), Some(OLD_VERSION_GOES_ON));
    assert_eq!(world.holder.count_of_the_handovers, 1);
}

#[test]
fn a_busy_holder_is_asked_again_without_a_notice() {
    let mut holder = HolderOfATest::with(tabs(1));
    holder.version = "0.0.9".to_owned();
    holder.answers_a_handover_with = Reason::Busy;
    let mut world = World::unattached(holder, "");
    world.put_the_program("hanji-holder");
    world.begin_the_holder();
    world.show_the_window();
    assert_eq!(world.holder.count_of_the_handovers, 1);
    world.wait(10_000);
    assert_eq!(world.holder.count_of_the_handovers, 2);
    assert_eq!(world.notice(), None);
}

#[test]
fn a_holder_of_the_same_or_a_newer_version_is_not_asked() {
    for version in [VERSION_OF_THE_APP, NEWER_THAN_THE_APP] {
        assert_eq!(attached_to(version).holder.count_of_the_handovers, 0);
    }
}

#[test]
fn a_window_without_a_holder_says_why() {
    for (program, text) in [(None, FILE_MISSING), (Some("hanji-holder"), NOT_STARTED)] {
        let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
        if let Some(name) = program {
            world.put_the_program(name);
        }
        world.show_the_window();
        world.wait(MILLISECONDS_OF_A_TRY);
        world.wait(1_000);
        assert_eq!(told_reason(&world).as_deref(), Some(text));
        assert_eq!(world.notice(), None);
    }
}

fn is_told_that_it_did_not_start_5_seconds_after(mut world: World, opened: Instant) {
    world.now = opened + Duration::from_millis(MILLISECONDS_OF_A_TRY - 1);
    world.settle();
    assert_eq!(told_reason(&world), None);
    world.wait(1);
    assert_eq!(told_reason(&world).as_deref(), Some(NOT_STARTED));
    assert_eq!(world.holder.count_of_the_attached, 0);
}

#[test]
fn a_holder_that_ends_as_it_starts_is_told_5_seconds_after_the_app_was_opened() {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.use_the_launchctl("sh \"${0%/*}/h/hanji-holder\"");
    fs::write(
        world.folder.join("programs/hanji-holder"),
        "echo ended > \"${0%/*}/ended\"\n",
    )
    .unwrap();
    let opened = world.now;
    world.show_the_window();
    world.wait_for_another_program(|world| world.folder.join("h/ended").exists());
    is_told_that_it_did_not_start_5_seconds_after(world, opened);
}

#[test]
fn a_holder_that_does_not_answer_is_told_5_seconds_after_the_app_was_opened() {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.put_the_program("hanji-holder");
    world.holder.answers_a_first_message = false;
    world.begin_the_holder();
    let opened = world.now;
    world.show_the_window();
    is_told_that_it_did_not_start_5_seconds_after(world, opened);
}

fn elements_told_last(world: &World) -> &[Element] {
    let told = world.orders.iter().rev().find_map(|order| {
        if let Order::ShowElements(elements) = order {
            Some(elements)
        } else {
            None
        }
    });
    told.unwrap()
}

fn text_and_button_of_the_try(world: &World) -> [(&str, &ElementKind); 2] {
    [NUMBER_OF_THE_REASON, NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN].map(|number| {
        let told = elements_told_last(world);
        let element = told.iter().find(|held| held.number == number).unwrap();
        assert!(element.area.x >= CORNER_OF_THE_TERMINALS.x);
        assert!(element.area.y >= CORNER_OF_THE_TERMINALS.y);
        (element.label.as_str(), &element.kind)
    })
}

#[test]
fn the_first_try_is_told_with_a_button_that_cannot_be_pressed() {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.put_the_program("hanji-holder");
    world.holder.answers_a_first_message = false;
    world.begin_the_holder();
    world.show_the_window();
    let first_try = [
        ("터미널과 연결하고 있어요", &ElementKind::Text),
        (TRY_AGAIN, &ElementKind::Text),
    ];
    assert_eq!(text_and_button_of_the_try(&world), first_try);
    world.wait(MILLISECONDS_OF_A_TRY - 1);
    world.tell(Told::Pressed(NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN));
    assert_eq!(text_and_button_of_the_try(&world), first_try);
    world.wait(1);
    world.wait(1_000);
    let failed = [
        (NOT_STARTED, &ElementKind::Text),
        (TRY_AGAIN, &ElementKind::Button),
    ];
    assert_eq!(text_and_button_of_the_try(&world), failed);
}

struct HolderWithTwoAgents {
    program: Child,
    agents: Vec<String>,
}

impl HolderWithTwoAgents {
    fn at(world: &World) -> Self {
        let socket = world.socket();
        let script = "sleep 600 & echo $!; sleep 600 & echo $!; exec nc -klU \"$0\"";
        let numbers = world.folder.join("agents");
        let program = Command::new("/bin/sh")
            .args(["-c", script])
            .arg(&socket)
            .stdout(File::create(&numbers).unwrap())
            .process_group(0)
            .spawn()
            .unwrap();
        let mut holder = Self {
            program,
            agents: Vec::new(),
        };
        for _ in 0..1_000 {
            if socket.exists() {
                break;
            }
            sleep(Duration::from_millis(10));
        }
        assert!(socket.exists());
        let told = fs::read_to_string(numbers).unwrap();
        holder.agents = told.lines().map(str::to_owned).collect();
        assert_eq!(holder.agents.len(), 2);
        holder
    }

    fn runs_with_its_agents(&mut self) -> bool {
        let holds = |agent: &String| {
            let told = Command::new("/bin/ps")
                .args(["-o", "ppid=", "-p", agent])
                .output()
                .unwrap();
            String::from_utf8(told.stdout).unwrap().trim() == self.program.id().to_string()
        };
        self.agents.iter().all(holds) && self.program.try_wait().unwrap().is_none()
    }
}

impl Drop for HolderWithTwoAgents {
    fn drop(&mut self) {
        let group = format!("-{}", self.program.id());
        Command::new("/bin/kill")
            .args(["-9", "--", &group])
            .status()
            .unwrap();
        self.program.wait().unwrap();
    }
}

#[test]
fn a_holder_that_does_not_answer_runs_on_with_its_agents_after_each_try() {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.put_the_program("hanji-holder");
    let mut holder = HolderWithTwoAgents::at(&world);
    world.show_the_window();
    for _ in 0..2 {
        world.wait(MILLISECONDS_OF_A_TRY - 1);
        let [_, (_, button)] = text_and_button_of_the_try(&world);
        assert_eq!(button, &ElementKind::Text);
        world.wait(1);
        world.wait(1_000);
        assert_eq!(told_reason(&world).as_deref(), Some(NOT_STARTED));
        let [_, (_, button)] = text_and_button_of_the_try(&world);
        assert_eq!(button, &ElementKind::Button);
        assert!(holder.runs_with_its_agents());
        world.tell(Told::Pressed(NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN));
    }
}

#[test]
fn the_app_attaches_within_5_seconds_to_the_holder_that_it_had_started() {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.use_the_launchctl("exit 0");
    let opened = world.now;
    world.show_the_window();
    world.wait_for_another_program(|world| !world.asked_of_launchctl().is_empty());
    world.begin_the_holder();
    world.wait_for_another_program(|world| world.shown_tab().is_some());
    assert!(world.now - opened < Duration::from_millis(MILLISECONDS_OF_A_TRY));
    assert_eq!(world.holder.count_of_the_attached, 1);
}

#[test]
fn the_app_tries_again_only_when_the_button_is_pressed() {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.show_the_window();
    world.wait(MILLISECONDS_OF_A_TRY);
    world.begin_the_holder();
    world.change_the_window(|window| window.is_active = false);
    world.change_the_window(|window| window.is_active = true);
    world.wait(10_000);
    assert_eq!(world.holder.count_of_the_attached, 0);
    world.tell(Told::Pressed(NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN));
    assert_eq!(world.shown_tab(), Some(1));
    assert_eq!(world.session.app.scene.terminals.len(), 1);
}

#[test]
fn a_try_that_ends_with_another_reason_shows_that_one() {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.show_the_window();
    world.wait(MILLISECONDS_OF_A_TRY);
    world.holder.turns_away_with = Some(Reason::TooManyViewers);
    world.begin_the_holder();
    world.tell(Told::Pressed(NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN));
    world.wait(1_000);
    assert_eq!(told_reason(&world).as_deref(), Some(TOO_MANY_VIEWERS));
}
