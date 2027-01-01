use hanji_configuration::pipe::told::{Wheel, WheelUnit, WindowState};
use hanji_configuration::whole_numbers::nearest_whole;
use winsafe::guard::ReleaseCaptureGuard;
use winsafe::{
    GetCursorPos, GetTickCount64, HWND, POINT, PtInRect, TRACKMOUSEEVENT, TrackMouseEvent, co,
};

use super::keyboard::held_now;
use super::settings::{double_click, notch};
use crate::happening::OfTheMouse;
use crate::pixel::Pixel;
use crate::pointing::{Pointing, Seen};
use crate::said::Said;
use crate::wheel::{Notch, rows_that_fit};

pub struct Pointer {
    pointing: Pointing,
    capture: Option<ReleaseCaptureGuard>,
    notch: Notch,
    row_in_pixels: u16,
}

impl Pointer {
    #[must_use]
    pub fn of_a_new_window() -> Self {
        Self {
            pointing: Pointing::default(),
            capture: None,
            notch: notch(),
            row_in_pixels: 0,
        }
    }

    pub fn read_the_settings(&mut self) {
        self.notch = notch();
    }

    pub fn use_rows_of(&mut self, height_in_pixels: u16) {
        self.row_in_pixels = height_in_pixels;
    }

    pub fn take(
        &mut self,
        (happened, cover_that_heard): (OfTheMouse, Option<HWND>),
        (window, state): (&HWND, WindowState),
    ) -> Vec<Said> {
        let said = match happened {
            OfTheMouse::WillActivateBy(button) => {
                if !state.is_active {
                    self.pointing.await_the_press_that_activates(button);
                }
                Vec::new()
            }
            OfTheMouse::Pressed(button, pixel) => {
                if self.capture.is_none() {
                    self.capture = Some(window.SetCapture());
                }
                let seen = seen_now(pixel, state.scale);
                vec![self.pointing.press((button, seen), double_click())]
            }
            OfTheMouse::Released(button, pixel) => {
                let said = self.pointing.release(button, seen_now(pixel, state.scale));
                if !self.pointing.holds_a_button() {
                    self.capture = None;
                }
                said.into_iter().collect()
            }
            OfTheMouse::Moved(pixel) => {
                let seen = seen_now(pixel, state.scale);
                self.pointing.move_to(seen, state.is_active)
            }
            OfTheMouse::Turned { by, on_the_screen } => pixel_in(window, on_the_screen)
                .map(|pixel| self.turn(by, (pixel, state)))
                .into_iter()
                .collect(),
            OfTheMouse::Left if is_over_the_picture_of(window) => return Vec::new(),
            OfTheMouse::Left => return self.pointing.leave().into_iter().collect(),
        };
        let heard_by = cover_that_heard.or_else(|| window.GetAncestor(co::GA::ROOT));
        if let Some(heard_by) = heard_by {
            have_it_told_when_the_pointer_leaves(heard_by);
        }
        said
    }

    pub fn let_go(&mut self) -> Vec<Said> {
        self.capture = None;
        self.pointing.lose_the_mouse()
    }

    fn turn(&mut self, by: i16, (pixel, state): (Pixel, WindowState)) -> Said {
        let height_in_pixels = nearest_whole(state.size.height * state.scale);
        let rows = rows_that_fit(height_in_pixels, self.row_in_pixels);
        let point = pixel.in_points(state.scale);
        self.pointing.turn_the_wheel_at(point);
        Said::Wheel(Wheel {
            point,
            modifiers: held_now().told(),
            right: 0.0,
            down: self.notch.lines_of(by, rows),
            unit: WheelUnit::Lines,
        })
    }
}

fn seen_now(pixel: Pixel, scale: f32) -> Seen {
    Seen {
        pixel,
        scale,
        held: held_now(),
        milliseconds: GetTickCount64(),
    }
}

fn pixel_in(window: &HWND, on_the_screen: Pixel) -> Option<Pixel> {
    let on_the_screen = POINT {
        x: on_the_screen.x.into(),
        y: on_the_screen.y.into(),
    };
    let place = window.ScreenToClient(on_the_screen).ok()?;
    Some(Pixel {
        x: i16::try_from(place.x).ok()?,
        y: i16::try_from(place.y).ok()?,
    })
}

fn is_over_the_picture_of(window: &HWND) -> bool {
    let Ok(pointer) = GetCursorPos() else {
        return false;
    };
    let under_the_pointer =
        HWND::WindowFromPoint(pointer).and_then(|under| under.GetAncestor(co::GA::ROOT));
    let place = window.ScreenToClient(pointer);
    let picture = window.GetClientRect();
    under_the_pointer.as_ref() == Some(window)
        && picture.is_ok_and(|picture| place.is_ok_and(|place| PtInRect(picture, place)))
}

fn have_it_told_when_the_pointer_leaves(window: HWND) {
    let mut leaving = TRACKMOUSEEVENT::default();
    leaving.dwFlags = co::TME::LEAVE;
    leaving.hwndTrack = window;
    TrackMouseEvent(&mut leaving).unwrap_or_else(drop);
}
