#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_configuration::pipe::frame::framed;
use hanji_configuration::pipe::order::{Act, FontOrder, OpeningOfTheWindow, Order};
use hanji_configuration::pipe::picture::Picture;
use hanji_configuration::pipe::shape::{Color, Point, Size};
use hanji_configuration::pipe::told::{Answer, Button, KeyPhase, Told, WindowState};
use hanji_window::both_windows::WindowOfHanji;
use hanji_window::extent::Extent;
use hanji_window::missing_app::PlacesOfTheReason;
use hanji_window::pixel::nearest_pixel_to;
use hanji_window::scale::scale_of;
use winsafe::{HWND, POINT, SetCursorPos};

use super::held_keys::alone_with_the_key;
use super::its_options::{
    PARTLY_UNDER_THE_QUICK_TERMINAL, assert_it_stays_shown_above, have_it_stay_without_the_keyboard,
};
use super::{
    A, BELOW_THE_QUICK_TERMINAL, CODE_OF_A, TIME_IN_WHICH_IT_WOULD_COME_OR_GO, assert_hidden,
    codes_of_the_pressed_keys, edges_of, main_window, press_the_key, show_by_the_key,
    shown_quick_terminal, strike,
};
use crate::buttons::click;
use crate::orders::{have_the_app_send, send};
use crate::other_program::{Got, OtherProgram};
use crate::stage::{Stage, told_to_the_app_in, wait_until};

const MOST_TIME_TO_THE_OTHER_END: Duration = Duration::from_secs(1);
const KIND_WITHOUT_A_MEANING: u8 = 200;
const GROUND: Color = Color {
    red: 200,
    green: 100,
    blue: 50,
    alpha: 255,
};

pub(super) struct ItsApp {
    pub(super) folder: PathBuf,
}

impl ItsApp {
    fn of(stage: &Stage) -> Self {
        Self {
            folder: stage.folder.join("quick"),
        }
    }

    pub(super) fn started_by_the_key(stage: &Stage) -> Self {
        let app = Self::of(stage);
        show_by_the_key(stage);
        assert!(wait_until(|| app.process().is_some()));
        app
    }

    fn process(&self) -> Option<String> {
        let process = fs::read_to_string(self.folder.join("process")).ok();
        process.filter(|process| !process.is_empty())
    }

    fn arguments(&self) -> String {
        fs::read_to_string(self.folder.join("arguments")).unwrap()
    }

    fn sends(&self, order: &Order) {
        have_the_app_send(&self.folder, &order.message().unwrap());
    }

    fn has_ended(&self) -> bool {
        self.folder.join("ended").exists()
    }

    pub(super) fn ends(&self, stage: &Stage) {
        fs::write(self.folder.join("end"), "").unwrap();
        assert_hidden(stage);
        assert_that_the_main_window_stays(stage);
        fs::remove_file(self.folder.join("end")).unwrap();
        fs::write(self.folder.join("orders"), "").unwrap();
    }

    pub(super) fn ends_and_another_starts(&self, stage: &Stage) {
        let process = self.process();
        self.ends(stage);
        press_the_key();
        assert!(wait_until(|| {
            self.process().is_some_and(|now| Some(now) != process)
        }));
        assert!(self.is_told_a_window(true));
    }

    pub(super) fn is_told(&self, awaited: impl Fn(&Told) -> bool) -> bool {
        wait_until(|| told_to_the_app_in(&self.folder).iter().any(&awaited))
    }

    fn last_state(&self) -> Option<WindowState> {
        let mut told = told_to_the_app_in(&self.folder).into_iter().rev();
        told.find_map(|told| {
            let Told::Window(state) = told else {
                return None;
            };
            Some(state)
        })
    }

    fn is_told_a_window(&self, is_in_use: bool) -> bool {
        wait_until(|| {
            self.last_state()
                .is_some_and(|state| [state.is_visible, state.is_active] == [is_in_use; 2])
        })
    }
}

fn assert_that_the_main_window_stays(stage: &Stage) {
    thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
    assert!(main_window(stage).IsWindowVisible());
    assert!(!stage.folder.join("ended").exists());
}

fn assert_that_no_app_comes_to((shown, stage): (&HWND, &Stage)) {
    thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
    assert_eq!(shown_quick_terminal(stage).as_ref(), Some(shown));
    assert_eq!(ItsApp::of(stage).process(), None);
}

fn assert_that_it_stays_shown_without_an_app(stage: &Stage) -> HWND {
    let shown = show_by_the_key(stage);
    assert_that_no_app_comes_to((&shown, stage));
    shown
}

fn click_the_button_in(shown: &HWND) {
    let room = shown.GetClientRect().unwrap();
    let scale = scale_of(
        u16::try_from(shown.GetDpiForWindow())
            .unwrap()
            .try_into()
            .unwrap(),
    );
    let picture = Extent {
        width: u16::try_from(room.right).unwrap(),
        height: u16::try_from(room.bottom).unwrap(),
    };
    let size = picture.in_points(scale);
    let places = PlacesOfTheReason::in_the_window(WindowOfHanji::QuickTerminal, size);
    let button = places.button.unwrap();
    let middle = Point {
        x: button.x + button.width / 2.0,
        y: button.y + button.height / 2.0,
    };
    let (x, y) = nearest_pixel_to(middle, scale);
    let place = shown.ClientToScreen(POINT { x, y }).unwrap();
    SetCursorPos(place.x, place.y).unwrap();
    click(Button::Left);
}

#[test]
fn the_first_press_starts_its_app_and_the_next_showing_goes_on_with_the_same() {
    alone_with_the_key("quick-app-starts", |stage| {
        assert!(!ItsApp::of(stage).folder.exists());

        let app = ItsApp::started_by_the_key(stage);
        assert_eq!(
            app.arguments(),
            "--folder a-folder-of-the-test --quick-terminal"
        );
        assert!(app.is_told_a_window(true));
        let process = app.process();

        press_the_key();
        assert_hidden(stage);
        assert!(app.is_told_a_window(false));

        show_by_the_key(stage);
        assert!(app.is_told_a_window(true));
        assert_eq!(app.process(), process);
    });
}

#[test]
fn a_struck_key_is_told_to_its_app_alone() {
    alone_with_the_key("quick-app-key", |stage| {
        let app = ItsApp::started_by_the_key(stage);
        assert!(app.is_told_a_window(true));
        strike(A);
        assert!(app.is_told(|told| {
            matches!(told, Told::Key(key) if key.phase == KeyPhase::Press && key.code == CODE_OF_A)
        }));
        assert!(!codes_of_the_pressed_keys(stage).contains(&CODE_OF_A));
    });
}

#[test]
fn the_pictures_of_its_app_are_drawn() {
    alone_with_the_key("quick-app-draws", |stage| {
        let app = ItsApp::started_by_the_key(stage);
        app.sends(&Order::UseFonts(FontOrder {
            number: 1,
            size: 14.0,
            families: Vec::new(),
        }));
        app.sends(&Order::Draw {
            number: 7,
            picture: Picture {
                size: Size {
                    width: 300.0,
                    height: 200.0,
                },
                base: GROUND,
                items: Vec::new(),
            },
        });
        let drawn = Told::Drawn(Answer {
            number: 7,
            is_done: true,
        });
        assert!(app.is_told(|told| *told == drawn));
    });
}

#[test]
fn an_order_of_its_app_to_close_the_window_hides_it_and_the_app_runs_on() {
    alone_with_the_key("quick-app-closes", |stage| {
        let app = ItsApp::started_by_the_key(stage);
        app.sends(&Order::Act(Act::CloseTheWindow));
        assert_hidden(stage);
        assert_that_the_main_window_stays(stage);
        assert!(!app.has_ended());
    });
}

#[test]
fn closed_without_the_keyboard_it_leaves_the_keyboard_where_it_is() {
    alone_with_the_key("quick-app-closes-without", |stage| {
        have_it_stay_without_the_keyboard(stage);
        let other = OtherProgram::in_front("beside", PARTLY_UNDER_THE_QUICK_TERMINAL);
        let before = OtherProgram::in_front("before", BELOW_THE_QUICK_TERMINAL);
        let app = ItsApp::started_by_the_key(stage);
        let shown = shown_quick_terminal(stage).unwrap();
        other.come_to_the_front();
        assert_it_stays_shown_above(&shown, (stage, &other));

        app.sends(&Order::Act(Act::CloseTheWindow));
        assert_hidden(stage);
        strike(A);
        assert_eq!(other.got_until('a'), [Got::Letter('a')]);
        assert!(!before.is_in_front());
    });
}

#[test]
fn an_order_of_its_app_to_show_or_hide_it_hides_it_as_a_press_does() {
    alone_with_the_key("quick-app-toggles", |stage| {
        let app = ItsApp::started_by_the_key(stage);
        app.sends(&Order::Act(Act::ShowOrHideTheQuickTerminal));
        assert_hidden(stage);
        assert_that_the_main_window_stays(stage);
        assert!(!app.has_ended());
    });
}

#[test]
fn an_order_of_its_app_to_minimise_the_window_does_nothing() {
    alone_with_the_key("quick-app-minimises", |stage| {
        let app = ItsApp::started_by_the_key(stage);
        app.sends(&Order::Act(Act::MinimiseTheWindow));
        thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
        let shown = shown_quick_terminal(stage);
        assert!(shown.is_some_and(|window| !window.IsIconic()));
    });
}

#[test]
fn a_maximised_start_leaves_it_in_its_place() {
    alone_with_the_key("quick-app-maximised", |stage| {
        let app = ItsApp::started_by_the_key(stage);
        let shown = shown_quick_terminal(stage).unwrap();
        let place = edges_of(&shown);
        app.sends(&Order::OpenTheWindow(OpeningOfTheWindow {
            fills_its_screen: true,
        }));
        thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
        assert_eq!(shown_quick_terminal(stage).as_ref(), Some(&shown));
        assert_eq!(edges_of(&shown), place);
    });
}

#[test]
fn the_end_of_its_app_hides_it_and_the_next_press_starts_another() {
    alone_with_the_key("quick-app-ends", |stage| {
        ItsApp::started_by_the_key(stage).ends_and_another_starts(stage);
    });
}

#[test]
fn a_message_of_its_app_that_is_not_understood_ends_that_app_alone() {
    alone_with_the_key("quick-app-misreads", |stage| {
        let app = ItsApp::started_by_the_key(stage);
        let message = framed(KIND_WITHOUT_A_MEANING, &[]).unwrap();
        have_the_app_send(&app.folder, &message);
        assert_hidden(stage);
        assert!(wait_until(|| app.has_ended()));
        assert_that_the_main_window_stays(stage);
    });
}

#[test]
fn the_end_of_hanji_ends_its_app_within_a_second() {
    alone_with_the_key("quick-app-of-an-ended-hanji", |stage| {
        let app = ItsApp::started_by_the_key(stage);
        send(stage, &Order::Act(Act::CloseTheWindow));
        assert!(wait_until(|| stage.folder.join("ended").exists()));
        let end = Instant::now();
        assert!(wait_until(|| app.has_ended()));
        assert!(end.elapsed() < MOST_TIME_TO_THE_OTHER_END);
    });
}

#[test]
fn it_stays_shown_while_the_app_is_missing_and_starts_it_once_it_is_there() {
    alone_with_the_key("quick-app-missing", |stage| {
        let app = stage.folder.join("programs").join("hanji-app.exe");
        let elsewhere = stage.folder.join("programs").join("put-away.exe");
        fs::rename(&app, &elsewhere).unwrap();
        assert_that_it_stays_shown_without_an_app(stage);

        fs::rename(&elsewhere, &app).unwrap();
        press_the_key();
        assert_hidden(stage);
        ItsApp::started_by_the_key(stage);
    });
}

#[test]
fn the_button_below_the_reason_starts_the_app_once_it_is_there() {
    alone_with_the_key("quick-app-again", |stage| {
        let app = stage.folder.join("programs").join("hanji-app.exe");
        let elsewhere = stage.folder.join("programs").join("put-away.exe");
        fs::rename(&app, &elsewhere).unwrap();
        let shown = assert_that_it_stays_shown_without_an_app(stage);
        click_the_button_in(&shown);
        assert_that_no_app_comes_to((&shown, stage));

        fs::rename(&elsewhere, &app).unwrap();
        click_the_button_in(&shown);
        let its_app = ItsApp::of(stage);
        assert!(wait_until(|| its_app.process().is_some()));
        assert!(its_app.is_told_a_window(true));
        assert_eq!(shown_quick_terminal(stage), Some(shown));
    });
}

#[test]
fn no_app_of_another_build_is_started() {
    alone_with_the_key("quick-app-of-another-build", |stage| {
        fs::write(stage.folder.join("another-build"), "").unwrap();
        assert_that_it_stays_shown_without_an_app(stage);
        assert_that_the_main_window_stays(stage);
    });
}

#[test]
fn both_apps_are_told_of_the_configuration_of_the_other_window() {
    alone_with_the_key("quick-app-configuration", |stage| {
        send(
            stage,
            &Order::TellTheOtherWindow(ConfigurationOfAWindow::IsTheDefault),
        );
        thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
        let app = ItsApp::started_by_the_key(stage);
        assert!(app.arguments().ends_with(" --default-configuration"));

        let of_the_files = ConfigurationOfAWindow::IsThatOfTheFiles;
        send(stage, &Order::TellTheOtherWindow(of_the_files));
        assert!(app.is_told(|told| *told == Told::OfTheOtherWindow(of_the_files)));

        let read_again = ConfigurationOfAWindow::ReadsTheFilesAgain;
        app.sends(&Order::TellTheOtherWindow(read_again));
        stage.last_told(|told| (told == Told::OfTheOtherWindow(read_again)).then_some(()));
    });
}
