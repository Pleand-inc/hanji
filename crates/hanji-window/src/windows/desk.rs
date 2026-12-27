use std::fmt;
use std::io;
use std::sync::mpsc::{Receiver, Sender};

use hanji_configuration::pipe::fault::NotWritten;
use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::picture::Picture;
use hanji_configuration::pipe::shape::Size;
use hanji_configuration::pipe::told::{Answer, WindowState};
use hanji_configuration::whole_numbers::nearest_whole;
use windows_canvas::{Result as Drawn, SwapChain, is_device_lost};
use windows_core::Error;
use windows_window::quit;
use winsafe::{HWND, co};

use super::app_program::{AppProgram, Came};
use super::faces::Faces;
use super::keyboard::{held_now, struck_now};
use super::painter::Painter;
use super::pointer::Pointer;
use super::reason::{GROUND_WITHOUT_A_PICTURE, draw_the_reason_of_a_missing_app};
use super::settings::{appearance, milliseconds_of_a_double_click};
use crate::happening::Happening;
use crate::orders::Misread;
use crate::said::Said;
use crate::typing::Typing;

const SCALE: f32 = 1.0;

#[derive(Debug)]
pub enum Failure {
    NoFamily,
    Misread(Misread),
    NotWritten(NotWritten),
    NotDrawn(Error),
    NoStatusOfTheApp(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFamily => formatter.write_str("this computer has no font for the terminal"),
            Self::Misread(cause) => write!(formatter, "a message was not understood: {cause}"),
            Self::NotWritten(cause) => write!(formatter, "a message was not written: {cause}"),
            Self::NotDrawn(cause) => write!(formatter, "the window was not drawn: {cause}"),
            Self::NoStatusOfTheApp(cause) => {
                write!(formatter, "whether hanji-app runs was not told: {cause}")
            }
        }
    }
}

impl From<NotWritten> for Failure {
    fn from(cause: NotWritten) -> Self {
        Self::NotWritten(cause)
    }
}

impl From<Error> for Failure {
    fn from(cause: Error) -> Self {
        Self::NotDrawn(cause)
    }
}

pub struct Canvases {
    pub given: Receiver<SwapChain>,
    pub lost: Sender<()>,
}

pub struct Desk {
    window: HWND,
    app: Option<AppProgram>,
    came: Receiver<Came>,
    canvases: Canvases,
    canvas: Option<SwapChain>,
    painter: Option<Painter>,
    picture: Option<Picture>,
    waits_for_an_answer: Option<u32>,
    typing: Typing,
    pointer: Pointer,
    state: WindowState,
    told: Option<WindowState>,
}

fn state_of_a_new_window() -> WindowState {
    WindowState {
        size: Size::default(),
        scale: SCALE,
        is_active: false,
        is_visible: false,
        is_moving: false,
        appearance: appearance(),
        milliseconds_of_a_double_click: milliseconds_of_a_double_click(),
    }
}

impl Desk {
    #[must_use]
    pub fn of(
        window: HWND,
        (app, came): (Option<AppProgram>, Receiver<Came>),
        canvases: Canvases,
    ) -> Self {
        Self {
            window,
            app,
            came,
            canvases,
            canvas: None,
            painter: None,
            picture: None,
            waits_for_an_answer: None,
            typing: Typing::default(),
            pointer: Pointer::of_a_new_window(),
            state: state_of_a_new_window(),
            told: None,
        }
    }

    pub fn take(&mut self, happening: Happening) -> Result<(), Failure> {
        match happening {
            Happening::Mouse(happened) => {
                self.settle()?;
                let said = self.pointer.take(happened, (&self.window, self.state));
                self.tell_each(&said)
            }
            Happening::Key(key) => {
                let said = self.typing.strike(&struck_now(key));
                if self.typing.waits_for_a_letter() {
                    self.ask_for_a_paint();
                }
                self.tell_each(&said)
            }
            Happening::KeyOfTheInputMethod => self.settle(),
            Happening::Character(unit) => {
                let said = self.typing.take_a_character(unit);
                self.tell_each(&said)
            }
            Happening::DeadCharacter => {
                self.typing.drop_the_dead_key();
                Ok(())
            }
            Happening::Focused => self.tell_the_state(WindowState {
                is_active: true,
                ..self.state
            }),
            Happening::Unfocused => {
                let said = self.typing.leave(held_now());
                self.tell_each(&said)?;
                self.tell_the_state(WindowState {
                    is_active: false,
                    ..self.state
                })
            }
            Happening::Sized { width, height } => {
                self.tell_the_state(WindowState {
                    size: Size {
                        width: width.into(),
                        height: height.into(),
                    },
                    is_visible: true,
                    ..self.state
                })?;
                self.give_room_to_the_canvas()
            }
            Happening::Minimised => {
                self.tell_the_state(WindowState {
                    is_visible: false,
                    ..self.state
                })?;
                self.answer_for_the_picture(false)
            }
            Happening::BeganToMove => self.tell_whether_it_moves(true),
            Happening::EndedToMove => self.tell_whether_it_moves(false),
            Happening::TheSettingsChanged => {
                self.pointer.read_the_settings();
                self.tell_the_state(WindowState {
                    appearance: appearance(),
                    milliseconds_of_a_double_click: milliseconds_of_a_double_click(),
                    ..self.state
                })
            }
            Happening::Paint => {
                self.window.ValidateRect(None).unwrap_or_else(drop);
                self.settle()?;
                self.hear()?;
                self.draw()
            }
            Happening::Tick => {
                self.settle()?;
                self.hear()?;
                self.end_with_the_app()
            }
        }
    }

    fn settle(&mut self) -> Result<(), Failure> {
        let said = self.typing.settle();
        self.tell_each(&said)
    }

    fn tell(&self, said: &Said) -> Result<(), Failure> {
        let message = said.message()?;
        if let Some(app) = &self.app {
            app.tell(message);
        }
        Ok(())
    }

    fn tell_each(&self, said: &[Said]) -> Result<(), Failure> {
        said.iter().try_for_each(|said| self.tell(said))
    }

    fn tell_whether_it_moves(&mut self, is_moving: bool) -> Result<(), Failure> {
        self.tell_the_state(WindowState {
            is_moving,
            ..self.state
        })
    }

    fn tell_the_state(&mut self, state: WindowState) -> Result<(), Failure> {
        self.state = state;
        if self.told == Some(state) {
            return Ok(());
        }
        self.told = Some(state);
        self.tell(&Said::Window(state))
    }

    fn ask_for_a_paint(&self) {
        self.window.InvalidateRect(None, false).unwrap_or_else(drop);
    }

    fn end_with_the_app(&mut self) -> Result<(), Failure> {
        if let Some(app) = &mut self.app
            && app.has_ended().map_err(Failure::NoStatusOfTheApp)?
        {
            quit();
        }
        Ok(())
    }

    fn hear(&mut self) -> Result<(), Failure> {
        while let Ok(came) = self.came.try_recv() {
            match came {
                Came::Order(order) => self.follow(order)?,
                Came::Misread(cause) => return Err(Failure::Misread(cause)),
                Came::TheEnd => quit(),
            }
        }
        Ok(())
    }

    fn follow(&mut self, order: Order) -> Result<(), Failure> {
        match order {
            Order::Draw { number, picture } => {
                self.answer_for_the_picture(false)?;
                self.picture = Some(picture);
                self.waits_for_an_answer = Some(number);
                if self.state.is_visible {
                    self.ask_for_a_paint();
                    Ok(())
                } else {
                    self.answer_for_the_picture(false)
                }
            }
            Order::UseFonts(fonts) => {
                let faces = Faces::of(&fonts).ok_or(Failure::NoFamily)?;
                let metrics = faces.metrics();
                self.painter = Some(Painter::with(faces));
                self.pointer.use_rows_of(metrics.height_in_pixels);
                self.tell(&Said::Metrics(metrics))
            }
            Order::Act(Act::ShowTheWindow) => {
                self.show_the_window();
                Ok(())
            }
            Order::Act(Act::CloseTheWindow) | Order::End => {
                quit();
                Ok(())
            }
            Order::UseKeyRules(_)
            | Order::EndTheComposition
            | Order::ShowMenus(_)
            | Order::ShowElements(_)
            | Order::Announce(_)
            | Order::WriteTheClipboard { .. }
            | Order::ReadTheClipboard { .. }
            | Order::Open { .. }
            | Order::ShowInTheFinder(_)
            | Order::Act(Act::MinimiseTheWindow | Act::ListTheEmoji)
            | Order::OpenAMenu { .. }
            | Order::OpenTheFolderPanel(_)
            | Order::CloseWhatIsOpen { .. }
            | Order::AskWhatMacosAllows
            | Order::AskForThePermission
            | Order::GiveTheNotification(_)
            | Order::TakeAwayTheNotification { .. }
            | Order::MarkTheIcon(_)
            | Order::AskForTheFontsOfOneWidth
            | Order::OpenAsPlainText(_) => Ok(()),
        }
    }

    fn show_the_window(&self) {
        let way = if self.state.is_visible {
            co::SW::SHOW
        } else {
            co::SW::RESTORE
        };
        self.window.ShowWindowAsync(way).unwrap_or_else(drop);
    }

    fn answer_for_the_picture(&mut self, is_done: bool) -> Result<(), Failure> {
        let Some(number) = self.waits_for_an_answer.take() else {
            return Ok(());
        };
        self.tell(&Said::Drawn(Answer { number, is_done }))
    }

    fn give_room_to_the_canvas(&mut self) -> Result<(), Failure> {
        let Size { width, height } = self.state.size;
        let Some(canvas) = &mut self.canvas else {
            return Ok(());
        };
        let given = canvas.resize(nearest_whole(width).into(), nearest_whole(height).into());
        self.is_shown(given.map(|()| true)).map(drop)
    }

    fn draw(&mut self) -> Result<(), Failure> {
        if let Ok(canvas) = self.canvases.given.try_recv() {
            self.canvas = Some(canvas);
            self.give_room_to_the_canvas()?;
        }
        let drawn = self.draw_on_the_canvas();
        if self.is_shown(drawn)? && self.picture.is_some() && self.painter.is_some() {
            self.answer_for_the_picture(true)?;
        }
        Ok(())
    }

    fn draw_on_the_canvas(&mut self) -> Drawn<bool> {
        let Some(canvas) = &mut self.canvas else {
            return Ok(false);
        };
        let session = canvas.begin_draw()?;
        match (&self.picture, &mut self.painter) {
            (Some(picture), Some(painter)) => painter.draw(picture, &session)?,
            (Some(_) | None, None) | (None, Some(_)) if self.app.is_none() => {
                draw_the_reason_of_a_missing_app(&session, self.state.size)?;
            }
            (Some(_) | None, None) | (None, Some(_)) => session.clear(GROUND_WITHOUT_A_PICTURE),
        }
        drop(session);
        canvas.present()
    }

    fn is_shown(&mut self, drawn: Drawn<bool>) -> Result<bool, Failure> {
        let is_lost = match &drawn {
            Ok(is_shown) => !is_shown,
            Err(cause) => is_device_lost(cause.code()),
        };
        if !is_lost {
            return Ok(drawn?);
        }
        if self.canvas.take().is_some() {
            self.canvases.lost.send(()).unwrap_or_else(drop);
        }
        Ok(false)
    }
}
