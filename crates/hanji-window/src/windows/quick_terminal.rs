use std::fmt;
use std::path::PathBuf;
use std::process;
use std::sync::mpsc::{self, Receiver, Sender};

use hanji_configuration::description::POINTS_WITHOUT_A_SETTING;
use hanji_configuration::pipe::order::{FontOrder, KeyFromEveryApp};
use hanji_configuration::pipe::told::KeysNotTaken;
use hanji_configuration::quick_terminal::{PlaceAtAnEdge, QuickTerminalOptions};
use windows_core::Error;
use windows_window::Window;
use winsafe::{DwmAttr, EnumWindows, HWND, co};

use super::app_program::{AppProgram, Came, look_for_the_app_of_this_build};
use super::canvas::Compositing;
use super::chooser::Chooser;
use super::desk::{self, Desk, Leaving, WindowToServe};
use super::faces::Faces;
use super::hot_key::{HotKeysOf, layout_now};
use super::keyboard::held_now;
use super::placing::{
    self, Display, display_in_use, dots_now, has_a_display, picture_now, stand_on_top,
};
use super::text_services::TextServices;
use crate::both_windows::{OtherWindow, WindowOfHanji, arguments_of_the_quick_terminal};
use crate::bounds::Bounds;
use crate::cell::Cell;
use crate::happening::{self, Message};
use crate::missing_app::MissingApp;
use crate::quick_terminal::asked::Asked;
use crate::quick_terminal::happening::{Happening, TIMER_OF_A_PRESS_THAT_WAITS};
use crate::quick_terminal::keys::KeysToHold;
use crate::quick_terminal::place::bounds_of;
use crate::quick_terminal::presses::{Order, Presses, Stage};
use crate::quick_terminal::waiting::PressesAfterTheKeysBefore;
use crate::said::Said;
use crate::scale::scale_of;
use crate::typing::Held;

const TITLE: &str = "빠른 터미널";
const TIMER: usize = 1;
const MILLISECONDS_BETWEEN_TWO_TICKS: u32 = 500;
const TIMER_OF_WHAT_WAITS: usize = 2;
const MILLISECONDS_TO_WHAT_WAITS: u32 = 1;
const LONGEST_WAIT_OF_A_PRESS_IN_MILLISECONDS: u32 = 200;

#[derive(Debug)]
pub enum Failure {
    NoWindow(Error),
    NotFound,
    NoFamily,
    NoCall(co::ERROR),
    NotPlaced(placing::Failure),
    NotDrawn(Error),
    Desk(desk::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoWindow(cause) => {
                write!(formatter, "the quick terminal got no window: {cause}")
            }
            Self::NotFound => {
                formatter.write_str("the quick terminal was not found after it was made")
            }
            Self::NoFamily => formatter.write_str("this computer has no font for the terminal"),
            Self::NoCall(cause) => write!(formatter, "Windows refused a call: {cause}"),
            Self::NotPlaced(cause) => {
                write!(formatter, "the quick terminal was not placed: {cause}")
            }
            Self::NotDrawn(cause) => {
                write!(formatter, "the quick terminal was not drawn: {cause}")
            }
            Self::Desk(cause) => write!(formatter, "the quick terminal failed: {cause}"),
        }
    }
}

impl From<co::ERROR> for Failure {
    fn from(cause: co::ERROR) -> Self {
        Self::NoCall(cause)
    }
}

impl From<placing::Failure> for Failure {
    fn from(cause: placing::Failure) -> Self {
        Self::NotPlaced(cause)
    }
}

impl From<desk::Failure> for Failure {
    fn from(cause: desk::Failure) -> Self {
        Self::Desk(cause)
    }
}

pub struct Surroundings {
    pub program_of_the_app: PathBuf,
    pub arguments_of_hanji: Vec<String>,
    pub main_window: HWND,
    pub to_the_main_app: Option<Sender<Vec<u8>>>,
    pub choosers: Sender<Option<Chooser>>,
    pub to_the_quick_terminal: Sender<Asked>,
}

pub struct Opened {
    window: HWND,
    asked: Sender<Asked>,
    _open: Window,
}

struct QuickTerminal {
    window: HWND,
    asked: Receiver<Asked>,
    keys: KeysToHold,
    desk: Desk,
    surroundings: Surroundings,
    faces: Faces,
    cell: Option<Cell>,
    options: QuickTerminalOptions,
    place: PlaceAtAnEdge,
    presses: Presses,
    waiting_presses: PressesAfterTheKeysBefore,
    window_of_before: Option<HWND>,
    display: Option<Display>,
}

pub fn open_hidden(
    options: QuickTerminalOptions,
    (surroundings, other): (Surroundings, OtherWindow),
    compositing: &Compositing,
) -> Result<Opened, Failure> {
    let own_title = format!("{TITLE} {}", process::id());
    let (hand_over, handed_over) = mpsc::channel();
    let mut quick_terminal: Option<QuickTerminal> = None;
    let window = Window::new(&own_title)
        .style(co::WS::POPUP.raw())
        .ex_style((co::WS_EX::TOPMOST | co::WS_EX::TOOLWINDOW).raw())
        .no_redirection_bitmap()
        .visible(false)
        .quit_on_close(false)
        .on_message(move |_, number, first, second| {
            let message = Message {
                number,
                first,
                second,
            };
            quick_terminal = quick_terminal
                .take()
                .or_else(|| handed_over.try_recv().ok());
            if let Some(quick_terminal) = &mut quick_terminal {
                quick_terminal.take(message);
            }
            is_kept_from_windows(message).then_some(0)
        })
        .create()
        .map_err(Failure::NoWindow)?;
    let own = titled(&own_title)?;
    let of_the_desk = titled(&own_title)?;
    let of_the_text_services = titled(&own_title)?;
    let of_the_asking = titled(&own_title)?;
    own.SetWindowText(TITLE)?;
    let (ask, asked) = mpsc::channel();
    let served = WindowToServe {
        window: of_the_desk,
        dots_of_an_inch: dots_now(&own)?,
        canvas: compositing
            .canvas_over(&window)
            .map_err(Failure::NotDrawn)?,
        own: WindowOfHanji::QuickTerminal,
        other,
        to_the_quick_terminal: surroundings.to_the_quick_terminal.clone(),
    };
    hand_over
        .send(QuickTerminal {
            window: own,
            asked,
            keys: KeysToHold::default(),
            desk: Desk::of(served)
                .with_the_text_services(TextServices::over(of_the_text_services).ok()),
            surroundings,
            faces: faces_without_a_setting().ok_or(Failure::NoFamily)?,
            cell: None,
            options,
            place: options.place,
            presses: Presses::default(),
            waiting_presses: PressesAfterTheKeysBefore::default(),
            window_of_before: None,
            display: None,
        })
        .unwrap_or_else(drop);
    Ok(Opened {
        window: of_the_asking,
        asked: ask,
        _open: window,
    })
}

pub fn tell_the_keys_not_taken(keys: KeysNotTaken, app: Option<&Sender<Vec<u8>>>) {
    if let Some(app) = app
        && let Ok(message) = Said::TheKeysNotTaken(keys).message()
    {
        app.send(message).unwrap_or_else(drop);
    }
}

impl Opened {
    pub fn ask(&self, asked: Asked) {
        self.asked.send(asked).unwrap_or_else(drop);
        self.window
            .SetTimer(TIMER_OF_WHAT_WAITS, MILLISECONDS_TO_WHAT_WAITS, None)
            .map_or_default(drop);
    }
}

fn titled(title: &str) -> Result<HWND, Failure> {
    HWND::FindWindow(None, Some(title))?.ok_or(Failure::NotFound)
}

fn is_kept_from_windows(message: Message) -> bool {
    let is_done_by_the_desk = message.happening().is_some_and(|happening| {
        matches!(
            happening,
            happening::Happening::Paint
                | happening::Happening::TheScaleChanged { .. }
                | happening::Happening::ChosenInTheMenus(_)
        )
    });
    is_done_by_the_desk
        || message.is_kept_from_the_menu_of_windows()
        || Happening::told_by(message).is_some_and(Happening::is_kept_from_windows)
}

fn window_behind(own: &HWND) -> Option<HWND> {
    let mut behind = None;
    EnumWindows(|window| {
        if behind.is_none() && window != *own && takes_the_keyboard(&window) {
            behind = Some(window);
        }
        true
    })
    .ok()?;
    behind
}

fn is_cloaked(window: &HWND) -> Option<bool> {
    if let Ok(DwmAttr::Cloaked(by)) = window.DwmGetWindowAttribute(co::DWMWA::CLOAKED) {
        Some(by.raw() != 0)
    } else {
        None
    }
}

fn is_on_another_desktop(window: &HWND) -> bool {
    window.IsWindowVisible() && is_cloaked(window) == Some(true)
}

fn takes_the_keyboard(window: &HWND) -> bool {
    let is_in_view = is_cloaked(window) == Some(false);
    let is_of_the_system =
        [co::WS_EX::TOOLWINDOW, co::WS_EX::NOACTIVATE].map(|style| window.style_ex().has(style));
    window.IsWindowVisible()
        && window.IsWindowEnabled()
        && !window.IsIconic()
        && is_in_view
        && is_of_the_system == [false; 2]
}

fn faces_without_a_setting() -> Option<Faces> {
    let order = FontOrder {
        number: 0,
        size: POINTS_WITHOUT_A_SETTING,
        families: Vec::new(),
    };
    Faces::of(&order, 1.0)
}

fn have_painted(window: &HWND) {
    window.InvalidateRect(None, false).unwrap_or_else(drop);
}

impl QuickTerminal {
    fn take(&mut self, message: Message) {
        if self.answer_to_all_of(message).is_err() {
            self.forget_the_app();
            self.leave().unwrap_or_else(drop);
        }
    }

    fn answer_to_all_of(&mut self, message: Message) -> Result<(), Failure> {
        self.notice_the_keys_before_the_press();
        if let Some(happening) = Happening::told_by(message) {
            self.answer_to(happening)?;
        }
        if let Some(happening) = message.happening() {
            self.have_the_desk_take(happening)?;
        }
        Ok(())
    }

    fn answer_to(&mut self, happening: Happening) -> Result<(), Failure> {
        match happening {
            Happening::TheKeyWasPressed { held } => {
                self.follow_the_keyboard()?;
                if self.presses.stage() != Stage::WithTheKeyboard {
                    return self.press();
                }
                self.waiting_presses.add(held);
                self.window.SetTimer(
                    TIMER_OF_A_PRESS_THAT_WAITS,
                    LONGEST_WAIT_OF_A_PRESS_IN_MILLISECONDS,
                    None,
                )?;
                self.notice_the_keys_before_the_press();
                Ok(())
            }
            Happening::ThePressHasWaitedLongEnough => {
                self.follow_the_keyboard()?;
                let presses = self.waiting_presses.take_all();
                self.press_as_often_as(presses)
            }
            Happening::TheCloseWasAsked => {
                self.follow_the_keyboard()?;
                self.leave()
            }
            Happening::AClickWillActivateIt => {
                self.note_the_window_in_front();
                Ok(())
            }
            Happening::TheKeyboardMoved => {
                self.ask_for_a_paint();
                Ok(())
            }
            Happening::TheDisplaysChanged => {
                self.follow_the_keyboard()?;
                self.leave_with_its_display()
            }
            Happening::Tick => {
                self.do_what_was_asked()?;
                self.follow_the_layout();
                Ok(())
            }
            Happening::Paint => {
                self.follow_the_keyboard()?;
                let presses = self.waiting_presses.take_those_that_may_go();
                self.press_as_often_as(presses)
            }
        }
    }

    fn do_what_was_asked(&mut self) -> Result<(), Failure> {
        self.window
            .KillTimer(TIMER_OF_WHAT_WAITS)
            .unwrap_or_else(drop);
        while let Ok(asked) = self.asked.try_recv() {
            match asked {
                Asked::UseTheOptions(options) => self.options = options,
                Asked::HoldTheKeys(keys) => self.hold(keys)?,
                Asked::AskWindowsAgain => {
                    let not_taken = self.keys.ask(&mut HotKeysOf(&self.window));
                    self.tell_the_main_app(not_taken);
                }
                Asked::ShowOrHide => self.answer_to(Happening::TheKeyWasPressed {
                    held: Held::default(),
                })?,
            }
        }
        Ok(())
    }

    fn hold(&mut self, keys: Vec<KeyFromEveryApp>) -> Result<(), Failure> {
        let mut windows = HotKeysOf(&self.window);
        let not_taken = self.keys.hold(keys, (&layout_now(), &mut windows));
        self.tell_the_main_app(not_taken);
        if self.keys.hang_on_the_layout() {
            self.window
                .SetTimer(TIMER, MILLISECONDS_BETWEEN_TWO_TICKS, None)?;
        }
        Ok(())
    }

    fn follow_the_layout(&mut self) {
        if !self.keys.hang_on_the_layout() {
            return;
        }
        let mut windows = HotKeysOf(&self.window);
        if let Some(not_taken) = self.keys.follow((&layout_now(), &mut windows)) {
            self.tell_the_main_app(not_taken);
        }
    }

    fn tell_the_main_app(&self, not_taken: KeysNotTaken) {
        tell_the_keys_not_taken(not_taken, self.surroundings.to_the_main_app.as_ref());
    }

    fn have_the_desk_take(&mut self, happening: happening::Happening) -> Result<(), Failure> {
        let is_asked_to_try_again = self.desk.is_asked_to_try_again_by(happening);
        self.desk.take(happening)?;
        if is_asked_to_try_again {
            self.start_the_app_where_none_runs()?;
        }
        self.stand_by_the_cell_of_the_app()?;
        match self.desk.take_the_leaving() {
            None => Ok(()),
            Some(Leaving::TheCloseWasAsked) => self.leave(),
            Some(Leaving::TheAppEnded) => {
                self.forget_the_app();
                self.leave()
            }
        }
    }

    fn press(&mut self) -> Result<(), Failure> {
        if self.presses.stage() == Stage::Hidden {
            self.have_the_desk_take(happening::Happening::Tick)?;
        }
        let order = self.presses.press();
        self.carry_out(Some(order))?;
        self.follow_the_keyboard()
    }

    fn notice_the_keys_before_the_press(&mut self) {
        if self.waiting_presses.come_with(held_now()) {
            self.ask_for_a_paint();
        }
    }

    fn press_as_often_as(&mut self, presses: u32) -> Result<(), Failure> {
        if presses > 0 {
            self.window
                .KillTimer(TIMER_OF_A_PRESS_THAT_WAITS)
                .unwrap_or_else(drop);
        }
        if self.presses.stage() == Stage::WithTheKeyboard {
            for _ in 0..presses {
                self.press()?;
            }
        }
        Ok(())
    }

    fn follow_the_keyboard(&mut self) -> Result<(), Failure> {
        if HWND::GetForegroundWindow().as_ref() == Some(&self.window) {
            self.presses.the_keyboard_came();
            return Ok(());
        }
        let hides_without_it = self.options.hides_without_the_keyboard;
        let order = self.presses.the_keyboard_went(hides_without_it);
        self.carry_out(order)
    }

    fn leave(&mut self) -> Result<(), Failure> {
        let order = self.presses.leave();
        self.carry_out(order)
    }

    fn leave_with_its_display(&mut self) -> Result<(), Failure> {
        match &self.display {
            Some(display) if !has_a_display(&display.name)? => self.leave(),
            Some(_) | None => Ok(()),
        }
    }

    fn carry_out(&mut self, order: Option<Order>) -> Result<(), Failure> {
        match order {
            None => Ok(()),
            Some(Order::Show) => {
                self.place = self.options.place;
                self.come_to_the_front()?;
                self.start_the_app_where_none_runs()
            }
            Some(Order::AskForTheKeyboard) => self.come_to_the_front(),
            Some(Order::Hide) => self.hide(),
            Some(Order::HideAndGiveTheKeyboardBack) => {
                self.give_the_keyboard_back();
                self.hide()
            }
        }
    }

    fn come_to_the_front(&mut self) -> Result<(), Failure> {
        self.note_the_window_in_front();
        if is_on_another_desktop(&self.window) {
            self.window.ShowWindow(co::SW::HIDE);
        }
        let display = display_in_use()?;
        self.stand_in(display.room)?;
        self.display = Some(display);
        self.draw_what_it_showed()?;
        self.window.ShowWindow(co::SW::SHOWNA);
        let has_the_keyboard = self.window.SetForegroundWindow();
        self.ask_for_a_paint();
        have_painted(&self.surroundings.main_window);
        if has_the_keyboard {
            return Ok(());
        }
        let order = self.presses.the_keyboard_was_refused();
        self.carry_out(order)
    }

    fn start_the_app_where_none_runs(&mut self) -> Result<(), Failure> {
        if self.desk.missing_app().is_none() {
            return Ok(());
        }
        let (send, came) = mpsc::channel();
        let app = self.new_app(send);
        self.begin_with(app, came);
        self.window
            .SetTimer(TIMER, MILLISECONDS_BETWEEN_TWO_TICKS, None)?;
        self.ask_for_a_paint();
        Ok(())
    }

    fn new_app(&self, send: Sender<Came>) -> Result<AppProgram, MissingApp> {
        let program = &self.surroundings.program_of_the_app;
        look_for_the_app_of_this_build(program)?;
        let arguments = arguments_of_the_quick_terminal(
            &self.surroundings.arguments_of_hanji,
            self.desk.is_the_default_in_force(),
        );
        let of_the_reader = self.window.GetAncestor(co::GA::ROOT);
        let wake = move || {
            if let Some(window) = &of_the_reader {
                have_painted(window);
            }
        };
        AppProgram::start((program, &arguments), send, wake)
            .ok()
            .map(|(app, _)| app)
            .ok_or(MissingApp::HasNoFile)
    }

    fn begin_with(&mut self, app: Result<AppProgram, MissingApp>, came: Receiver<Came>) {
        let of_the_chooser = self.window.GetAncestor(co::GA::ROOT);
        let chooser = self.desk.begin_with((app, came), of_the_chooser);
        self.surroundings
            .choosers
            .send(chooser)
            .unwrap_or_else(drop);
    }

    fn forget_the_app(&mut self) {
        self.begin_with(Err(MissingApp::WasNotStartedYet), mpsc::channel().1);
    }

    fn note_the_window_in_front(&mut self) {
        let in_front = HWND::GetForegroundWindow();
        if in_front.as_ref() != Some(&self.window) {
            self.window_of_before = in_front;
        }
    }

    fn give_the_keyboard_back(&mut self) {
        let before = self.window_of_before.take();
        let next = before
            .filter(HWND::IsWindowVisible)
            .or_else(|| window_behind(&self.window));
        if let Some(next) = next {
            next.SetForegroundWindow();
        }
    }

    fn hide(&mut self) -> Result<(), Failure> {
        self.window.ShowWindow(co::SW::HIDE);
        have_painted(&self.surroundings.main_window);
        Ok(self.desk.follow_the_state_in_windows()?)
    }

    fn cell_at_the_scale(&self, scale: f32) -> Cell {
        self.desk
            .cell_at_the_scale(scale)
            .unwrap_or_else(|| self.faces.cell_at_the_scale(scale))
    }

    fn stand_by_the_cell_of_the_app(&mut self) -> Result<(), Failure> {
        let Some(room) = self.display.as_ref().map(|display| display.room) else {
            return Ok(());
        };
        let cell = self.cell_at_the_scale(scale_of(dots_now(&self.window)?));
        if self.presses.stage() == Stage::Hidden || self.cell == Some(cell) {
            return Ok(());
        }
        self.stand_in(room)?;
        Ok(self.desk.follow_the_state_in_windows()?)
    }

    fn stand_in(&mut self, room: Bounds) -> Result<(), Failure> {
        let dots_before = dots_now(&self.window)?;
        self.stand_at_the_scale(room, scale_of(dots_before))?;
        let dots_there = dots_now(&self.window)?;
        if dots_there == dots_before {
            return Ok(());
        }
        self.stand_at_the_scale(room, scale_of(dots_there))
    }

    fn stand_at_the_scale(&mut self, room: Bounds, scale: f32) -> Result<(), Failure> {
        let cell = self.cell_at_the_scale(scale);
        self.cell = Some(cell);
        let bounds = bounds_of(self.place, (room, cell));
        stand_on_top(&self.window, bounds.map_err(placing::Failure::NoSize)?)?;
        Ok(())
    }

    fn draw_what_it_showed(&mut self) -> Result<(), Failure> {
        let room = picture_now(&self.window)?;
        self.desk.draw_in(room).map(drop).map_err(Failure::NotDrawn)
    }

    fn ask_for_a_paint(&self) {
        have_painted(&self.window);
    }
}
