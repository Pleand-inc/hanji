mod app_program;
mod chooser;
mod clipboard;
mod desk;
mod explorer;
pub mod faces;
mod keyboard;
pub mod notifier;
mod opener;
pub mod painter;
mod placing;
mod pointer;
pub mod reason;
mod settings;
pub mod taskbar;

use std::env;
use std::fmt;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::process;
use std::sync::mpsc;

use windows_canvas::{GpuDevice, SwapChain};
use windows_core::Error;
use windows_window::{Window, run_with};
use winsafe::{AttachConsole, CoInitializeEx, HWND, PidParent, co};

use crate::happening::{Happening, Message};
use crate::missing_app::app_beside;
use app_program::AppProgram;
use chooser::{chooser_over, quit_also_under_a_menu};
use desk::{Canvases, Desk};
use notifier::{IDENTITY_OF_HANJI, Notifier, Whose};
use opener::opener_for;
use placing::{place_a_new_window, scale_now};
use taskbar::{discs_for, number_of_the_message_of_a_made_button};

const TITLE: &str = "hanji";
const TIMER: usize = 1;
const MILLISECONDS_BETWEEN_TWO_TICKS: u32 = 500;

#[derive(Debug)]
pub enum Failure {
    NoFolder(io::Error),
    Refused(Error),
    NoCall(co::ERROR),
    NoWindow,
    NoSize,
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
            Self::NoSize => formatter.write_str("the window has no size"),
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
    let program = app_beside(&env::current_exe().map_err(Failure::NoFolder)?);
    let own_title = format!("{TITLE} {}", process::id());
    let (hand_over_the_desk, desks) = mpsc::channel();
    let (fail, failures) = mpsc::channel();
    let mut desk: Option<Desk> = None;
    let of_a_made_button = number_of_the_message_of_a_made_button();
    let window = Window::new(&own_title)
        .visible(false)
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
                        Happening::Paint | Happening::TheScaleChanged { .. }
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
    own.SetWindowText(TITLE)?;
    let scale = scale_now(&own)?;
    place_a_new_window(&own, scale)?;

    let (send, came) = mpsc::channel();
    let app = AppProgram::start((&program, arguments), send, move || wake(&of_the_reader)).ok();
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
    let (hand_over_a_canvas, given) = mpsc::channel();
    let (lost, losses) = mpsc::channel();
    hand_over_a_canvas
        .send(canvas_for(&window)?)
        .unwrap_or_else(drop);
    let canvases = Canvases { given, lost };
    hand_over_the_desk
        .send(
            Desk::of((of_the_desk, scale), (app, came), canvases)
                .with_the_notifier(line_to_the_notifier)
                .with_the_discs(discs)
                .with_the_opener(opener)
                .with_the_asking(asking),
        )
        .unwrap_or_else(drop);
    own.SetTimer(TIMER, MILLISECONDS_BETWEEN_TWO_TICKS, None)?;
    own.ShowWindow(co::SW::SHOWNORMAL);

    let mut refused = Ok(());
    run_with(|| {
        if losses.try_recv().is_ok() {
            match canvas_for(&window) {
                Ok(canvas) => {
                    hand_over_a_canvas.send(canvas).unwrap_or_else(drop);
                    wake(&own);
                }
                Err(failure) => {
                    refused = Err(failure);
                    quit_also_under_a_menu();
                }
            }
        }
        if let Some(chooser) = &chooser {
            chooser.open_what_waits();
        }
        Ok(false)
    })?;
    refused?;
    failures
        .try_recv()
        .map_or(Ok(()), |failure| Err(Failure::Desk(failure)))
}

fn titled(title: &str) -> Result<HWND, Failure> {
    HWND::FindWindow(None, Some(title))?.ok_or(Failure::NoWindow)
}

fn wake(window: &HWND) {
    window.InvalidateRect(None, false).unwrap_or_else(drop);
}

fn canvas_for(window: &Window) -> Result<SwapChain, Failure> {
    let (width, height) = window.client_size();
    let (Ok(width), Ok(height)) = (u32::try_from(width), u32::try_from(height)) else {
        return Err(Failure::NoSize);
    };
    let device = GpuDevice::new_or_warp()?;
    Ok(device.create_swap_chain_for_window(window, width.max(1), height.max(1))?)
}
