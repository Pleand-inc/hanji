#![cfg(test)]

use std::path::PathBuf;

use winsafe::{AtomStr, HWND};

use super::person::Person;
use super::picture::{Picture, Rgb};
use crate::stage::wait_until;

const CLASS_OF_THE_TASKBAR: &str = "Shell_TrayWnd";
const RED_OF_THE_DISC: Rgb = Rgb(0xC4, 0x2B, 0x1C);
const LARGEST_DIFFERENCE: u8 = 12;
const FEWEST_DOTS_OF_THE_DISC: usize = 40;

pub struct Taskbar {
    file: PathBuf,
}

fn is_of_the_disc(Rgb(red, green, blue): Rgb) -> bool {
    let Rgb(of_red, of_green, of_blue) = RED_OF_THE_DISC;
    [(red, of_red), (green, of_green), (blue, of_blue)]
        .into_iter()
        .all(|(held, wanted)| held.abs_diff(wanted) <= LARGEST_DIFFERENCE)
}

pub fn has_a_disc(taskbar: &Picture) -> bool {
    taskbar.count(is_of_the_disc) >= FEWEST_DOTS_OF_THE_DISC
}

impl Taskbar {
    pub fn seen_by(person: &Person) -> Self {
        Self {
            file: person.stage.room.at("taskbar.bmp"),
        }
    }

    fn picture(&self) -> Picture {
        let class = AtomStr::from_str(CLASS_OF_THE_TASKBAR);
        let taskbar = HWND::FindWindow(Some(class), None).unwrap().unwrap();
        assert!(taskbar.IsWindowVisible(), "the taskbar is hidden");
        Picture::of(taskbar.GetWindowRect().unwrap(), &self.file)
    }

    pub fn until_it_shows(&self, what: &str, is_so: impl Fn(&Picture) -> bool) {
        wait_until(what, || is_so(&self.picture()));
    }
}
