#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::Duration;

use hanji_configuration::pipe::order::{Act, FontOrder, Order};
use hanji_configuration::pipe::picture::{Item, Picture};
use hanji_configuration::pipe::shape::{Area, Color, Size};
use hanji_configuration::pipe::told::{Answer, Told};
use winsafe::{POINT, SIZE};

use super::orders::send;
use super::stage::{ARGUMENTS, Stage, wait_until};
use super::windows_of_a_process::visible_windows_of;

const PLACE_OF_THE_PLACE_OF_THE_HEADER: usize = 0x3C;
const PLACE_OF_THE_SUBSYSTEM_IN_THE_HEADER: usize = 0x5C;
const SUBSYSTEM_OF_A_PROGRAM_WITHOUT_A_CONSOLE: u16 = 2;
const TIME_IN_WHICH_AN_APP_WOULD_START: Duration = Duration::from_secs(2);
const TIME_IN_WHICH_A_SHOWN_WINDOW_WOULD_BE_TOLD: Duration = Duration::from_secs(2);

const COLOR: Color = Color {
    red: 200,
    green: 100,
    blue: 50,
    alpha: 255,
};

fn picture(number: u32) -> Order {
    let size = Size {
        width: 300.0,
        height: 200.0,
    };
    Order::Draw {
        number,
        picture: Picture {
            size,
            base: COLOR,
            items: vec![Item::Fill {
                area: Area::at_the_origin(size),
                radius: 0.0,
                color: COLOR,
            }],
        },
    }
}

fn is_drawn(told: &Told, number: u32) -> Option<()> {
    let drawn = Told::Drawn(Answer {
        number,
        is_done: true,
    });
    (*told == drawn).then_some(())
}

#[test]
fn hanji_is_built_as_a_program_without_a_console() {
    let program = fs::read(env!("CARGO_BIN_EXE_hanji")).unwrap();
    let start = PLACE_OF_THE_PLACE_OF_THE_HEADER;
    let header = u32::from_le_bytes(program[start..start + 4].try_into().unwrap());
    let place = usize::try_from(header).unwrap() + PLACE_OF_THE_SUBSYSTEM_IN_THE_HEADER;
    let subsystem = u16::from_le_bytes(program[place..place + 2].try_into().unwrap());
    assert_eq!(subsystem, SUBSYSTEM_OF_A_PROGRAM_WITHOUT_A_CONSOLE);
}

#[test]
fn one_window_opens_and_the_app_beside_it_starts_with_its_arguments_and_no_window() {
    let stage = Stage::open("opens");
    stage.last_state(|state| state.is_visible && state.size.width > 0.0);
    let windows = visible_windows_of(stage.hanji.id());
    let titles: Vec<String> = windows
        .iter()
        .map(|window| window.GetWindowText().unwrap())
        .collect();
    assert_eq!(titles, ["hanji"]);
    let arguments = fs::read_to_string(stage.folder.join("arguments")).unwrap();
    assert_eq!(arguments, ARGUMENTS.join(" "));
    let app = fs::read_to_string(stage.folder.join("process")).unwrap();
    assert_eq!(visible_windows_of(app.parse().unwrap()).len(), 0);
}

#[test]
fn a_picture_is_drawn_and_its_number_is_told_also_after_a_message_that_is_passed_over() {
    let stage = Stage::open("draws");
    let fonts = Order::UseFonts(FontOrder {
        number: 4,
        size: 14.0,
        families: Vec::new(),
    });
    send(&stage, &fonts);
    let number_of_the_order = stage.last_told(|told| {
        let Told::Metrics(metrics) = told else {
            return None;
        };
        Some(metrics.number)
    });
    assert_eq!(number_of_the_order, 4);
    send(&stage, &picture(1));
    stage.last_told(|told| is_drawn(&told, 1));

    send(&stage, &Order::Announce("a".to_owned()));
    send(&stage, &picture(2));
    stage.last_told(|told| is_drawn(&told, 2));
}

#[test]
fn a_window_of_another_size_tells_its_new_room() {
    let stage = Stage::open("sizes");
    stage.last_state(|state| state.is_visible);
    let windows = visible_windows_of(stage.hanji.id());
    let window = windows.first().unwrap();
    let size = SIZE { cx: 640, cy: 480 };
    window.MoveWindow(POINT { x: 5, y: 5 }, size, true).unwrap();
    let room = window.GetClientRect().unwrap();
    let [width, height] =
        [room.right, room.bottom].map(|length| f32::from(u16::try_from(length).unwrap()));
    stage.last_state(|state| state.size == Size { width, height });
}

fn starts_it_minimised_and_waits_for_its_end(program: &Path) -> Command {
    let script = format!(
        "Start-Process -Wait -WindowStyle Minimized -FilePath '{}' -ArgumentList {}",
        program.display(),
        ARGUMENTS.join(",")
    );
    let mut command = Command::new("powershell");
    command.args(["-NoProfile", "-Command", &script]);
    command
}

#[test]
fn a_window_that_starts_minimised_is_told_as_not_shown_until_it_is_shown() {
    let mut stage = Stage::open_by(("starts-minimised", "programs"), |program| {
        starts_it_minimised_and_waits_for_its_end(program)
    });
    stage.last_state(|state| !state.is_visible);
    thread::sleep(TIME_IN_WHICH_A_SHOWN_WINDOW_WOULD_BE_TOLD);
    let is_shown = stage.last_state(|_| true).is_visible;
    send(&stage, &Order::Act(Act::ShowTheWindow));
    stage.last_state(|state| state.is_visible);
    send(&stage, &Order::End);
    stage.hanji.wait().unwrap();
    assert!(!is_shown);
}

#[test]
fn without_the_app_beside_it_the_window_stays_and_no_app_of_the_path_starts() {
    let mut stage = Stage::open_with_the_app_in("lacks-the-app", "elsewhere");
    let process = stage.hanji.id();
    assert!(wait_until(|| !visible_windows_of(process).is_empty()));
    thread::sleep(TIME_IN_WHICH_AN_APP_WOULD_START);
    assert!(!stage.folder.join("process").exists());
    assert_eq!(visible_windows_of(process).len(), 1);
    assert_eq!(stage.hanji.try_wait().unwrap(), None);
}
