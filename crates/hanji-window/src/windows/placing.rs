use std::fmt;
use std::num::{NonZeroU16, TryFromIntError};

use hanji_configuration::pipe::order::OpeningOfTheWindow;
use winsafe::prelude::Handle;
use winsafe::{
    GetCursorPos, GetStartupInfo, HDC, HMONITOR, HWND, HwndPlace, POINT, RECT, SIZE,
    WINDOWPLACEMENT, co,
};

use crate::bounds::{Bounds, FramedPicture};
use crate::extent::Extent;

const WAYS_TO_START_MINIMISED: [co::SW; 3] = [
    co::SW::SHOWMINIMIZED,
    co::SW::MINIMIZE,
    co::SW::SHOWMINNOACTIVE,
];

#[derive(Debug)]
pub enum Failure {
    NoScale,
    NoSize(TryFromIntError),
    Refused(co::ERROR),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoScale => formatter.write_str("the scale of the display was not told"),
            Self::NoSize(cause) => write!(formatter, "the window has no size: {cause}"),
            Self::Refused(cause) => write!(formatter, "Windows refused a call: {cause}"),
        }
    }
}

impl From<TryFromIntError> for Failure {
    fn from(cause: TryFromIntError) -> Self {
        Self::NoSize(cause)
    }
}

impl From<co::ERROR> for Failure {
    fn from(cause: co::ERROR) -> Self {
        Self::Refused(cause)
    }
}

fn bounds_of(edges: RECT) -> Bounds {
    Bounds {
        left: edges.left,
        top: edges.top,
        right: edges.right,
        bottom: edges.bottom,
    }
}

pub fn dots_now(window: &HWND) -> Result<NonZeroU16, Failure> {
    u16::try_from(window.GetDpiForWindow())
        .ok()
        .and_then(NonZeroU16::new)
        .ok_or(Failure::NoScale)
}

pub fn picture_now(window: &HWND) -> Result<Extent, Failure> {
    let picture = window.GetClientRect()?;
    Ok(Extent {
        width: u16::try_from(picture.right)?,
        height: u16::try_from(picture.bottom)?,
    })
}

fn framed_now(window: &HWND) -> Result<FramedPicture, Failure> {
    Ok(FramedPicture {
        bounds: bounds_of(window.GetWindowRect()?),
        picture: picture_now(window)?,
    })
}

fn room_beside_the_taskbar(window: &HWND) -> Result<Bounds, Failure> {
    let display = window.MonitorFromWindow(co::MONITOR::DEFAULTTONEAREST);
    Ok(bounds_of(display.GetMonitorInfo()?.rcWork))
}

pub struct Display {
    pub name: String,
    pub room: Bounds,
}

pub fn display_in_use() -> Result<Display, Failure> {
    let nearest = co::MONITOR::DEFAULTTONEAREST;
    let display = match HWND::GetForegroundWindow() {
        Some(in_front) => in_front.MonitorFromWindow(nearest),
        None => HMONITOR::MonitorFromPoint(GetCursorPos()?, nearest),
    };
    let told = display.GetMonitorInfo()?;
    Ok(Display {
        name: told.szDevice(),
        room: bounds_of(told.rcWork),
    })
}

pub fn has_a_display(name: &str) -> Result<bool, Failure> {
    let mut is_there = false;
    HDC::NULL.EnumDisplayMonitors(None, |display, _, _| {
        is_there |= display
            .GetMonitorInfo()
            .is_ok_and(|told| told.szDevice() == name);
        true
    })?;
    Ok(is_there)
}

fn corner_and_size(bounds: Bounds) -> (POINT, SIZE) {
    let corner = POINT {
        x: bounds.left,
        y: bounds.top,
    };
    let size = SIZE {
        cx: bounds.width(),
        cy: bounds.height(),
    };
    (corner, size)
}

fn place(window: &HWND, bounds: Bounds) -> Result<(), Failure> {
    let (corner, size) = corner_and_size(bounds);
    let flags = co::SWP::NOZORDER | co::SWP::NOACTIVATE;
    Ok(window.SetWindowPos(HwndPlace::None, corner, size, flags)?)
}

pub fn stand_on_top(window: &HWND, bounds: Bounds) -> Result<(), Failure> {
    let (corner, size) = corner_and_size(bounds);
    let on_top = HwndPlace::Place(co::HWND_PLACE::TOPMOST);
    Ok(window.SetWindowPos(on_top, corner, size, co::SWP::NOACTIVATE)?)
}

pub fn place_a_new_window(window: &HWND, scale: f32) -> Result<(), Failure> {
    let room = room_beside_the_taskbar(window)?;
    place(window, framed_now(window)?.opened_in(room, scale))
}

fn is_asked_to_start_minimised() -> bool {
    let start = GetStartupInfo();
    start.dwFlags.has(co::STARTF::USESHOWWINDOW)
        && WAYS_TO_START_MINIMISED.contains(&start.wShowWindow())
}

fn minimise_until_it_is_shown_maximised(window: &HWND) -> Result<(), Failure> {
    let mut placement = WINDOWPLACEMENT::default();
    window.GetWindowPlacement(&mut placement)?;
    placement.flags |= co::WPF::RESTORETOMAXIMIZED;
    placement.showCmd = co::SW::SHOWMINIMIZED;
    Ok(window.SetWindowPlacement(&placement)?)
}

pub fn open(window: &HWND, opening: OpeningOfTheWindow) -> Result<(), Failure> {
    if !opening.fills_its_screen {
        window.ShowWindow(co::SW::SHOWNORMAL);
    } else if is_asked_to_start_minimised() {
        minimise_until_it_is_shown_maximised(window)?;
    } else {
        window.ShowWindow(co::SW::SHOWMAXIMIZED);
    }
    Ok(())
}

pub fn put_back(window: &HWND, picture: Extent) -> Result<(), Failure> {
    let room = room_beside_the_taskbar(window)?;
    place(window, framed_now(window)?.put_back_in(room, picture))
}

pub fn keep_the_middle(window: &HWND, picture: Extent) -> Result<(), Failure> {
    let room = room_beside_the_taskbar(window)?;
    let bounds = framed_now(window)?.on_the_same_middle(picture, room);
    place(window, bounds)?;
    let with_the_frame_of_the_new_scale = framed_now(window)?;
    if with_the_frame_of_the_new_scale.picture == picture {
        return Ok(());
    }
    place(window, with_the_frame_of_the_new_scale.around(picture))
}
