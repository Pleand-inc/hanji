mod app_program;
mod canvas;
mod chooser;
mod clipboard;
mod desk;
mod explorer;
pub mod faces;
mod hot_key;
mod keyboard;
mod menu_of_the_window;
pub mod notifier;
mod opener;
pub mod painter;
mod placing;
mod pointer;
mod quick_terminal;
pub mod reason;
pub mod refreshes;
mod settings;
mod state_now;
pub mod taskbar;
mod text_services;

use std::env;
use std::fmt;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::process;
use std::sync::mpsc;

use hanji_configuration::pipe::order::OpeningOfTheWindow;
use windows_core::Error;
use windows_window::{Window, run_with};
use winsafe::{AttachConsole, CoInitializeEx, HWND, PidParent, co};

use crate::happening::{Happening, Message};
use crate::missing_app::app_beside;
use crate::quick_terminal::place::{Edge, PlaceAtAnEdge};
use crate::scale::scale_of;
use app_program::AppProgram;
use canvas::Compositing;
use chooser::{Chooser, chooser_over, quit_also_under_a_menu};
use desk::Desk;
use hot_key::key_of_the_quick_terminal;
use notifier::{IDENTITY_OF_HANJI, Notifier, Whose};
use opener::opener_for;
use placing::{dots_now, open, place_a_new_window};
use refreshes::answers_after_a_refresh;
use taskbar::{discs_for, number_of_the_message_of_a_made_button};
use text_services::TextServices;

const TITLE: &str = "hanji";
const TIMER: usize = 1;
const MILLISECONDS_BETWEEN_TWO_TICKS: u32 = 500;
const OPENING_WITHOUT_AN_APP: OpeningOfTheWindow = OpeningOfTheWindow {
    fills_its_screen: false,
};
const OPTIONS_OF_THE_QUICK_TERMINAL: quick_terminal::Options = quick_terminal::Options {
    place: PlaceAtAnEdge {
        edge: Edge::Top,
        percent: 40.0,
    },
    hides_without_the_keyboard: true,
};

#[derive(Debug)]
pub enum Failure {
    NoFolder(io::Error),
    Refused(Error),
    NoCall(co::ERROR),
    NoWindow,
    NotPlaced(placing::Failure),
    Desk(desk::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFolder(cause) => {
                write!(formatter, "the folder of hanji was not found: {cause}")
            }
            Self::Refused(cause) => write!(formatter, "Windows gave no window to draw in: {cause}"),
            Self::NoCall(cause) => write!(formatter, "Windows refused a call: {cause}"),
            Self::NoWindow => formatter.write_str("the window was not found after it was made"),
            Self::NotPlaced(cause) => write!(formatter, "the window was not placed: {cause}"),
            Self::Desk(cause) => write!(formatter, "{cause}"),
        }
    }
}

impl From<placing::Failure> for Failure {
    fn from(cause: placing::Failure) -> Self {
        Self::NotPlaced(cause)
    }
}

impl From<Error> for Failure {
    fn from(cause: Error) -> Self {
        Self::Refused(cause)
    }
}

impl From<co::ERROR> for Failure {
    fn from(cause: co::ERROR) -> Self {
        Self::NoCall(cause)
    }
}

pub fn write_to_the_console_that_started_it() {
    if io::stdout().as_raw_handle().is_null() {
        AttachConsole(PidParent::Parent).unwrap_or_else(drop);
    }
}

pub fn serve(arguments: &[String]) -> Result<(), Failure> {
    let com = CoInitializeEx(co::COINIT::APARTMENTTHREADED | co::COINIT::DISABLE_OLE1DDE);
    let served = serve_the_window(arguments);
    drop(com);
    served
}

fn serve_the_window(arguments: &[String]) -> Result<(), Failure> {
    let compositing = Compositing::on_this_thread()?;
    let program = app_beside(&env::current_exe().map_err(Failure::NoFolder)?);
    let own_title = format!("{TITLE} {}", process::id());
    let (hand_over_the_desk, desks) = mpsc::channel();
    let (fail, failures) = mpsc::channel();
    let mut desk: Option<Desk> = None;
    let of_a_made_button = number_of_the_message_of_a_made_button();
    let window = Window::new(&own_title)
        .visible(false)
        .no_redirection_bitmap()
        .on_message(move |_, number, first, second| {
            let message = Message {
                number,
                first,
                second,
            };
            desk = desk.take().or_else(|| desks.try_recv().ok());
            let happening = of_a_made_button.map_or_else(
                || message.happening(),
                |number| message.happening_beside_a_made_button(number),
            );
            let is_done_by_the_desk = desk.is_some()
                && happening.is_some_and(|happening| {
                    matches!(
                        happening,
                        Happening::Paint
                            | Happening::TheScaleChanged { .. }
                            | Happening::ChosenInTheMenus(_)
                    )
                });
            if let Some(happening) = happening
                && let Some(Err(failure)) = desk.as_mut().map(|desk| desk.take(happening))
            {
                desk = None;
                fail.send(failure).unwrap_or_else(drop);
                quit_also_under_a_menu();
            }
            (is_done_by_the_desk || message.is_kept_from_the_menu_of_windows()).then_some(0)
        })
        .create()?;

    let own = titled(&own_title)?;
    let of_the_desk = titled(&own_title)?;
    let of_the_reader = titled(&own_title)?;
    let of_the_taskbar = titled(&own_title)?;
    let of_the_chooser = titled(&own_title)?;
    let of_the_text_services = titled(&own_title)?;
    own.SetWindowText(TITLE)?;
    let dots_of_an_inch = dots_now(&own)?;
    place_a_new_window(&own, scale_of(dots_of_an_inch))?;

    let (send, came) = mpsc::channel();
    let started = AppProgram::start((&program, arguments), send, move || wake(&of_the_reader));
    let (app, openings) = started.ok().unzip();
    let notifier = app.as_ref().map(|app| {
        let whose = Whose {
            identity: IDENTITY_OF_HANJI.to_owned(),
            run: process::id().to_string(),
        };
        Notifier::start(whose, app.line())
    });
    let line_to_the_notifier = notifier.as_ref().map(Notifier::line);
    let discs = app.as_ref().map(|_| discs_for(of_the_taskbar));
    let opener = app.as_ref().map(|app| opener_for(app.line()));
    let (asking, chooser) = app
        .as_ref()
        .map(|app| chooser_over(of_the_chooser, app.line()))
        .unzip();
    let answers = app.as_ref().map(|app| answers_after_a_refresh(app.line()));
    let canvas = compositing.canvas_over(&window)?;
    hand_over_the_desk
        .send(
            Desk::of((of_the_desk, dots_of_an_inch), (app, came), canvas)
                .with_the_answers(answers)
                .with_the_notifier(line_to_the_notifier)
                .with_the_discs(discs)
                .with_the_opener(opener)
                .with_the_asking(asking)
                .with_the_text_services(TextServices::over(of_the_text_services).ok()),
        )
        .unwrap_or_else(drop);
    own.SetTimer(TIMER, MILLISECONDS_BETWEEN_TWO_TICKS, None)?;
    let opening = openings.map_or(Some(OPENING_WITHOUT_AN_APP), |openings| {
        openings.recv().ok()
    });
    if let Some(opening) = opening {
        open(&own, opening)?;
    }
    let quick_terminal = quick_terminal::open_hidden(
        key_of_the_quick_terminal(),
        OPTIONS_OF_THE_QUICK_TERMINAL,
        &compositing,
    );

    turn_until_the_end(chooser.as_ref())?;
    drop(quick_terminal);
    failures
        .try_recv()
        .map_or(Ok(()), |failure| Err(Failure::Desk(failure)))
}

fn turn_until_the_end(chooser: Option<&Chooser>) -> Result<(), Failure> {
    Ok(run_with(|| {
        if let Some(chooser) = chooser {
            chooser.open_what_waits();
        }
        Ok(false)
    })?)
}

fn titled(title: &str) -> Result<HWND, Failure> {
    HWND::FindWindow(None, Some(title))?.ok_or(Failure::NoWindow)
}

fn wake(window: &HWND) {
    window.InvalidateRect(None, false).unwrap_or_else(drop);
}
