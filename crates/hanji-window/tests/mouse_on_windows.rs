#![cfg(windows)]
#![cfg(test)]

#[path = "program_on_windows/buttons.rs"]
mod buttons;
#[path = "program_on_windows/front.rs"]
mod front;
#[path = "program_on_windows/message_of_a_scale.rs"]
mod message_of_a_scale;
#[path = "program_on_windows/mouse.rs"]
mod mouse;
#[path = "program_on_windows/orders.rs"]
mod orders;
#[path = "program_on_windows/shapes.rs"]
mod shapes;
#[path = "program_on_windows/stage.rs"]
mod stage;
#[path = "program_on_windows/told_scale.rs"]
mod told_scale;
#[path = "program_on_windows/turns_of_the_wheel.rs"]
mod turns_of_the_wheel;
#[path = "mouse_on_windows/under_each_shape.rs"]
mod under_each_shape;
#[path = "program_on_windows/windows_of_a_process.rs"]
mod windows_of_a_process;

use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use hanji_configuration::pipe::order::{Act, FontOrder, Order};
use hanji_configuration::pipe::shape::{Point, Size};
use hanji_configuration::pipe::told::{
    Button, Modifier, Modifiers, Mouse, MousePhase, Told, Wheel, WheelUnit,
};
use winsafe::{
    GetDoubleClickTime, HKEY, HwKbMouse, KEYBDINPUT, POINT, RegistryValue, SIZE, SendInput,
    SetDoubleClickTime, co,
};

use buttons::{click, press, release};
use front::{alone_at_the_keyboard, come_to_the_front};
use mouse::PictureOnTheScreen;
use orders::send;
use stage::{Stage, wait_until};
use told_scale::tell_a_scale_of_150_percent;
use turns_of_the_wheel::turn_the_wheel;

const CORNER: POINT = POINT { x: 200, y: 20 };
const CORNER_BESIDE_IT: POINT = POINT { x: 620, y: 20 };
const SIZE_OF_THE_WINDOW: SIZE = SIZE { cx: 400, cy: 400 };
const SIZE_OF_A_WINDOW_TO_DRAG: SIZE = SIZE { cx: 700, cy: 640 };
const PIXELS_INTO_THE_EDGE: i32 = 3;
const PLACE_ON_THE_TITLE: (i32, i32) = (250, -15);

const PLACE: (i32, i32) = (40, 50);
const POINT_OF_THE_PLACE: Point = Point { x: 40.0, y: 50.0 };
const PLACE_BEFORE_THE_WINDOW: (i32, i32) = (-100, 60);
const POINT_BEFORE_THE_WINDOW: Point = Point { x: -100.0, y: 60.0 };

const NOTCH: i32 = 120;
const A_SCREEN: u32 = u32::MAX;
const KEEPS_THEM_WITHOUT_A_MESSAGE: u32 = 1;
const KEEPS_THEM_AND_SENDS_A_MESSAGE: u32 = 3;
const TIME_IN_WHICH_A_MESSAGE_WOULD_COME: Duration = Duration::from_millis(500);
const MORE_THAN_A_DOUBLE_CLICK: Duration = Duration::from_millis(100);

struct HeldShift;

struct LinesOfTheComputer {
    lines: u32,
}

struct TimeOfADoubleClick {
    milliseconds: u32,
}

impl Drop for TimeOfADoubleClick {
    fn drop(&mut self) {
        SetDoubleClickTime(self.milliseconds).unwrap_or_else(drop);
    }
}

fn send_shift(flags: co::KEYEVENTF) {
    let input = HwKbMouse::Kb(KEYBDINPUT {
        wVk: co::VK::SHIFT,
        wScan: 0,
        dwFlags: flags,
        time: 0,
        dwExtraInfo: 0,
    });
    assert_eq!(SendInput(&[input]).unwrap(), 1);
}

impl HeldShift {
    fn from_now_on() -> Self {
        send_shift(co::KEYEVENTF::default());
        Self
    }
}

impl Drop for HeldShift {
    fn drop(&mut self) {
        send_shift(co::KEYEVENTF::KEYUP);
    }
}

fn set_the_lines_of_a_notch(lines: u32) {
    give_the_lines_of_a_notch(lines, KEEPS_THEM_AND_SENDS_A_MESSAGE);
}

fn give_the_lines_of_a_notch(lines: u32, way: u32) {
    let script = format!(
        "$user = Add-Type -PassThru -Name User -Namespace Tests -MemberDefinition \
         '[DllImport(\"user32.dll\")] public static extern bool SystemParametersInfo(\
         uint action, uint lines, IntPtr nothing, uint told);'; \
         $user::SystemParametersInfo(0x69, {lines}, [IntPtr]::Zero, {way})"
    );
    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .unwrap();
    let answer = String::from_utf8_lossy(&output.stdout);
    assert_eq!(answer.trim(), "True", "{output:?}");
}

impl LinesOfTheComputer {
    fn kept() -> Self {
        let value = HKEY::CURRENT_USER.RegGetValue(
            Some(r"Control Panel\Desktop"),
            Some("WheelScrollLines"),
            co::RRF::RT_REG_SZ,
        );
        let lines = match value {
            Ok(RegistryValue::Sz(lines)) => lines.trim_end_matches('\0').parse(),
            Ok(_) | Err(_) => Ok(3),
        };
        Self {
            lines: lines.unwrap_or(A_SCREEN),
        }
    }
}

impl Drop for LinesOfTheComputer {
    fn drop(&mut self) {
        set_the_lines_of_a_notch(self.lines);
    }
}

fn picture_of(stage: &Stage, corner: POINT) -> PictureOnTheScreen {
    let picture = PictureOnTheScreen::of_the_window_moved_to(stage, corner, SIZE_OF_THE_WINDOW);
    let room = picture.window.GetClientRect().unwrap();
    let height = f32::from(u16::try_from(room.bottom).unwrap());
    stage.last_state(|state| state.size.height.to_bits() == height.to_bits());
    picture
}

fn with_the_mouse(name: &str, test: impl FnOnce(&Stage, &PictureOnTheScreen)) {
    alone_at_the_keyboard(name, |stage| {
        let picture = picture_of(stage, CORNER);
        picture.point_at(PLACE_BEFORE_THE_WINDOW);
        picture.point_at(PLACE);
        test(stage, &picture);
    });
}

fn mouse_in(stage: &Stage) -> Vec<Mouse> {
    stage
        .told()
        .into_iter()
        .filter_map(|told| {
            if let Told::Mouse(mouse) = told {
                Some(mouse)
            } else {
                None
            }
        })
        .collect()
}

fn in_the_phase(stage: &Stage, phase: MousePhase) -> Vec<Mouse> {
    let mut mouse = mouse_in(stage);
    mouse.retain(|mouse| mouse.phase == phase);
    mouse
}

fn presses_and_releases(stage: &Stage, count: usize) -> Vec<Mouse> {
    let mut come = Vec::new();
    wait_until(|| {
        come = mouse_in(stage);
        come.retain(|mouse| ![MousePhase::Drag, MousePhase::Motion].contains(&mouse.phase));
        come.len() >= count
    });
    come
}

fn times_the_pointer_left(stage: &Stage) -> usize {
    let mut told = stage.told();
    told.retain(|told| *told == Told::ThePointerLeft);
    told.len()
}

fn is_told_in(stage: &Stage, (phase, point): (MousePhase, Point)) -> bool {
    wait_until(|| {
        in_the_phase(stage, phase)
            .iter()
            .any(|mouse| mouse.point == point)
    })
}

fn turned(stage: &Stage, by: i32) -> Wheel {
    let wheels = || {
        let mut all = Vec::new();
        for told in stage.told() {
            if let Told::Wheel(wheel) = told {
                all.push(wheel);
            }
        }
        all
    };
    let before = wheels().len();
    turn_the_wheel(by);
    assert!(wait_until(|| wheels().len() > before));
    wheels()[before]
}

fn lines_turned(stage: &Stage, by: i32) -> f32 {
    turned(stage, by).down
}

fn until_a_notch_is(stage: &Stage, lines: f32) {
    let is_so = || lines_turned(stage, NOTCH).to_bits() == lines.to_bits();
    assert!(wait_until(is_so), "a notch never was {lines} lines");
}

fn counts_of(stage: &Stage, play: impl FnOnce()) -> Vec<u8> {
    let apart = u64::from(GetDoubleClickTime());
    thread::sleep(Duration::from_millis(apart) + MORE_THAN_A_DOUBLE_CLICK);
    let before = in_the_phase(stage, MousePhase::Press).len();
    play();
    thread::sleep(TIME_IN_WHICH_A_MESSAGE_WOULD_COME);
    in_the_phase(stage, MousePhase::Press)
        .split_off(before)
        .iter()
        .map(|mouse| mouse.clicks)
        .collect()
}

#[test]
fn each_button_is_told_with_its_place_as_it_goes_down_and_comes_up() {
    with_the_mouse("buttons", |stage, _| {
        let buttons = [Button::Left, Button::Middle, Button::Right];
        buttons.into_iter().for_each(click);
        let come: Vec<(MousePhase, Button, Point)> = presses_and_releases(stage, 6)
            .iter()
            .map(|mouse| (mouse.phase, mouse.button, mouse.point))
            .collect();
        let expected = buttons.map(|button| {
            [MousePhase::Press, MousePhase::Release]
                .map(|phase| (phase, button, POINT_OF_THE_PLACE))
        });
        assert_eq!(come, expected.concat());
    });
}

#[test]
fn a_press_with_shift_held_holds_the_bit_of_shift() {
    with_the_mouse("shift", |stage, _| {
        let shift = HeldShift::from_now_on();
        click(Button::Left);
        let come = presses_and_releases(stage, 2);
        drop(shift);
        assert_eq!(come[0].modifiers, Modifiers::of(&[Modifier::Shift]));
    });
}

#[test]
fn a_drag_out_of_the_window_and_the_release_there_are_told() {
    with_the_mouse("drags", |stage, picture| {
        press(Button::Left);
        presses_and_releases(stage, 1);
        picture.point_at(PLACE_BEFORE_THE_WINDOW);
        let is_dragged = is_told_in(stage, (MousePhase::Drag, POINT_BEFORE_THE_WINDOW));
        release(Button::Left);
        assert!(is_dragged);
        let come = presses_and_releases(stage, 2);
        assert_eq!(
            (come[1].phase, come[1].button, come[1].point),
            (MousePhase::Release, Button::Left, POINT_BEFORE_THE_WINDOW)
        );
    });
}

#[test]
fn a_window_that_is_minimised_under_a_held_button_lets_the_button_go() {
    with_the_mouse("minimised-under-a-button", |stage, _| {
        press(Button::Left);
        let is_pressed = is_told_in(stage, (MousePhase::Press, POINT_OF_THE_PLACE));
        send(stage, &Order::Act(Act::MinimiseTheWindow));
        let is_let_go = is_told_in(stage, (MousePhase::Release, POINT_OF_THE_PLACE));
        release(Button::Left);
        assert!(is_pressed && is_let_go);
        stage.last_state(|state| !state.is_visible && !state.is_active);
        send(stage, &Order::Act(Act::ShowTheWindow));
        let is_back = || {
            let state = stage.last_state(|_| true);
            state.is_visible && state.is_active
        };
        assert!(wait_until(is_back));
    });
}

#[test]
fn a_time_of_a_double_click_that_no_message_told_reaches_the_app() {
    alone_at_the_keyboard("time-of-a-double-click", |stage| {
        let kept = TimeOfADoubleClick {
            milliseconds: GetDoubleClickTime(),
        };
        let is_told_within_a_second = |more: u32| {
            let another = kept.milliseconds + more;
            let start = Instant::now();
            SetDoubleClickTime(another).unwrap();
            stage.last_state(|state| state.milliseconds_of_a_double_click == another);
            start.elapsed() < Duration::from_secs(1)
        };
        assert!((1..=5).any(is_told_within_a_second));
    });
}

#[test]
fn the_lines_of_a_notch_that_no_message_told_are_used() {
    with_the_mouse("notch-without-a-message", |stage, _| {
        let kept = LinesOfTheComputer::kept();
        give_the_lines_of_a_notch(7, KEEPS_THEM_WITHOUT_A_MESSAGE);
        until_a_notch_is(stage, 7.0);
        drop(kept);
    });
}

#[test]
fn the_press_that_makes_the_window_active_is_told_apart_and_the_next_one_is_a_press() {
    with_the_mouse("activates", |stage, picture| {
        let other = Stage::open("active-beside");
        picture_of(&other, CORNER_BESIDE_IT);
        come_to_the_front(&other);
        let is_active = || stage.last_state(|_| true).is_active;
        assert!(wait_until(|| !is_active()));

        picture.point_at(PLACE);
        click(Button::Left);
        presses_and_releases(stage, 2);
        assert!(wait_until(is_active));
        click(Button::Left);
        let phases: Vec<MousePhase> = presses_and_releases(stage, 4)
            .iter()
            .map(|mouse| mouse.phase)
            .collect();
        assert_eq!(
            phases,
            [
                MousePhase::PressThatActivates,
                MousePhase::Release,
                MousePhase::Press,
                MousePhase::Release,
            ]
        );
    });
}

#[test]
fn a_move_is_told_while_the_window_is_active_and_not_while_another_one_is() {
    with_the_mouse("moves", |stage, picture| {
        assert!(is_told_in(stage, (MousePhase::Motion, POINT_OF_THE_PLACE)));

        let other = Stage::open("active-instead");
        picture_of(&other, CORNER_BESIDE_IT);
        come_to_the_front(&other);
        assert!(wait_until(|| !stage.last_state(|_| true).is_active));
        let before = in_the_phase(stage, MousePhase::Motion).len();
        picture.point_at((PLACE.0 + 60, PLACE.1 + 60));
        thread::sleep(TIME_IN_WHICH_A_MESSAGE_WOULD_COME);
        assert_eq!(in_the_phase(stage, MousePhase::Motion).len(), before);
    });
}

#[test]
fn the_pointer_that_leaves_the_window_is_told_once() {
    with_the_mouse("leaves", |stage, picture| {
        assert!(is_told_in(stage, (MousePhase::Motion, POINT_OF_THE_PLACE)));
        let before = times_the_pointer_left(stage);
        picture.point_at(PLACE_BEFORE_THE_WINDOW);
        assert!(wait_until(|| times_the_pointer_left(stage) > before));
        thread::sleep(TIME_IN_WHICH_A_MESSAGE_WOULD_COME);
        assert_eq!(times_the_pointer_left(stage), before + 1);
    });
}

#[test]
fn the_place_of_a_press_at_150_percent_is_told_in_points() {
    with_the_mouse("scaled", |stage, _| {
        tell_a_scale_of_150_percent(stage);
        let picture = PictureOnTheScreen::of_the_window(stage);
        picture.point_at((PLACE.0 * 3 / 2, PLACE.1 * 3 / 2));
        click(Button::Left);
        let points: Vec<Point> = presses_and_releases(stage, 2)
            .iter()
            .map(|mouse| mouse.point)
            .collect();
        assert_eq!(points, [POINT_OF_THE_PLACE; 2]);
    });
}

fn width_and_height(picture: &PictureOnTheScreen) -> (i32, i32) {
    let room = picture.window.GetClientRect().unwrap();
    (room.right, room.bottom)
}

fn size_in_points((width, height): (i32, i32)) -> Size {
    let [width, height] = [width, height].map(|length| f32::from(u16::try_from(length).unwrap()));
    Size { width, height }
}

fn size_after_a_drag(name: &str, drag: impl Fn((i32, i32)) -> [(i32, i32); 2]) -> [(i32, i32); 2] {
    let mut sizes = [(0, 0); 2];
    alone_at_the_keyboard(name, |stage| {
        let size = SIZE_OF_A_WINDOW_TO_DRAG;
        let picture = PictureOnTheScreen::of_the_window_moved_to(stage, CORNER, size);
        let before = width_and_height(&picture);
        let [start, end] = drag(before);
        picture.point_at(start);
        press(Button::Left);
        for place in [(start.0 - PIXELS_INTO_THE_EDGE, start.1), end] {
            thread::sleep(TIME_IN_WHICH_A_MESSAGE_WOULD_COME);
            picture.point_at(place);
        }
        let is_told_as_dragged = wait_until(|| stage.last_state(|_| true).is_moving);
        thread::sleep(TIME_IN_WHICH_A_MESSAGE_WOULD_COME);
        release(Button::Left);
        assert!(is_told_as_dragged);
        assert!(wait_until(|| !stage.last_state(|_| true).is_moving));
        let after = width_and_height(&picture);
        let is_told = || stage.last_state(|_| true).size == size_in_points(after);
        assert!(wait_until(is_told));
        sizes = [before, after];
    });
    sizes
}

#[test]
fn a_window_that_is_moved_by_its_title_is_told_as_dragged_until_the_button_goes_up() {
    alone_at_the_keyboard("moved-by-its-title", |stage| {
        let size = SIZE_OF_A_WINDOW_TO_DRAG;
        let picture = PictureOnTheScreen::of_the_window_moved_to(stage, CORNER, size);
        let is_dragged = || stage.last_state(|_| true).is_moving;
        let (x, y) = PLACE_ON_THE_TITLE;
        picture.point_at((x, y));
        press(Button::Left);
        for moved_by in [10, 40] {
            thread::sleep(TIME_IN_WHICH_A_MESSAGE_WOULD_COME);
            picture.point_at((x + moved_by, y));
        }
        let is_told = wait_until(is_dragged);
        release(Button::Left);
        assert!(is_told);
        assert!(wait_until(|| !is_dragged()));
    });
}

#[test]
fn a_window_that_is_dragged_to_300_by_200_takes_480_by_320_when_the_drag_ends() {
    let edge = PIXELS_INTO_THE_EDGE;
    let corner =
        |(width, height): (i32, i32)| [(width + edge, height + edge), (300 + edge, 200 + edge)];
    let [_, after] = size_after_a_drag("too-small", corner);
    assert_eq!(after, (480, 320));
}

#[test]
fn a_window_that_is_dragged_too_narrow_alone_keeps_its_height() {
    let edge = PIXELS_INTO_THE_EDGE;
    let right_edge =
        |(width, height): (i32, i32)| [(width + edge, height / 2), (300 + edge, height / 2)];
    let [before, after] = size_after_a_drag("too-narrow", right_edge);
    assert_eq!(after, (480, before.1));
}

#[test]
fn presses_are_counted_by_their_button_their_place_and_their_time() {
    with_the_mouse("counts", |stage, picture| {
        let four_times = || [Button::Left; 4].into_iter().for_each(click);
        assert_eq!(counts_of(stage, four_times), [1, 2, 3, 1]);

        let a_pixel_beside = || {
            click(Button::Left);
            picture.point_at((PLACE.0 + 1, PLACE.1));
            click(Button::Left);
        };
        assert_eq!(counts_of(stage, a_pixel_beside), [1, 2]);

        let on_another_row = || {
            click(Button::Left);
            picture.point_at((PLACE.0, PLACE.1 + 60));
            click(Button::Left);
        };
        assert_eq!(counts_of(stage, on_another_row), [1, 1]);

        let with_another_button = || [Button::Left, Button::Right].into_iter().for_each(click);
        assert_eq!(counts_of(stage, with_another_button), [1, 1]);
    });
}

#[test]
fn two_presses_apart_in_time_count_one_each_and_their_times_are_as_far_apart() {
    with_the_mouse("times", |stage, _| {
        let longest = u64::from(GetDoubleClickTime());
        click(Button::Left);
        thread::sleep(Duration::from_millis(longest) + MORE_THAN_A_DOUBLE_CLICK);
        click(Button::Left);
        presses_and_releases(stage, 4);
        let presses = in_the_phase(stage, MousePhase::Press);
        assert_eq!([presses[0].clicks, presses[1].clicks], [1, 1]);
        assert!(presses[1].milliseconds - presses[0].milliseconds > longest);
    });
}

#[test]
fn a_turn_of_the_wheel_is_told_in_the_lines_that_windows_scrolls() {
    with_the_mouse("turns", |stage, _| {
        let kept = LinesOfTheComputer::kept();
        set_the_lines_of_a_notch(5);
        until_a_notch_is(stage, 5.0);
        assert_eq!(lines_turned(stage, -NOTCH), -5.0);

        set_the_lines_of_a_notch(3);
        until_a_notch_is(stage, 3.0);
        assert_eq!(lines_turned(stage, 3 * NOTCH), 9.0);
        let halves = [(); 2].map(|()| lines_turned(stage, NOTCH / 2));
        assert_eq!(halves, [1.5, 1.5]);

        let shift = HeldShift::from_now_on();
        let with_shift = turned(stage, NOTCH);
        drop(shift);
        let expected = Wheel {
            point: POINT_OF_THE_PLACE,
            modifiers: Modifiers::of(&[Modifier::Shift]),
            right: 0.0,
            down: 3.0,
            unit: WheelUnit::Lines,
        };
        assert_eq!(with_shift, expected);
        drop(kept);
    });
}

#[test]
fn a_notch_that_scrolls_a_screen_is_told_as_the_rows_that_fit_the_picture() {
    with_the_mouse("screens", |stage, _| {
        let fonts = Order::UseFonts(FontOrder {
            number: 1,
            size: 14.0,
            families: Vec::new(),
        });
        orders::send(stage, &fonts);
        let row = stage.last_told(|told| {
            let Told::Metrics(metrics) = told else {
                return None;
            };
            Some(metrics.cell.height)
        });
        let rows = (stage.last_state(|_| true).size.height / row).floor();
        let kept = LinesOfTheComputer::kept();
        set_the_lines_of_a_notch(A_SCREEN);
        until_a_notch_is(stage, rows);
        drop(kept);
    });
}
