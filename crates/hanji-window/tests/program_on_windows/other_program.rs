#![cfg(test)]

use std::process;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use windows_window::{Window, WindowBuilder, pump};
use winsafe::{HWND, HwndPlace, POINT, SIZE, co};

use super::front::give_the_last_input_without_a_move_or_a_press;
use super::stage::wait_until;

const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;
const WM_SYSKEYDOWN: u32 = 0x0104;
const VK_RETURN: usize = 0x0D;
pub const VK_K: usize = 0x4B;
pub const VK_F5: usize = 0x74;
pub const VK_F12: usize = 0x7B;
const PAUSE: Duration = Duration::from_millis(5);
const LONGEST_WAIT_FOR_A_KEY: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Got {
    Enter,
    Key(usize),
    Letter(char),
}

pub struct OtherProgram {
    pub window: HWND,
    got: Receiver<Got>,
    end: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

fn got_by((number, first): (u32, usize)) -> Option<Got> {
    match number {
        WM_KEYDOWN | WM_SYSKEYDOWN => match first {
            VK_RETURN => Some(Got::Enter),
            VK_K | VK_F5 | VK_F12 => Some(Got::Key(first)),
            _ => None,
        },
        WM_CHAR => u8::try_from(first)
            .ok()
            .map(char::from)
            .filter(char::is_ascii_alphabetic)
            .map(Got::Letter),
        _ => None,
    }
}

fn turn_until_the_end(window: WindowBuilder, tell: Sender<Got>, end: &Receiver<()>) {
    let open = window
        .quit_on_close(false)
        .on_message(move |_, number, first, _| {
            if let Some(got) = got_by((number, first)) {
                tell.send(got).unwrap_or_else(drop);
            }
            None
        })
        .create()
        .unwrap();
    while end.try_recv() == Err(TryRecvError::Empty) {
        pump();
        thread::sleep(PAUSE);
    }
    drop(open);
}

impl OtherProgram {
    pub fn in_front(name: &str, place: (POINT, SIZE)) -> Self {
        Self::with_the_style(co::WS::OVERLAPPEDWINDOW, name, place)
    }

    pub fn in_front_without_a_frame(name: &str, place: (POINT, SIZE)) -> Self {
        Self::with_the_style(co::WS::POPUP, name, place)
    }

    fn with_the_style(style: co::WS, name: &str, (corner, size): (POINT, SIZE)) -> Self {
        let title = format!("another program {} {name}", process::id());
        let (tell, got) = mpsc::channel();
        let (end, ended) = mpsc::channel();
        let title_of_the_window = title.clone();
        let thread = thread::spawn(move || {
            let builder = Window::new(&title_of_the_window).style(style.raw());
            turn_until_the_end(builder, tell, &ended);
        });
        let mut found = None;
        wait_until(|| {
            found = HWND::FindWindow(None, Some(&title)).unwrap_or_default();
            found.as_ref().is_some_and(HWND::IsWindowVisible)
        });
        let window = found.unwrap();
        window.MoveWindow(corner, size, true).unwrap();
        let other = Self {
            window,
            got,
            end: Some(end),
            thread: Some(thread),
        };
        other.come_to_the_front();
        other
    }

    pub fn is_in_front(&self) -> bool {
        HWND::GetForegroundWindow().as_ref() == Some(&self.window)
    }

    pub fn come_to_the_front(&self) {
        assert!(wait_until(|| {
            give_the_last_input_without_a_move_or_a_press();
            self.window.SetForegroundWindow();
            self.is_in_front()
        }));
        self.stand_above_the_other_windows();
    }

    fn stand_above_the_other_windows(&self) {
        let above = HwndPlace::Place(co::HWND_PLACE::TOP);
        let in_its_place = co::SWP::NOMOVE | co::SWP::NOSIZE | co::SWP::NOACTIVATE;
        self.window
            .SetWindowPos(above, POINT::default(), SIZE::default(), in_its_place)
            .unwrap();
    }

    pub fn got_until(&self, last: char) -> Vec<Got> {
        let mut all = Vec::new();
        while all.last() != Some(&Got::Letter(last)) {
            let next = self.got.recv_timeout(LONGEST_WAIT_FOR_A_KEY);
            all.push(next.unwrap_or_else(|_| panic!("got only {all:?}")));
        }
        all
    }
}

impl Drop for OtherProgram {
    fn drop(&mut self) {
        drop(self.end.take());
        if let Some(thread) = self.thread.take() {
            thread.join().unwrap_or_default();
        }
    }
}
