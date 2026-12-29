use std::fmt;
use std::process;
use std::sync::mpsc;

use hanji_configuration::description::POINTS_WITHOUT_A_SETTING;
use hanji_configuration::pipe::order::FontOrder;
use windows_core::Error;
use windows_window::Window;
use winsafe::{HWND, co};

use super::canvas::{Canvas, Compositing};
use super::faces::Faces;
use super::hot_key::HotKey;
use super::placing::{self, display_in_use, dots_now, has_a_display, picture_now, stand_on_top};
use super::reason::GROUND_WITHOUT_A_PICTURE;
use crate::bounds::Bounds;
use crate::happening::Message;
use crate::quick_terminal::happening::Happening;
use crate::quick_terminal::place::PlaceAtAnEdge;
use crate::quick_terminal::presses::{Order, Presses};
use crate::scale::scale_of;

const TITLE: &str = "빠른 터미널";

#[derive(Debug)]
pub enum Failure {
    NoWindow(Error),
    NotFound,
    NoFamily,
    NoCall(co::ERROR),
    NotPlaced(placing::Failure),
    NotDrawn(Error),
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

#[derive(Clone, Copy)]
pub struct Options {
    pub place: PlaceAtAnEdge,
    pub hides_without_the_keyboard: bool,
}

struct QuickTerminal {
    window: HWND,
    canvas: Canvas,
    faces: Faces,
    options: Options,
    presses: Presses,
    window_of_before: Option<HWND>,
    display: Option<String>,
}

pub fn open_hidden(
    key: HotKey,
    options: Options,
    compositing: &Compositing,
) -> Result<Window, Failure> {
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
            let happening = Happening::told_by(Message {
                number,
                first,
                second,
            })?;
            quick_terminal = quick_terminal
                .take()
                .or_else(|| handed_over.try_recv().ok());
            if let Some(quick_terminal) = &mut quick_terminal {
                quick_terminal.take(happening);
            }
            happening.is_kept_from_windows().then_some(0)
        })
        .create()
        .map_err(Failure::NoWindow)?;
    let own = HWND::FindWindow(None, Some(&own_title))?.ok_or(Failure::NotFound)?;
    own.SetWindowText(TITLE)?;
    key.take_for(&own)?;
    hand_over
        .send(QuickTerminal {
            window: own,
            canvas: compositing
                .canvas_over(&window)
                .map_err(Failure::NotDrawn)?,
            faces: faces_without_a_setting().ok_or(Failure::NoFamily)?,
            options,
            presses: Presses::default(),
            window_of_before: None,
            display: None,
        })
        .unwrap_or_else(drop);
    Ok(window)
}

fn faces_without_a_setting() -> Option<Faces> {
    let order = FontOrder {
        number: 0,
        size: POINTS_WITHOUT_A_SETTING,
        families: Vec::new(),
    };
    Faces::of(&order, 1.0)
}

impl QuickTerminal {
    fn take(&mut self, happening: Happening) {
        if self.answer_to(happening).is_err() {
            self.leave().unwrap_or_else(drop);
        }
    }

    fn answer_to(&mut self, happening: Happening) -> Result<(), Failure> {
        match happening {
            Happening::TheKeyWasPressed => {
                self.follow_the_keyboard()?;
                let order = self.presses.press();
                self.carry_out(Some(order))?;
                self.follow_the_keyboard()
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
            Happening::Paint => {
                self.window.ValidateRect(None).unwrap_or_else(drop);
                self.follow_the_keyboard()?;
                self.draw()
            }
        }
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
            Some(display) if !has_a_display(display)? => self.leave(),
            Some(_) | None => Ok(()),
        }
    }

    fn carry_out(&mut self, order: Option<Order>) -> Result<(), Failure> {
        match order {
            None => Ok(()),
            Some(Order::Show | Order::AskForTheKeyboard) => self.come_to_the_front(),
            Some(Order::Hide) => {
                self.hide();
                Ok(())
            }
            Some(Order::HideAndGiveTheKeyboardBack) => {
                self.give_the_keyboard_back();
                self.hide();
                Ok(())
            }
        }
    }

    fn come_to_the_front(&mut self) -> Result<(), Failure> {
        self.note_the_window_in_front();
        let display = display_in_use()?;
        self.stand_in(display.room)?;
        self.display = Some(display.name);
        self.draw()?;
        self.window.ShowWindow(co::SW::SHOWNA);
        if self.window.SetForegroundWindow() {
            return Ok(());
        }
        let order = self.presses.the_keyboard_was_refused();
        self.carry_out(order)
    }

    fn note_the_window_in_front(&mut self) {
        let in_front = HWND::GetForegroundWindow();
        if in_front.as_ref() != Some(&self.window) {
            self.window_of_before = in_front;
        }
    }

    fn give_the_keyboard_back(&mut self) {
        let before = self.window_of_before.take();
        if let Some(before) = before.filter(HWND::IsWindowVisible) {
            before.SetForegroundWindow();
        }
    }

    fn hide(&self) {
        self.window.ShowWindow(co::SW::HIDE);
    }

    fn stand_in(&self, room: Bounds) -> Result<(), Failure> {
        let dots_before = dots_now(&self.window)?;
        self.stand_at_the_scale(room, scale_of(dots_before))?;
        let dots_there = dots_now(&self.window)?;
        if dots_there == dots_before {
            return Ok(());
        }
        self.stand_at_the_scale(room, scale_of(dots_there))
    }

    fn stand_at_the_scale(&self, room: Bounds, scale: f32) -> Result<(), Failure> {
        let cell = self.faces.cell_at_the_scale(scale);
        let bounds = self.options.place.bounds_in(room, cell);
        stand_on_top(&self.window, bounds.map_err(placing::Failure::NoSize)?)?;
        Ok(())
    }

    fn draw(&mut self) -> Result<(), Failure> {
        let room = picture_now(&self.window)?;
        let is_drawn = self.canvas.draw(room, |session| {
            session.clear(GROUND_WITHOUT_A_PICTURE);
            Ok(())
        });
        if !is_drawn.map_err(Failure::NotDrawn)? {
            self.ask_for_a_paint();
        }
        Ok(())
    }

    fn ask_for_a_paint(&self) {
        self.window.InvalidateRect(None, false).unwrap_or_else(drop);
    }
}
