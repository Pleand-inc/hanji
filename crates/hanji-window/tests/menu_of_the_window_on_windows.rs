#![cfg(windows)]
#![cfg(test)]

#[path = "program_on_windows/buttons.rs"]
mod buttons;
#[path = "program_on_windows/fonts.rs"]
mod fonts;
#[path = "program_on_windows/front.rs"]
mod front;
#[path = "program_on_windows/mouse.rs"]
mod mouse;
#[path = "program_on_windows/open_menus.rs"]
mod open_menus;
#[path = "program_on_windows/orders.rs"]
mod orders;
#[path = "program_on_windows/pictures.rs"]
mod pictures;
#[path = "program_on_windows/powershell.rs"]
mod powershell;
#[path = "program_on_windows/stage.rs"]
mod stage;
#[path = "program_on_windows/strokes.rs"]
mod strokes;
#[path = "program_on_windows/windows_of_a_process.rs"]
mod windows_of_a_process;

use std::fs;
use std::process::{Child, Command};

use hanji_configuration::pipe::order::{Act, LineToChoose, Menu, MenuEntry, MenuLine, Order};
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{Button, Modifier, Modifiers, Told};
use winsafe::{HWND, POINT, SIZE, co};

use buttons::click;
use fonts::families_told_to;
use front::alone_at_the_keyboard;
use mouse::PictureOnTheScreen;
use open_menus::{PLAIN, lines_of_the_menu};
use orders::send;
use pictures::{until_a_picture_is_drawn, use_a_font};
use stage::{Stage, wait_until};
use strokes::{strike, strike_the_extended};
use windows_of_a_process::visible_windows_of;

const A: u16 = 0x1E;
const ALT: u16 = 0x38;
const SPACE: u16 = 0x39;
const ENTER: u16 = 0x1C;
const ESCAPE: u16 = 0x01;
const UP_ARROW: u16 = 0x48;
const GREY: u32 = 1;
const CHECKED: u32 = 8;
const CLASS_OF_A_MENU: &str = "#32768";
const CORNER: POINT = POINT { x: 200, y: 60 };
const SIZE_OF_THE_WINDOW: SIZE = SIZE { cx: 400, cy: 400 };
const PLACE_ON_THE_TITLE_BAR: (i32, i32) = (150, -12);
const PLACE_ON_THE_ICON: (i32, i32) = (10, -14);
const STEPS_FROM_BELOW_TO_THE_MINIMISING: usize = 5;
const ITEM_OF_ANOTHER_PROGRAM: &str = "항상 위에";
const LISTENER_TO_THE_KEYS: &str = r#"
Add-Type -ReferencedAssemblies System.Windows.Forms -TypeDefinition '
using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows.Forms;
public static class Keys {
  public delegate IntPtr Hook(int code, IntPtr message, IntPtr key);
  [DllImport("user32.dll")] static extern IntPtr SetWindowsHookEx(int kind, Hook hook, IntPtr module, uint thread);
  [DllImport("user32.dll")] static extern IntPtr CallNextHookEx(IntPtr hook, int code, IntPtr message, IntPtr key);
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern IntPtr GetModuleHandle(string name);
  static Hook kept;
  public static void Listen(string folder) {
    kept = (code, message, key) => {
      int kind = (int)message;
      File.AppendAllText(Path.Combine(folder, "keys"), (kind == 0x101 || kind == 0x105 ? "up " : "down ") + Marshal.ReadInt32(key) + "\n");
      return CallNextHookEx(IntPtr.Zero, code, message, key);
    };
    if (SetWindowsHookEx(13, kept, GetModuleHandle(null), 0) != IntPtr.Zero) File.WriteAllText(Path.Combine(folder, "listens"), "");
    Application.Run();
  }
}'
[Keys]::Listen($env:FOLDER_OF_THE_KEYS)
"#;

type EndOfTheMenus = fn(&Stage);

struct Listener {
    powershell: Child,
}

impl Listener {
    fn beside(stage: &Stage) -> Self {
        let powershell = Command::new("powershell.exe")
            .args(["-NoProfile", "-Command", LISTENER_TO_THE_KEYS])
            .env("FOLDER_OF_THE_KEYS", &stage.folder)
            .spawn()
            .unwrap();
        let listener = Self { powershell };
        assert!(wait_until(|| stage.folder.join("listens").exists()));
        listener
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.powershell.kill().unwrap_or_default();
        self.powershell.wait().map_or_default(drop);
    }
}

fn entry(number: u32, title: &str) -> MenuEntry {
    MenuEntry {
        number,
        title: title.to_owned(),
        key: String::new(),
        modifiers: Modifiers::default(),
        is_checked: false,
        is_enabled: true,
    }
}

fn menu(title: &str, lines: Vec<MenuLine>) -> Menu {
    Menu {
        title: title.to_owned(),
        lines,
    }
}

fn menus_in_their_states() -> Vec<Menu> {
    let checked = MenuEntry {
        key: "c".to_owned(),
        modifiers: Modifiers::of(&[Modifier::Command]),
        is_checked: true,
        ..entry(3, "A&B")
    };
    let turned_off = MenuEntry {
        is_enabled: false,
        ..entry(4, "꺼짐")
    };
    vec![
        menu(
            "R&D",
            vec![
                MenuLine::Entry(checked),
                MenuLine::Separator,
                MenuLine::Entry(turned_off),
            ],
        ),
        menu("보기", vec![MenuLine::Entry(entry(5, "글자 크게"))]),
    ]
}

fn open_menus_of(stage: &Stage) -> Vec<HWND> {
    visible_windows_of(stage.hanji.id())
        .into_iter()
        .filter(|window| window.GetClassName().unwrap_or_default() == CLASS_OF_A_MENU)
        .collect()
}

fn front_one_of_the_open_menus(stage: &Stage, awaited: usize) -> HWND {
    let mut open = Vec::new();
    let are_open = wait_until(|| {
        open = open_menus_of(stage);
        open.len() == awaited
    });
    assert!(are_open, "{} menus are open", open.len());
    open.remove(0)
}

fn until_no_menu_is_open(stage: &Stage) {
    assert!(wait_until(|| open_menus_of(stage).is_empty()));
}

fn strike_alt_with_space() {
    strokes::send(ALT, co::KEYEVENTF::SCANCODE);
    strike(SPACE);
    strokes::send(ALT, co::KEYEVENTF::SCANCODE | co::KEYEVENTF::KEYUP);
}

fn menu_on_alt_with_space(stage: &Stage) -> HWND {
    strike_alt_with_space();
    front_one_of_the_open_menus(stage, 1)
}

fn go_up_and_enter(steps: usize) {
    for _ in 0..steps {
        strike_the_extended(UP_ARROW);
    }
    strike(ENTER);
}

fn last_texts_of(menu: &HWND, count: usize) -> Vec<String> {
    let mut texts: Vec<String> = lines_of_the_menu(menu)
        .into_iter()
        .map(|(_, text)| text)
        .collect();
    texts.split_off(texts.len().checked_sub(count).unwrap())
}

fn gives_the_menus(stage: &Stage, menus: Vec<Menu>, number_of_a_picture: u32) {
    send(stage, &Order::ShowMenus(menus));
    until_a_picture_is_drawn(stage, number_of_a_picture);
}

fn is_a_chosen_item(told: &Told) -> bool {
    matches!(told, Told::Chosen(_))
}

#[test]
fn the_menus_stand_below_the_items_of_windows_and_an_item_is_told_when_it_is_chosen() {
    alone_at_the_keyboard("menus-of-the-app", |stage| {
        use_a_font(stage);
        gives_the_menus(stage, menus_in_their_states(), 1);
        let window = PictureOnTheScreen::of_the_window(stage).window;
        assert!(window.GetMenu().is_none());
        let opened = menu_on_alt_with_space(stage);
        let texts = last_texts_of(&opened, 4);
        assert!(texts[0].ends_with("Alt+F4"), "{texts:?}");
        assert_eq!(texts[1..], ["", "R&&D", "보기"]);

        go_up_and_enter(2);
        let of_the_app = front_one_of_the_open_menus(stage, 2);
        let awaited = [(CHECKED, "A&&B\tCtrl+Shift+C"), (GREY, ""), (GREY, "꺼짐")];
        assert_eq!(
            lines_of_the_menu(&of_the_app),
            awaited.map(|(state, text)| (state, text.to_owned()))
        );
        strike(ENTER);
        let chosen = stage.last_told(|told| {
            let Told::Chosen(number) = told else {
                return None;
            };
            Some(number)
        });
        assert_eq!(chosen, 3);
        let told = stage.told();
        let is_of_the_keys = |told: &Told| matches!(told, Told::Key(_) | Told::Text(_));
        assert!(!told.iter().any(is_of_the_keys), "{told:?}");
    });
}

#[test]
fn the_title_bar_and_the_icon_in_it_open_the_menu_with_the_menus_of_the_app() {
    alone_at_the_keyboard("menus-on-the-title-bar", |stage| {
        let picture = PictureOnTheScreen::of_the_window_moved_to(stage, CORNER, SIZE_OF_THE_WINDOW);
        use_a_font(stage);
        gives_the_menus(stage, menus_in_their_states(), 1);
        let clicks = [
            (PLACE_ON_THE_TITLE_BAR, Button::Right),
            (PLACE_ON_THE_ICON, Button::Left),
        ];
        for (place, button) in clicks {
            picture.point_at(place);
            click(button);
            let opened = front_one_of_the_open_menus(stage, 1);
            assert_eq!(last_texts_of(&opened, 3), ["", "R&&D", "보기"]);
            strike(ESCAPE);
            until_no_menu_is_open(stage);
        }
    });
}

#[test]
fn other_menus_wait_for_the_end_of_an_open_menu_and_take_the_place_of_the_earlier_ones() {
    alone_at_the_keyboard("other-menus", |stage| {
        use_a_font(stage);
        gives_the_menus(stage, menus_in_their_states(), 1);
        let opened = menu_on_alt_with_space(stage);
        let before = lines_of_the_menu(&opened);

        let others = vec![menu("편집", vec![MenuLine::Entry(entry(6, "복사"))])];
        gives_the_menus(stage, others, 2);
        assert_eq!(lines_of_the_menu(&opened), before);
        strike(ESCAPE);
        until_no_menu_is_open(stage);

        let after = lines_of_the_menu(&menu_on_alt_with_space(stage));
        let count_of_windows = before.len().checked_sub(3).unwrap();
        assert_eq!(after[..count_of_windows], before[..count_of_windows]);
        assert_eq!(
            after[count_of_windows..],
            [(GREY, ""), (PLAIN, "편집")].map(|(state, text)| (state, text.to_owned()))
        );
    });
}

fn another_program_adds_an_item(window: &HWND) {
    let handle = window.ptr().addr();
    let answer = powershell::lines_of_powershell(&format!(
        "$user = Add-Type -PassThru -Name User -Namespace Tests -MemberDefinition \
         '[DllImport(\"user32.dll\")] \
         public static extern IntPtr GetSystemMenu(IntPtr window, bool puts_back); \
         [DllImport(\"user32.dll\", CharSet = CharSet.Unicode)] \
         public static extern bool AppendMenu(IntPtr menu, uint state, UIntPtr number, string text);'; \
         $user::AppendMenu($user::GetSystemMenu([IntPtr]{handle}, $false), 0, [UIntPtr]::new(48), '{ITEM_OF_ANOTHER_PROGRAM}')"
    ));
    assert_eq!(answer, ["True"]);
}

#[test]
fn an_item_that_another_program_added_goes_with_the_earlier_menus() {
    alone_at_the_keyboard("item-of-another-program", |stage| {
        use_a_font(stage);
        gives_the_menus(stage, menus_in_their_states(), 1);
        another_program_adds_an_item(&PictureOnTheScreen::of_the_window(stage).window);
        let with_it = menu_on_alt_with_space(stage);
        assert_eq!(last_texts_of(&with_it, 1), [ITEM_OF_ANOTHER_PROGRAM]);
        strike(ESCAPE);
        until_no_menu_is_open(stage);

        gives_the_menus(stage, menus_in_their_states(), 2);
        let texts = last_texts_of(&menu_on_alt_with_space(stage), 4);
        assert!(texts[0].ends_with("Alt+F4"), "{texts:?}");
        assert_eq!(texts[1..], ["", "R&&D", "보기"]);
    });
}

#[test]
fn the_fonts_are_told_under_the_open_menu_of_the_window() {
    alone_at_the_keyboard("fonts-under-the-menu-of-the-window", |stage| {
        menu_on_alt_with_space(stage);
        assert_ne!(families_told_to(stage), Vec::<String>::new());
        assert_eq!(open_menus_of(stage).len(), 1);
    });
}

fn ordered_menu() -> Order {
    Order::OpenAMenu {
        number: 7,
        point: Point { x: 60.0, y: 80.0 },
        lines: vec![LineToChoose::Item("이름 바꾸기".to_owned())],
    }
}

#[test]
fn a_menu_that_the_app_orders_opens_after_the_menu_of_the_window_ended() {
    alone_at_the_keyboard("ordered-under-the-menu-of-the-window", |stage| {
        use_a_font(stage);
        let of_the_window = lines_of_the_menu(&menu_on_alt_with_space(stage));
        send(stage, &ordered_menu());
        until_a_picture_is_drawn(stage, 1);
        let open = front_one_of_the_open_menus(stage, 1);
        assert_eq!(lines_of_the_menu(&open), of_the_window);

        strike(ESCAPE);
        let mut open = Vec::new();
        let is_the_ordered_one = wait_until(|| {
            open = open_menus_of(stage).iter().map(lines_of_the_menu).collect();
            open == [[(PLAIN, "이름 바꾸기".to_owned())]]
        });
        assert!(
            is_the_ordered_one,
            "open: {open:?}, told: {:?}",
            stage.told()
        );
    });
}

fn last_letter_told_to(stage: &Stage) -> String {
    stage.last_told(|told| {
        let Told::Key(key) = told else {
            return None;
        };
        (!key.text.is_empty()).then_some(key.text)
    })
}

#[test]
fn alt_alone_opens_no_menu_and_the_next_letter_is_told() {
    alone_at_the_keyboard("alt-alone", |stage| {
        strike(ALT);
        strike(A);
        assert_eq!(last_letter_told_to(stage), "a");
        assert_eq!(open_menus_of(stage).len(), 0);
    });
}

fn opens_the_first_menu_of_the_app(stage: &Stage) {
    menu_on_alt_with_space(stage);
    go_up_and_enter(2);
    front_one_of_the_open_menus(stage, 2);
}

fn leaves_both_menus(stage: &Stage) {
    opens_the_first_menu_of_the_app(stage);
    strike(ESCAPE);
    front_one_of_the_open_menus(stage, 1);
    strike(ESCAPE);
}

fn chooses_an_item_of_the_app(stage: &Stage) {
    opens_the_first_menu_of_the_app(stage);
    strike(ENTER);
}

fn leaves_an_ordered_menu(stage: &Stage) {
    send(stage, &ordered_menu());
    front_one_of_the_open_menus(stage, 1);
    strike(ESCAPE);
}

fn chooses_in_an_ordered_menu(stage: &Stage) {
    send(stage, &ordered_menu());
    front_one_of_the_open_menus(stage, 1);
    go_up_and_enter(1);
}

#[test]
fn the_first_letter_after_the_last_open_menu_is_told() {
    let ways: [EndOfTheMenus; 4] = [
        leaves_both_menus,
        chooses_an_item_of_the_app,
        leaves_an_ordered_menu,
        chooses_in_an_ordered_menu,
    ];
    for ends_the_menus in ways {
        alone_at_the_keyboard("letter-after-the-menu", |stage| {
            use_a_font(stage);
            gives_the_menus(stage, menus_in_their_states(), 1);
            ends_the_menus(stage);
            until_no_menu_is_open(stage);
            strike(A);
            assert_eq!(last_letter_told_to(stage), "a");
        });
    }
}

#[test]
fn the_alt_that_opened_the_menu_is_told_as_let_go() {
    alone_at_the_keyboard("alt-of-the-menu", |stage| {
        menu_on_alt_with_space(stage);
        strike(ESCAPE);
        until_no_menu_is_open(stage);
        let held = stage.last_told(|told| {
            let Told::ModifierKey(key) = told else {
                return None;
            };
            Some(key.modifiers_after_it)
        });
        assert_eq!(held, Modifiers::default());
    });
}

#[test]
fn an_item_of_windows_does_what_it_does_in_each_window() {
    alone_at_the_keyboard("item-of-windows", |stage| {
        let window = PictureOnTheScreen::of_the_window(stage).window;
        use_a_font(stage);
        gives_the_menus(stage, menus_in_their_states(), 1);
        menu_on_alt_with_space(stage);
        go_up_and_enter(STEPS_FROM_BELOW_TO_THE_MINIMISING);
        assert!(wait_until(|| window.IsIconic()));
        let told = stage.told();
        assert!(!told.iter().any(is_a_chosen_item), "{told:?}");
    });
}

#[test]
fn hanji_ends_with_the_app_under_the_open_menu_of_the_window() {
    alone_at_the_keyboard("app-ends-under-the-menu-of-the-window", |stage| {
        menu_on_alt_with_space(stage);
        fs::write(stage.folder.join("end"), "").unwrap();
        let process = stage.hanji.id();
        assert!(wait_until(|| visible_windows_of(process).is_empty()));
    });
}

#[test]
fn the_order_to_list_the_emoji_strikes_the_windows_key_with_the_period() {
    alone_at_the_keyboard("emoji", |stage| {
        let listener = Listener::beside(stage);
        send(stage, &Order::Act(Act::ListTheEmoji));
        let keys = stage.folder.join("keys");
        let mut struck = String::new();
        wait_until(|| {
            struck = fs::read_to_string(&keys).unwrap_or_default();
            struck.ends_with("up 91\n")
        });
        assert_eq!(struck, "down 91\ndown 190\nup 190\nup 91\n");
        drop(listener);
    });
}

#[test]
fn an_emoji_of_two_halves_is_told_once_as_one_text() {
    alone_at_the_keyboard("emoji-of-two-halves", |stage| {
        for half in "😀".encode_utf16() {
            strokes::send(half, co::KEYEVENTF::UNICODE);
            strokes::send(half, co::KEYEVENTF::UNICODE | co::KEYEVENTF::KEYUP);
        }
        strike(ENTER);
        stage.last_told(|told| matches!(told, Told::Key(_)).then_some(()));
        let mut told = stage.told();
        told.retain(|told| matches!(told, Told::Text(_)));
        assert_eq!(told, [Told::Text("😀".to_owned())]);
    });
}
