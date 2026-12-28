use std::fmt;
use std::io;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;

use hanji_configuration::pipe::fault::NotWritten;
use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::picture::Picture;
use hanji_configuration::pipe::shape::Size;
use hanji_configuration::pipe::told::{Answer, WindowState};
use windows_canvas::{Result as Drawn, SwapChain, is_device_lost};
use windows_core::Error;
use winsafe::{HWND, co};

use super::app_program::{AppProgram, Came};
use super::chooser::{Asking, quit_also_under_a_menu};
use super::clipboard::ErrandsAtTheClipboard;
use super::faces::{Faces, families_of_one_width};
use super::keyboard::{held_now, struck_now};
use super::notifier;
use super::opener;
use super::painter::Painter;
use super::placing;
use super::pointer::Pointer;
use super::reason::{GROUND_WITHOUT_A_PICTURE, draw_the_reason_of_a_missing_app};
use super::settings::{appearance, milliseconds_of_a_double_click};
use crate::choosing::{Menu, ToOpen};
use crate::errands::Errand;
use crate::extent::Extent;
use crate::happening::{Happening, OfTheMouse};
use crate::orders::Misread;
use crate::pixel::nearest_pixel_to;
use crate::said::Said;
use crate::scale::scale_of;
use crate::typing::Typing;

#[derive(Debug)]
pub enum Failure {
    NotPlaced(placing::Failure),
    NoFamily,
    Misread(Misread),
    NotWritten(NotWritten),
    NotDrawn(Error),
    NoStatusOfTheApp(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotPlaced(cause) => write!(formatter, "the window was not placed: {cause}"),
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

impl From<placing::Failure> for Failure {
    fn from(cause: placing::Failure) -> Self {
        Self::NotPlaced(cause)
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
    clipboard: ErrandsAtTheClipboard,
    state: WindowState,
    told: Option<WindowState>,
    notifier: Option<Sender<notifier::Errand>>,
    discs: Option<Sender<u32>>,
    opener: Option<Sender<opener::Errand>>,
    asking: Option<Asking>,
    tabs_that_call: u32,
}

fn state_of_a_new_window(scale: f32) -> WindowState {
    WindowState {
        size: Size::default(),
        scale,
        is_active: false,
        is_visible: false,
        is_moving: false,
        appearance: appearance(),
        milliseconds_of_a_double_click: milliseconds_of_a_double_click(),
    }
}

fn extent_of(state: WindowState) -> Extent {
    Extent::of_the_points(state.size, state.scale)
}

impl Desk {
    #[must_use]
    pub fn of(
        (window, scale): (HWND, f32),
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
            clipboard: ErrandsAtTheClipboard::default(),
            state: state_of_a_new_window(scale),
            told: None,
            notifier: None,
            discs: None,
            opener: None,
            asking: None,
            tabs_that_call: 0,
        }
    }

    #[must_use]
    pub fn with_the_notifier(self, notifier: Option<Sender<notifier::Errand>>) -> Self {
        Self { notifier, ..self }
    }

    #[must_use]
    pub fn with_the_discs(self, discs: Option<Sender<u32>>) -> Self {
        Self { discs, ..self }
    }

    #[must_use]
    pub fn with_the_opener(self, opener: Option<Sender<opener::Errand>>) -> Self {
        Self { opener, ..self }
    }

    #[must_use]
    pub fn with_the_asking(self, asking: Option<Asking>) -> Self {
        Self { asking, ..self }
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
            Happening::Sized { width, height } => self.take_the_size(WindowState {
                size: Extent { width, height }.in_points(self.state.scale),
                is_visible: true,
                ..self.state
            }),
            Happening::Minimised => {
                self.tell_the_state(WindowState {
                    is_visible: false,
                    ..self.state
                })?;
                self.answer_for_the_picture(false)
            }
            Happening::BeganToMove => self.tell_the_state(WindowState {
                is_moving: true,
                ..self.state
            }),
            Happening::EndedToMove => {
                let size = self.size_after_the_move()?;
                self.take_the_size(WindowState {
                    size,
                    is_moving: false,
                    ..self.state
                })
            }
            Happening::TheScaleChanged { dots_of_an_inch } => {
                self.use_the_scale(scale_of(dots_of_an_inch))
            }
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
                self.notice_that_it_is_shown()?;
                self.settle()?;
                self.hear()?;
                self.draw()
            }
            Happening::Tick => {
                if let Some(asking) = &mut self.asking {
                    asking.close_what_is_shown();
                }
                self.settle()?;
                self.run_the_errands()?;
                self.hear()?;
                self.end_with_the_app()
            }
            Happening::TheButtonWasMade => {
                if self.tabs_that_call > 0 {
                    self.show_the_count_on_the_taskbar();
                }
                Ok(())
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

    fn take_the_size(&mut self, state: WindowState) -> Result<(), Failure> {
        let has_the_same_pixels = extent_of(state) == extent_of(self.state);
        self.tell_the_state(state)?;
        if has_the_same_pixels {
            return Ok(());
        }
        self.give_room_to_the_canvas()
    }

    fn notice_that_it_is_shown(&mut self) -> Result<(), Failure> {
        if self.state.is_visible || self.window.IsIconic() {
            return Ok(());
        }
        self.take_the_size(WindowState {
            size: placing::picture_now(&self.window)?.in_points(self.state.scale),
            is_visible: true,
            ..self.state
        })
    }

    fn has_a_size_of_its_own(&self) -> bool {
        self.state.is_visible && !self.window.IsZoomed()
    }

    fn size_after_the_move(&self) -> Result<Size, Failure> {
        let scale = self.state.scale;
        let put_back = extent_of(self.state).to_put_back(scale);
        let Some(put_back) = put_back.filter(|_| self.has_a_size_of_its_own()) else {
            return Ok(self.state.size);
        };
        placing::put_back(&self.window, put_back)?;
        Ok(placing::picture_now(&self.window)?.in_points(scale))
    }

    fn size_at_the_scale(&self, scale: f32) -> Result<Size, Failure> {
        if !self.state.is_visible {
            return Ok(self.state.size);
        }
        if self.has_a_size_of_its_own() {
            let picture = Extent::of_the_points(self.state.size, scale);
            placing::keep_the_middle(&self.window, picture)?;
        }
        Ok(placing::picture_now(&self.window)?.in_points(scale))
    }

    fn use_the_scale(&mut self, scale: f32) -> Result<(), Failure> {
        let size = self.size_at_the_scale(scale)?;
        self.take_the_size(WindowState {
            size,
            scale,
            ..self.state
        })?;
        if let Some(painter) = self.painter.take() {
            self.use_the_faces(painter.faces.at_the_scale(scale))?;
        }
        self.ask_for_a_paint();
        Ok(())
    }

    fn use_the_faces(&mut self, faces: Faces) -> Result<(), Failure> {
        let metrics = faces.metrics();
        self.painter = Some(Painter::with(faces));
        self.pointer.use_rows_of(metrics.height_in_pixels);
        self.tell(&Said::Metrics(metrics))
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
            quit_also_under_a_menu();
        }
        Ok(())
    }

    fn hear(&mut self) -> Result<(), Failure> {
        while let Ok(came) = self.came.try_recv() {
            match came {
                Came::Order(order) => self.follow(order)?,
                Came::Misread(cause) => return Err(Failure::Misread(cause)),
                Came::TheEnd => quit_also_under_a_menu(),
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
                let faces = Faces::of(&fonts, self.state.scale).ok_or(Failure::NoFamily)?;
                self.use_the_faces(faces)
            }
            Order::WriteTheClipboard { number, text } => {
                self.clipboard.add(Errand::Write { number, text });
                self.run_the_errands()
            }
            Order::ReadTheClipboard {
                question,
                most_bytes,
            } => {
                self.clipboard.add(Errand::Read {
                    question,
                    most_bytes,
                });
                self.run_the_errands()
            }
            Order::Act(Act::ShowTheWindow) => {
                self.show_the_window();
                Ok(())
            }
            Order::AskWhatMacosAllows | Order::AskForThePermission => {
                self.have_the_notifier_run(notifier::Errand::TellWhatIsAllowed);
                Ok(())
            }
            Order::GiveTheNotification(notification) => {
                self.have_the_notifier_run(notifier::Errand::Give(notification));
                Ok(())
            }
            Order::TakeAwayTheNotification { number } => {
                self.have_the_notifier_run(notifier::Errand::TakeAway(number));
                Ok(())
            }
            Order::MarkTheIcon(count) => {
                self.tabs_that_call = count;
                self.show_the_count_on_the_taskbar();
                Ok(())
            }
            Order::Act(Act::CloseTheWindow) | Order::End => {
                quit_also_under_a_menu();
                Ok(())
            }
            Order::Open { number, address } => {
                self.have_the_opener_run(opener::Errand::Open { number, address });
                Ok(())
            }
            Order::ShowInTheFinder(path) => {
                self.have_the_opener_run(opener::Errand::Show(path));
                Ok(())
            }
            Order::OpenAsPlainText(path) => {
                self.have_the_opener_run(opener::Errand::OpenAsPlainText(path));
                Ok(())
            }
            Order::Act(Act::MinimiseTheWindow) => {
                self.window
                    .ShowWindowAsync(co::SW::MINIMIZE)
                    .unwrap_or_else(drop);
                Ok(())
            }
            Order::OpenAMenu {
                number,
                point,
                lines,
            } => self.ask_to_open(ToOpen::Menu(Menu {
                number,
                corner: nearest_pixel_to(point, self.state.scale),
                lines,
            })),
            Order::OpenTheFolderPanel(panel) => self.ask_to_open(ToOpen::FolderPanel(panel)),
            Order::CloseWhatIsOpen { number } => {
                if let Some(asking) = &mut self.asking {
                    asking.close(number);
                }
                Ok(())
            }
            Order::AskForTheFontsOfOneWidth => {
                self.have_the_fonts_told();
                Ok(())
            }
            Order::UseKeyRules(_)
            | Order::EndTheComposition
            | Order::ShowMenus(_)
            | Order::ShowElements(_)
            | Order::Announce(_)
            | Order::Act(Act::ListTheEmoji) => Ok(()),
        }
    }

    fn ask_to_open(&mut self, what: ToOpen) -> Result<(), Failure> {
        self.take(Happening::Mouse(OfTheMouse::TakenAway))?;
        let said = self.typing.leave(held_now());
        self.tell_each(&said)?;
        if let Some(asking) = &self.asking {
            asking.open(what);
        }
        Ok(())
    }

    fn have_the_fonts_told(&self) {
        if let Some(app) = &self.app {
            let to_the_app = app.line();
            thread::spawn(move || {
                if let Ok(message) = Said::TheFontsOfOneWidth(families_of_one_width()).message() {
                    to_the_app.send(message).unwrap_or_else(drop);
                }
            });
        }
    }

    fn have_the_opener_run(&self, errand: opener::Errand) {
        if let Some(opener) = &self.opener {
            opener.send(errand).unwrap_or_else(drop);
        }
    }

    fn run_the_errands(&mut self) -> Result<(), Failure> {
        let said = self.clipboard.run(&self.window);
        self.tell_each(&said)
    }

    fn show_the_window(&self) {
        let way = if self.state.is_visible {
            co::SW::SHOW
        } else {
            co::SW::RESTORE
        };
        self.window.ShowWindowAsync(way).unwrap_or_else(drop);
        self.window.SetForegroundWindow();
    }

    fn have_the_notifier_run(&self, errand: notifier::Errand) {
        if let Some(notifier) = &self.notifier {
            notifier.send(errand).unwrap_or_else(drop);
        }
    }

    fn show_the_count_on_the_taskbar(&self) {
        if let Some(discs) = &self.discs {
            discs.send(self.tabs_that_call).unwrap_or_else(drop);
        }
    }

    fn answer_for_the_picture(&mut self, is_done: bool) -> Result<(), Failure> {
        let Some(number) = self.waits_for_an_answer.take() else {
            return Ok(());
        };
        self.tell(&Said::Drawn(Answer { number, is_done }))
    }

    fn give_room_to_the_canvas(&mut self) -> Result<(), Failure> {
        let Extent { width, height } = extent_of(self.state);
        let Some(canvas) = &mut self.canvas else {
            return Ok(());
        };
        let given = canvas.resize(width.into(), height.into());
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
                let WindowState { size, scale, .. } = self.state;
                draw_the_reason_of_a_missing_app(&session, size, scale)?;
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
