mod app_program;
mod canvas;
mod chooser;
mod clipboard;
mod covers;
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
mod questions;
mod quick_terminal;
mod quick_terminal_at_need;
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
use std::path::PathBuf;
use std::process::{self, ExitCode};
use std::sync::mpsc::{self, Receiver, Sender};

use hanji_configuration::pipe::order::OpeningOfTheWindow;
use windows_core::Error;
use windows_window::{Window, run_with};
use winsafe::{AttachConsole, CoInitializeEx, HWND, PidParent, co};

use crate::both_windows::{OtherWindow, WindowOfHanji};
use crate::happening::{Happening, Message};
use crate::missing_app::{MissingApp, app_beside};
use crate::scale::scale_of;
use app_program::{AppProgram, run_without_a_window};
use canvas::Compositing;
use chooser::{Chooser, quit_also_under_a_menu};
use covers::{Covers, serve_with_covers};
use desk::{Desk, WindowToServe};
use notifier::{IDENTITY_OF_HANJI, NAME_OF_HANJI, Notifier, Whose};
use placing::{dots_now, open, place_a_new_window};
use quick_terminal_at_need::QuickTerminalAtNeed;
use taskbar::{discs_for, number_of_the_message_of_a_made_button};
use text_services::TextServices;

const TITLE: &str = "hanji";
const TIMER: usize = 1;
const MILLISECONDS_BETWEEN_TWO_TICKS: u32 = 500;
const OPENING_WITHOUT_AN_APP: OpeningOfTheWindow = OpeningOfTheWindow {
    fills_its_screen: false,
};

#[derive(Debug)]
pub enum Failure {
    NoFolder(io::Error),
    Refused(Error),
    NoCall(co::ERROR),
    NoWindow,
    NotPlaced(placing::Failure),
    Desk(desk::Failure),
    NoCovers(covers::Failure),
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
            Self::NoCovers(cause) => write!(formatter, "{cause}"),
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

pub fn let_the_app_start_the_holder(word: &str) -> ExitCode {
    let started = env::current_exe().and_then(|own| run_without_a_window(&app_beside(&own), word));
    if started.is_ok_and(|status| status.success()) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

pub fn serve(arguments: &[String]) -> Result<(), Failure> {
    let com = CoInitializeEx(co::COINIT::APARTMENTTHREADED | co::COINIT::DISABLE_OLE1DDE);
    let served = serve_the_window(arguments);
    drop(com);
    served
}

struct MainWindow {
    window: Window,
    title: String,
    hand_over_the_desk: Sender<Desk>,
    failures: Receiver<desk::Failure>,
    compositing: Compositing,
}

fn serve_the_window(arguments: &[String]) -> Result<(), Failure> {
    let made = new_main_window()?;
    let arguments = arguments.to_vec();
    serve_with_covers(move |covers| serve_in(&made, covers, &arguments))
        .map_err(Failure::NoCovers)?
}

fn new_main_window() -> Result<MainWindow, Failure> {
    let compositing = Compositing::on_this_thread()?;
    let title = format!("{TITLE} {}", process::id());
    let (hand_over_the_desk, desks) = mpsc::channel();
    let (fail, failures) = mpsc::channel();
    let mut desk: Option<Desk> = None;
    let of_a_made_button = number_of_the_message_of_a_made_button();
    let window = Window::new(&title)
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
            if message.ends_the_window()
                && let Some(desk) = &desk
            {
                desk.give_the_covers_back();
            }
            let taken = desk.as_mut().map(|desk| {
                desk.take_what_the_covers_heard()?;
                happening.map_or(Ok(()), |happening| desk.take(happening))
            });
            if let Some(Err(failure)) = taken {
                desk = None;
                fail.send(failure).unwrap_or_else(drop);
                quit_also_under_a_menu();
            }
            (is_done_by_the_desk || message.is_kept_from_the_menu_of_windows()).then_some(0)
        })
        .create()?;
    Ok(MainWindow {
        window,
        title,
        hand_over_the_desk,
        failures,
        compositing,
    })
}

fn serve_in(
    made: &MainWindow,
    [covers, covers_of_the_quick_terminal]: [Covers; 2],
    arguments: &[String],
) -> Result<(), Failure> {
    let program = app_beside(&env::current_exe().map_err(Failure::NoFolder)?);
    let own = titled(&made.title)?;
    let of_the_desk = titled(&made.title)?;
    let of_the_reader = titled(&made.title)?;
    let of_the_taskbar = titled(&made.title)?;
    let of_the_chooser = titled(&made.title)?;
    let of_the_text_services = titled(&made.title)?;
    own.SetWindowText(TITLE)?;
    let dots_of_an_inch = dots_now(&own)?;
    place_a_new_window(&own, scale_of(dots_of_an_inch))?;

    let (send, came) = mpsc::channel();
    let started = AppProgram::start((&program, arguments), send, move || wake(&of_the_reader));
    let (app, openings) = started.ok().unzip();
    let app = app.ok_or(MissingApp::HasNoFile);
    let notifier = app.as_ref().ok().map(notifier_for);
    let line_to_the_notifier = notifier.as_ref().map(Notifier::line);
    let discs = app.as_ref().ok().map(|_| discs_for(of_the_taskbar));
    let [seen_from_the_main_window, seen_from_the_quick_terminal] =
        OtherWindow::of_each_of_both(arguments);
    let (to_the_quick_terminal, asked) = mpsc::channel();
    let to_the_main_app = app.as_ref().ok().map(AppProgram::line);
    let mut desk_to_hand_over = Desk::of(WindowToServe {
        window: of_the_desk,
        dots_of_an_inch,
        canvas: made.compositing.canvas_over(&made.window)?,
        own: WindowOfHanji::Main,
        other: seen_from_the_main_window,
        to_the_quick_terminal: to_the_quick_terminal.clone(),
        covers: covers.moved_into(&own)?,
    })
    .with_the_notifier(line_to_the_notifier)
    .with_the_discs(discs)
    .with_the_text_services(TextServices::over(of_the_text_services).ok());
    let chooser = desk_to_hand_over.begin_with((app, came), Some(of_the_chooser));
    made.hand_over_the_desk
        .send(desk_to_hand_over)
        .unwrap_or_else(drop);
    own.SetTimer(TIMER, MILLISECONDS_BETWEEN_TWO_TICKS, None)?;
    open_as_asked(&own, openings)?;
    let (hand_over_a_chooser, choosers) = mpsc::channel();
    let surroundings = quick_terminal::Surroundings {
        program_of_the_app: program,
        arguments_of_hanji: arguments.to_vec(),
        main_window: own,
        to_the_main_app: to_the_main_app.clone(),
        choosers: hand_over_a_chooser,
        to_the_quick_terminal,
    };
    let quick_terminal = QuickTerminalAtNeed {
        asked,
        to_the_main_app,
        options: None,
        not_opened_yet: Some((
            surroundings,
            seen_from_the_quick_terminal,
            covers_of_the_quick_terminal,
        )),
        opened: None,
    };

    let choosers = (chooser.as_ref(), &choosers);
    turn_until_the_end(choosers, quick_terminal, &made.compositing)?;
    made.failures
        .try_recv()
        .map_or(Ok(()), |failure| Err(Failure::Desk(failure)))
}

fn open_as_asked(
    window: &HWND,
    openings: Option<Receiver<OpeningOfTheWindow>>,
) -> Result<(), Failure> {
    let opening = openings.map_or(Some(OPENING_WITHOUT_AN_APP), |openings| {
        openings.recv().ok()
    });
    if let Some(opening) = opening {
        open(window, opening)?;
    }
    Ok(())
}

fn notifier_for(app: &AppProgram) -> Notifier {
    let whose = Whose {
        identity: IDENTITY_OF_HANJI.to_owned(),
        run: process::id().to_string(),
        folder_of_the_picture: env::var_os("LOCALAPPDATA")
            .map(|folder| PathBuf::from(folder).join(NAME_OF_HANJI)),
    };
    Notifier::start(whose, app.line())
}

fn turn_until_the_end(
    (of_the_main_window, of_the_quick_terminal): (Option<&Chooser>, &Receiver<Option<Chooser>>),
    mut quick_terminal: QuickTerminalAtNeed,
    compositing: &Compositing,
) -> Result<(), Failure> {
    let mut in_the_quick_terminal = None;
    Ok(run_with(|| {
        quick_terminal.do_what_was_asked(compositing);
        if let Some(latest) = of_the_quick_terminal.try_iter().last() {
            in_the_quick_terminal = latest;
        }
        for chooser in of_the_main_window.into_iter().chain(&in_the_quick_terminal) {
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
