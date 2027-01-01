use std::fmt;
use std::io;
use std::num::NonZeroU16;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use hanji_configuration::pipe::fault::NotWritten;
use hanji_configuration::pipe::order::{
    Act, FolderPanel, Menu as MenuOfTheApp, Order, ShapeOfTheMouse,
};
use hanji_configuration::pipe::picture::Picture;
use hanji_configuration::pipe::shape::Size;
use hanji_configuration::pipe::told::{Answer, Button, WindowState};
use windows_canvas::Result as Drawn;
use windows_core::Error;
use winsafe::{HWND, co};

use super::app_program::{AppProgram, Came};
use super::canvas::Canvas;
use super::chooser::{Asking, Chooser, chooser_over, quit_also_under_a_menu};
use super::clipboard::ErrandsAtTheClipboard;
use super::covers::{Covers, Heard};
use super::faces::{Faces, families_of_one_width};
use super::keyboard::{held_now, strike_the_keys_of_the_emoji_panel, struck_now};
use super::menu_of_the_window::MenuOfTheWindow;
use super::notifier;
use super::opener::{self, opener_for};
use super::painter::Painter;
use super::placing;
use super::pointer::Pointer;
use super::questions;
use super::reason::{draw_the_ground, draw_the_reason_of};
use super::refreshes::answers_after_a_refresh;
use super::settings::{appearance, milliseconds_of_a_double_click};
use super::state_now::state_now;
use super::text_services::TextServices;
use crate::both_windows::{OtherWindow, WindowOfHanji};
use crate::cell::Cell;
use crate::choosing::{Menu, ToOpen};
use crate::errands::Errand;
use crate::extent::Extent;
use crate::happening::{Happening, OfTheMouse};
use crate::missing_app::{MissingApp, PlacesOfTheReason};
use crate::orders::Misread;
use crate::pixel::nearest_pixel_to;
use crate::quick_terminal::asked::Asked;
use crate::said::Said;
use crate::scale::scale_of;
use crate::state_in_windows::{FollowedState, Part};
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Leaving {
    TheCloseWasAsked,
    TheAppEnded,
}

pub struct WindowToServe {
    pub window: HWND,
    pub dots_of_an_inch: NonZeroU16,
    pub canvas: Canvas,
    pub own: WindowOfHanji,
    pub other: OtherWindow,
    pub to_the_quick_terminal: Sender<Asked>,
    pub covers: Covers,
}

pub struct Desk {
    window: HWND,
    covers: Covers,
    own: WindowOfHanji,
    other: OtherWindow,
    to_the_quick_terminal: Sender<Asked>,
    leaving: Option<Leaving>,
    app: Result<AppProgram, MissingApp>,
    came: Receiver<Came>,
    canvas: Canvas,
    painter: Option<Painter>,
    picture: Option<Picture>,
    waits_for_an_answer: Option<u32>,
    typing: Typing,
    pointer: Pointer,
    clipboard: ErrandsAtTheClipboard,
    followed: FollowedState,
    state: WindowState,
    told: Option<WindowState>,
    answers: Option<Sender<u32>>,
    notifier: Option<Sender<notifier::Errand>>,
    discs: Option<Sender<u32>>,
    opener: Option<Sender<opener::Errand>>,
    asking: Option<Asking>,
    text_services: Option<TextServices>,
    menu_of_the_window: MenuOfTheWindow,
    tabs_that_call: u32,
    questions: Option<Sender<()>>,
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
    pub fn of(served: WindowToServe) -> Self {
        let WindowToServe {
            window,
            dots_of_an_inch,
            canvas,
            own,
            other,
            to_the_quick_terminal,
            covers,
        } = served;
        Self {
            menu_of_the_window: MenuOfTheWindow::of(&window),
            window,
            covers,
            own,
            other,
            to_the_quick_terminal,
            leaving: None,
            app: Err(MissingApp::WasNotStartedYet),
            came: mpsc::channel().1,
            canvas,
            painter: None,
            picture: None,
            waits_for_an_answer: None,
            typing: Typing::default(),
            pointer: Pointer::of_a_new_window(),
            clipboard: ErrandsAtTheClipboard::default(),
            followed: FollowedState::of_a_new_window(dots_of_an_inch),
            state: state_of_a_new_window(scale_of(dots_of_an_inch)),
            told: None,
            answers: None,
            notifier: None,
            discs: None,
            opener: None,
            asking: None,
            text_services: None,
            tabs_that_call: 0,
            questions: None,
        }
    }

    #[must_use]
    pub fn begin_with(
        &mut self,
        (app, came): (Result<AppProgram, MissingApp>, Receiver<Came>),
        of_the_chooser: Option<HWND>,
    ) -> Option<Chooser> {
        let line = app.as_ref().ok().map(AppProgram::line);
        self.answers = line.clone().map(answers_after_a_refresh);
        self.opener = line.clone().map(opener_for);
        let (asking, chooser) = of_the_chooser
            .zip(line)
            .map(|(window, line)| chooser_over(window, line))
            .unzip();
        self.asking = asking;
        self.app = app;
        self.came = came;
        self.painter = None;
        self.picture = None;
        self.waits_for_an_answer = None;
        self.typing = Typing::default();
        self.pointer = Pointer::of_a_new_window();
        self.covers.show(ShapeOfTheMouse::Arrow);
        self.clipboard = ErrandsAtTheClipboard::default();
        self.told = None;
        self.questions = None;
        chooser
    }

    pub fn take_the_leaving(&mut self) -> Option<Leaving> {
        self.leaving.take()
    }

    #[must_use]
    pub fn is_the_default_in_force(&self) -> bool {
        self.other.is_the_default_in_force()
    }

    #[must_use]
    pub fn missing_app(&self) -> Option<MissingApp> {
        self.app.as_ref().err().copied()
    }

    #[must_use]
    pub fn is_asked_to_try_again_by(&self, happening: Happening) -> bool {
        let shows_a_reason = self.missing_app().and_then(MissingApp::reason).is_some();
        let button = PlacesOfTheReason::in_the_window(self.own, self.state.size).button;
        if let Happening::Mouse(OfTheMouse::Released(Button::Left, pixel)) = happening
            && let Some(button) = button
        {
            shows_a_reason && button.holds(pixel.in_points(self.state.scale))
        } else {
            false
        }
    }

    #[must_use]
    pub fn cell_at_the_scale(&self, scale: f32) -> Option<Cell> {
        let painter = self.painter.as_ref()?;
        Some(painter.faces.cell_at_the_scale(scale))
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
    pub fn with_the_text_services(self, text_services: Option<TextServices>) -> Self {
        Self {
            text_services,
            ..self
        }
    }

    pub fn take(&mut self, happening: Happening) -> Result<(), Failure> {
        self.answer_to(happening)?;
        self.follow_the_state_in_windows()
    }

    pub fn take_what_the_covers_heard(&mut self) -> Result<(), Failure> {
        while let Some(Heard { happened, by }) = self.covers.next_heard() {
            self.tell_what_the_input_method_typed()?;
            self.take_the_mouse(happened, Some(by))?;
            self.follow_the_state_in_windows()?;
        }
        Ok(())
    }

    pub fn give_the_covers_back(&self) {
        self.covers.go_back();
    }

    fn take_the_mouse(
        &mut self,
        happened: OfTheMouse,
        cover_that_heard: Option<HWND>,
    ) -> Result<(), Failure> {
        self.settle()?;
        let said = self
            .pointer
            .take((happened, cover_that_heard), (&self.window, self.state));
        if said.iter().any(Said::ends_a_word) {
            self.end_the_composition()?;
        }
        self.tell_each(&said)
    }

    fn answer_to(&mut self, happening: Happening) -> Result<(), Failure> {
        self.tell_what_the_input_method_typed()?;
        match happening {
            Happening::Mouse(happened) => self.take_the_mouse(happened, None),
            Happening::Key(key) => {
                let said = self.typing.strike(&struck_now(key));
                if self.typing.waits_for_a_letter() {
                    self.ask_for_a_paint();
                }
                self.tell_what_a_hand_did(&said)
            }
            Happening::KeyOfTheInputMethod => self.settle(),
            Happening::Character(unit) => {
                let said = self.typing.take_a_character(unit);
                self.tell_what_a_hand_did(&said)
            }
            Happening::DeadCharacter => {
                self.typing.drop_the_dead_key();
                Ok(())
            }
            Happening::TheStateChanged => {
                self.ask_for_a_paint();
                Ok(())
            }
            Happening::TheScaleChanged { dots_of_an_inch } => {
                self.use_the_scale(scale_of(dots_of_an_inch))
            }
            Happening::TheSettingsChanged => self.read_the_settings(),
            Happening::Paint => {
                self.window.ValidateRect(None).unwrap_or_else(drop);
                self.menu_of_the_window.give_the_keys_back();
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
                self.read_the_settings()?;
                self.end_with_the_app()
            }
            Happening::TheButtonWasMade => {
                if self.tabs_that_call > 0 {
                    self.show_the_count_on_the_taskbar();
                }
                Ok(())
            }
            Happening::AMenuClosed(menu) => {
                self.menu_of_the_window.a_menu_closed(menu, &self.window);
                Ok(())
            }
            Happening::ChosenInTheMenus(number) => self.tell(&Said::ChosenInTheMenus(number)),
        }
    }

    pub fn follow_the_state_in_windows(&mut self) -> Result<(), Failure> {
        while let Ok(now) = state_now(&self.window)
            && let Some(changed) = self.followed.take_the_first_change_in(now)
        {
            self.follow(changed)?;
        }
        self.tell_the_state(self.state)
    }

    fn follow(&mut self, changed: Part) -> Result<(), Failure> {
        match changed {
            Part::TheMouse { is_here: true } => Ok(()),
            Part::TheMouse { is_here: false } => self.let_go_of_the_mouse(),
            Part::AMenu { is_open: true } => self.give_way_to_a_menu(),
            Part::AMenu { is_open: false } => {
                self.menu_of_the_window.a_menu_ended(&self.window);
                Ok(())
            }
            Part::TheKeyboard { is_here: true } => self.gain_the_focus(),
            Part::TheKeyboard { is_here: false } => self.lose_the_focus(),
            Part::TheDotsOfAnInch(dots) => self.use_the_scale(scale_of(dots)),
            Part::ThePicture(None) => self.leave_the_screen(),
            Part::ThePicture(Some(picture)) => self.take_the_size(WindowState {
                size: picture.in_points(self.state.scale),
                is_visible: true,
                ..self.state
            }),
            Part::ADrag { goes_on: true } => self.tell_the_state(WindowState {
                is_moving: true,
                ..self.state
            }),
            Part::ADrag { goes_on: false } => self.end_the_drag(),
        }
    }

    fn end_the_drag(&mut self) -> Result<(), Failure> {
        let size = self.size_after_the_move()?;
        self.take_the_size(WindowState {
            size,
            is_moving: false,
            ..self.state
        })
    }

    fn read_the_settings(&mut self) -> Result<(), Failure> {
        self.pointer.read_the_settings();
        self.tell_the_state(WindowState {
            appearance: appearance(),
            milliseconds_of_a_double_click: milliseconds_of_a_double_click(),
            ..self.state
        })
    }

    fn leave_the_screen(&mut self) -> Result<(), Failure> {
        self.tell_the_state(WindowState {
            is_visible: false,
            ..self.state
        })?;
        self.answer_for_the_picture(false)
    }

    fn give_way_to_a_menu(&mut self) -> Result<(), Failure> {
        self.menu_of_the_window.a_menu_opened();
        self.end_the_composition()?;
        self.let_go_of_what_is_held()
    }

    fn let_go_of_what_is_held(&mut self) -> Result<(), Failure> {
        self.let_go_of_the_mouse()?;
        let said = self.typing.leave(held_now());
        self.tell_each(&said)
    }

    fn let_go_of_the_mouse(&mut self) -> Result<(), Failure> {
        self.settle()?;
        let said = self.pointer.let_go();
        self.tell_each(&said)
    }

    fn gain_the_focus(&mut self) -> Result<(), Failure> {
        if let Some(text_services) = &self.text_services {
            text_services.enter();
        }
        if self.own == WindowOfHanji::Main {
            self.ask_of_the_quick_terminal(Asked::AskWindowsAgain);
        }
        self.tell_the_state(WindowState {
            is_active: true,
            ..self.state
        })
    }

    fn lose_the_focus(&mut self) -> Result<(), Failure> {
        self.end_the_composition()?;
        if let Some(text_services) = &self.text_services {
            text_services.leave();
        }
        let said = self.typing.leave(held_now());
        self.tell_each(&said)?;
        self.tell_the_state(WindowState {
            is_active: false,
            ..self.state
        })
    }

    fn tell_what_the_input_method_typed(&mut self) -> Result<(), Failure> {
        let said = self
            .text_services
            .as_ref()
            .map_or_default(TextServices::take_what_was_typed);
        if !said.is_empty() {
            self.settle()?;
        }
        self.tell_each(&said)
    }

    fn tell_what_a_hand_did(&self, said: &[Said]) -> Result<(), Failure> {
        self.tell_each(said)?;
        if !said.iter().any(Said::ends_a_word) {
            return Ok(());
        }
        let said = self
            .text_services
            .as_ref()
            .map_or_default(TextServices::forget_what_is_finished);
        self.tell_each(&said)
    }

    fn end_the_composition(&self) -> Result<(), Failure> {
        let said = self
            .text_services
            .as_ref()
            .map_or_default(TextServices::end_the_composition);
        self.tell_each(&said)
    }

    fn settle(&mut self) -> Result<(), Failure> {
        let said = self.typing.settle();
        self.tell_each(&said)
    }

    fn tell(&self, said: &Said) -> Result<(), Failure> {
        let message = said.message()?;
        if let Ok(app) = &self.app {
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
        if !has_the_same_pixels {
            self.ask_for_a_paint();
        }
        Ok(())
    }

    fn has_a_size_of_its_own(&self) -> bool {
        self.own == WindowOfHanji::Main && self.state.is_visible && !self.window.IsZoomed()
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
        if scale.to_bits() == self.state.scale.to_bits() {
            return Ok(());
        }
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
        if let Ok(app) = &mut self.app
            && app.has_ended().map_err(Failure::NoStatusOfTheApp)?
        {
            self.leave(Leaving::TheAppEnded);
        }
        Ok(())
    }

    fn leave(&mut self, leaving: Leaving) {
        match self.own {
            WindowOfHanji::Main => quit_also_under_a_menu(),
            WindowOfHanji::QuickTerminal => self.leaving = Some(leaving),
        }
    }

    fn hear(&mut self) -> Result<(), Failure> {
        while let Some(configuration) = self.other.told() {
            self.tell(&Said::OfTheOtherWindow(configuration))?;
        }
        while let Ok(came) = self.came.try_recv() {
            match came {
                Came::Order(order) => self.carry_out(order)?,
                Came::Misread(cause) => return Err(Failure::Misread(cause)),
                Came::TheEnd => self.leave(Leaving::TheAppEnded),
            }
        }
        Ok(())
    }

    fn carry_out(&mut self, order: Order) -> Result<(), Failure> {
        match order {
            Order::Draw { number, picture } => self.take_the_picture(number, picture),
            Order::UseFonts(fonts) => {
                let faces = Faces::of(&fonts, self.state.scale).ok_or(Failure::NoFamily)?;
                self.use_the_faces(faces)
            }
            Order::WriteTheClipboard { number, text } => {
                self.run_a_new_errand(Errand::Write { number, text })
            }
            Order::ReadTheClipboard {
                question,
                most_bytes,
            } => self.run_a_new_errand(Errand::Read {
                question,
                most_bytes,
            }),
            Order::Act(act) => {
                self.act(act);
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
            Order::End => {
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
            Order::ShowMenus(menus) => {
                self.hold_the_menus(menus);
                Ok(())
            }
            Order::TellTheOtherWindow(configuration) => {
                self.other.tell(configuration);
                Ok(())
            }
            Order::UseTheQuickTerminalOptions(options) => {
                self.ask_of_the_quick_terminal(Asked::UseTheOptions(options));
                Ok(())
            }
            Order::ShowTheMouseAs(shape) => {
                self.covers.show(shape);
                Ok(())
            }
            Order::TakeTheKeysFromEveryApp(keys) => {
                self.ask_of_the_quick_terminal(Asked::HoldTheKeys(keys));
                Ok(())
            }
            Order::OpenAMenu {
                number,
                point,
                lines,
            } => {
                self.ask_to_open(ToOpen::Menu(Menu {
                    number,
                    corner: nearest_pixel_to(point, self.state.scale),
                    lines,
                }));
                Ok(())
            }
            Order::OpenTheFolderPanel(panel) => self.open_the_folder_panel(panel),
            Order::CloseWhatIsOpen { number } => {
                self.close_what_is_open(number);
                Ok(())
            }
            Order::AskForTheFontsOfOneWidth => {
                self.have_the_fonts_told();
                Ok(())
            }
            Order::EndTheComposition => self.end_the_composition(),
            Order::UseKeyRules(_)
            | Order::ShowElements(_)
            | Order::Announce(_)
            | Order::OpenTheWindow(_) => Ok(()),
        }
    }

    fn hold_the_menus(&mut self, menus: Vec<MenuOfTheApp>) {
        if self.own == WindowOfHanji::Main {
            self.menu_of_the_window.hold(menus, &self.window);
        }
    }

    fn take_the_picture(&mut self, number: u32, picture: Picture) -> Result<(), Failure> {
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

    fn act(&mut self, act: Act) {
        match (act, self.own) {
            (Act::ShowTheWindow, WindowOfHanji::Main) => self.show_the_window(),
            (Act::MinimiseTheWindow, WindowOfHanji::Main) => self
                .window
                .ShowWindowAsync(co::SW::MINIMIZE)
                .unwrap_or_else(drop),
            (Act::ShowTheWindow | Act::MinimiseTheWindow, WindowOfHanji::QuickTerminal) => {}
            (Act::CloseTheWindow, _) => self.leave(Leaving::TheCloseWasAsked),
            (Act::ListTheEmoji, _) => {
                strike_the_keys_of_the_emoji_panel().unwrap_or_else(drop);
            }
            (Act::ShowOrHideTheQuickTerminal, _) => {
                self.ask_of_the_quick_terminal(Asked::ShowOrHide);
            }
            (Act::BringQuestionsToTheFront, _) => {
                self.questions = Some(questions::brought_to_the_front());
            }
            (Act::LeaveQuestionsWhereTheyAre, _) => self.questions = None,
        }
    }

    fn ask_of_the_quick_terminal(&self, asked: Asked) {
        self.to_the_quick_terminal.send(asked).unwrap_or_else(drop);
    }

    fn open_the_folder_panel(&mut self, panel: FolderPanel) -> Result<(), Failure> {
        self.let_go_of_what_is_held()?;
        self.ask_to_open(ToOpen::FolderPanel(panel));
        Ok(())
    }

    fn ask_to_open(&self, what: ToOpen) {
        if let Some(asking) = &self.asking {
            asking.open(what);
        }
    }

    fn close_what_is_open(&mut self, number: u32) {
        if let Some(asking) = &mut self.asking {
            asking.close(number);
        }
    }

    fn have_the_fonts_told(&self) {
        if let Ok(app) = &self.app {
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

    fn run_a_new_errand(&mut self, errand: Errand) -> Result<(), Failure> {
        self.clipboard.add(errand);
        self.run_the_errands()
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

    fn answer_after_a_refresh(&mut self) {
        if let Some(answers) = &self.answers
            && let Some(number) = self.waits_for_an_answer.take()
        {
            answers.send(number).unwrap_or_else(drop);
        }
    }

    fn draw(&mut self) -> Result<(), Failure> {
        let is_drawn = self.draw_in(extent_of(self.state))?;
        if !is_drawn {
            self.ask_for_a_paint();
        } else if self.picture.is_some() && self.painter.is_some() {
            self.answer_after_a_refresh();
            self.give_the_input_method_its_place();
        }
        Ok(())
    }

    fn give_the_input_method_its_place(&mut self) {
        let place = self
            .painter
            .as_ref()
            .and_then(|painter| painter.place_of_the_input);
        if let Some(text_services) = &mut self.text_services
            && let Some(place) = place
        {
            text_services.stand_at(place);
        }
    }

    pub fn draw_in(&mut self, room: Extent) -> Drawn<bool> {
        let scale = self.state.scale;
        let missing = self.missing_app();
        let places = PlacesOfTheReason::in_the_window(self.own, room.in_points(scale));
        self.canvas.draw(room, |session| {
            match (&self.picture, &mut self.painter, missing) {
                (Some(picture), Some(painter), _) => painter.draw(picture, session),
                (Some(_) | None, None, Some(missing)) | (None, Some(_), Some(missing)) => {
                    draw_the_reason_of(missing, session, (places, scale))
                }
                (Some(_) | None, None, None) | (None, Some(_), None) => {
                    draw_the_ground(session);
                    Ok(())
                }
            }
        })
    }
}
