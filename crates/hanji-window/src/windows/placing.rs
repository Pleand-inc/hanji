use std::fmt;
use std::num::{NonZeroU16, TryFromIntError};

use winsafe::{HWND, HwndPlace, POINT, RECT, SIZE, co};

use crate::bounds::{Bounds, FramedPicture};
use crate::extent::Extent;
use crate::scale::scale_of;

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

pub fn scale_now(window: &HWND) -> Result<f32, Failure> {
    u16::try_from(window.GetDpiForWindow())
        .ok()
        .and_then(NonZeroU16::new)
        .map(scale_of)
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

fn place(window: &HWND, bounds: Bounds) -> Result<(), Failure> {
    let corner = POINT {
        x: bounds.left,
        y: bounds.top,
    };
    let size = SIZE {
        cx: bounds.width(),
        cy: bounds.height(),
    };
    let flags = co::SWP::NOZORDER | co::SWP::NOACTIVATE;
    Ok(window.SetWindowPos(HwndPlace::None, corner, size, flags)?)
}

pub fn place_a_new_window(window: &HWND, scale: f32) -> Result<(), Failure> {
    let room = room_beside_the_taskbar(window)?;
    place(window, framed_now(window)?.opened_in(room, scale))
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
