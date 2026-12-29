#![cfg(test)]

use std::fs;

use hanji_configuration::pipe::told::Button;
use winsafe::{GetSystemMetrics, HWND, RECT, co};

use super::person::Person;
use super::picture::Picture;
use super::places::point_on_the_tab;
use super::sheet::{holds_the_sheet_nowhere, is_of_the_sheet, side_of_the_icon_in};
use super::taskbar::{Taskbar, has_a_disc};
use crate::buttons::click;
use crate::powershell::lines_of_powershell;
use crate::windows_of_a_process::visible_windows_of;

const SAYS_THAT_IT_WAITS_FOR_THE_PERSON: &str = "\x1b]7501;state=blocked\x1b\\";
const WAITS_FOR_15_SECONDS: &str = "ping -n 16 127.0.0.1 >nul";
const WM_GETTEXTLENGTH: u32 = 0x000E;
const WM_GETICON: u32 = 0x007F;
const SMALL_ICON: u32 = 0;
const LARGE_ICON: u32 = 1;
const FEWEST_DOTS_OF_A_PICTURE: usize = 100;

fn window_of(person: &Person) -> HWND {
    let windows = visible_windows_of(person.process_of_the_window());
    windows.into_iter().next().unwrap()
}

fn place_of_the_icon_in_the_title_bar(window: &HWND) -> RECT {
    let outside = window.GetWindowRect().unwrap();
    let frame = GetSystemMetrics(co::SM::CXSIZEFRAME) + GetSystemMetrics(co::SM::CXPADDEDBORDER);
    let left = outside.left + frame;
    let from_the_edge_to_the_icon = frame;
    RECT {
        left,
        top: outside.top,
        right: left + from_the_edge_to_the_icon + GetSystemMetrics(co::SM::CXSMICON),
        bottom: outside.top + frame + GetSystemMetrics(co::SM::CYCAPTION),
    }
}

fn answers_of(window: &HWND, questions: &[(u32, u32)]) -> Vec<String> {
    let handle = window.ptr().addr();
    let asked: Vec<String> = questions
        .iter()
        .map(|(message, first)| {
            format!("$user::SendMessageW([IntPtr]{handle}, {message}, [IntPtr]{first}, [IntPtr]0)")
        })
        .collect();
    lines_of_powershell(&format!(
        "$user = Add-Type -PassThru -Name User -Namespace Tests -MemberDefinition \
         '[DllImport(\"user32.dll\")] public static extern IntPtr SendMessageW(\
         IntPtr window, uint number, IntPtr first, IntPtr second);'; \
         {} | ForEach-Object {{ $_.ToInt64() }}",
        asked.join(", ")
    ))
}

#[test]
fn the_button_of_an_open_window_shows_the_sheet_with_the_sign() {
    let mut person = Person::at_the_keyboard("icon-on-the-taskbar");
    let taskbar = Taskbar::seen_by(&person);
    taskbar.until_it_shows("no light sheet", holds_the_sheet_nowhere);

    person.opens_hanji().until_it_shows_a_prompt();

    taskbar.until_it_shows("the icon of hanji", |picture| {
        side_of_the_icon_in(picture).is_some()
    });
}

#[test]
fn the_button_shows_the_whole_icon_again_after_the_disc_with_the_count_left_it() {
    let mut person = Person::at_the_keyboard("icon-after-the-disc");
    let words = person.stage.room.at("waits.txt");
    fs::write(&words, SAYS_THAT_IT_WAITS_FOR_THE_PERSON).unwrap();
    let taskbar = Taskbar::seen_by(&person);
    person.opens_hanji().until_it_shows_a_prompt();
    person.types_the_line(&format!(
        "{WAITS_FOR_15_SECONDS} & type {}",
        words.display()
    ));
    person.opens_a_tab(1);
    taskbar.until_it_shows("the disc with the count", has_a_disc);

    person.points_at(point_on_the_tab(0));
    click(Button::Left);
    person.until_the_shown_tab_is(0);

    taskbar.until_it_shows("the icon of hanji without a disc", |picture| {
        !has_a_disc(picture) && side_of_the_icon_in(picture).is_some()
    });
}

#[test]
fn the_title_bar_has_the_picture_of_windows_and_no_dot_of_the_sheet() {
    let mut person = Person::at_the_keyboard("icon-in-the-title-bar");
    person.opens_hanji().until_it_shows_a_prompt();
    person.picture_at_rest();
    assert!(person.is_at_the_window());

    let place = place_of_the_icon_in_the_title_bar(&window_of(&person));
    let picture = Picture::of(place, &person.stage.room.at("title-bar.bmp"));

    let colors = picture.most_used_colors();
    let (_, ground) = colors[0];
    assert!(
        picture.count(|color| color != ground) >= FEWEST_DOTS_OF_A_PICTURE,
        "the title bar has no picture: {colors:?}"
    );
    assert_eq!(picture.count(is_of_the_sheet), 0, "{colors:?}");
}

#[test]
fn the_window_gives_no_icon_when_windows_asks_it_for_one() {
    let mut person = Person::at_the_keyboard("asked-for-an-icon");
    person.opens_hanji().until_it_shows_a_prompt();
    let window = window_of(&person);
    let length_of_the_title = window.GetWindowText().unwrap().len().to_string();

    let answers = answers_of(
        &window,
        &[
            (WM_GETTEXTLENGTH, 0),
            (WM_GETICON, SMALL_ICON),
            (WM_GETICON, LARGE_ICON),
        ],
    );

    assert_eq!(answers, [length_of_the_title.as_str(), "0", "0"]);
}
