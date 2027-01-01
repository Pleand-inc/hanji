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
use std::path::{self, PathBuf};
use std::thread;
use std::time::Duration;

use hanji_configuration::pipe::order::{FolderPanel, LineToChoose, Order};
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{Button, Modifier, Modifiers, Told};
use winsafe::{GetSystemMetrics, HWND, POINT, SIZE, co};

use buttons::{click, press, release};
use fonts::families_told_to;
use front::alone_at_the_keyboard;
use mouse::PictureOnTheScreen;
use open_menus::{PLAIN, lines_of_the_menu};
use orders::{send, send_the_bytes};
use pictures::{until_a_picture_is_drawn, use_a_font};
use powershell::lines_of_powershell;
use stage::{Stage, wait_until};
use strokes::{strike, strike_the_extended};
use windows_of_a_process::visible_windows_of;

const GREY: u32 = 1;
const A: u16 = 0x1E;
const CONTROL: u16 = 0x1D;
const ENTER: u16 = 0x1C;
const ESCAPE: u16 = 0x01;
const DOWN_ARROW: u16 = 0x50;
const CLASS_OF_A_MENU: &str = "#32768";
const CLASS_OF_A_DIALOG: &str = "#32770";
const CORNER: POINT = POINT { x: 200, y: 20 };
const SIZE_OF_THE_WINDOW: SIZE = SIZE { cx: 400, cy: 400 };
const PLACE: (i32, i32) = (60, 80);
const POINT_OF_THE_PLACE: Point = Point { x: 60.0, y: 80.0 };
const POINT_NEAR_THE_LOWER_RIGHT_CORNER: Point = Point { x: 370.0, y: 350.0 };
const PLACE_BESIDE_THE_MENU: (i32, i32) = (20, 40);
const PLACE_IN_THE_FIRST_ITEM: (i32, i32) = (80, 94);
const TIME_IN_WHICH_IT_WOULD_CLOSE: Duration = Duration::from_millis(500);
const TEXT_OF_THE_PANEL: &str = "새 탭을 열 폴더를 골라 주세요";
const BUTTON_OF_THE_PANEL: &str = "열기";

fn item(text: &str) -> LineToChoose {
    LineToChoose::Item(text.to_owned())
}

fn menu_at(point: Point, number: u32) -> Order {
    Order::OpenAMenu {
        number,
        point,
        lines: vec![
            item("이름 바꾸기"),
            item("R&D\t폴더"),
            LineToChoose::Separator,
            item("탭 닫기"),
        ],
    }
}

fn menu(number: u32) -> Order {
    menu_at(POINT_OF_THE_PLACE, number)
}

fn panel(number: u32, begins_at: String) -> Order {
    Order::OpenTheFolderPanel(FolderPanel {
        number,
        text: TEXT_OF_THE_PANEL.to_owned(),
        button: BUTTON_OF_THE_PANEL.to_owned(),
        begins_at,
    })
}

fn window_of(stage: &Stage, class: &str) -> Option<HWND> {
    visible_windows_of(stage.hanji.id())
        .into_iter()
        .find(|window| window.GetClassName().unwrap_or_default() == class)
}

fn window_that_opened(stage: &Stage, class: &str) -> HWND {
    let mut window = None;
    wait_until(|| {
        window = window_of(stage, class);
        window.is_some()
    });
    window.unwrap_or_else(|| panic!("no window of {class}, told {:?}", stage.told()))
}

fn menu_on_the_order(stage: &Stage, number: u32) -> HWND {
    send(stage, &menu(number));
    window_that_opened(stage, CLASS_OF_A_MENU)
}

fn end_of_the_menu(stage: &Stage, awaited: u32) -> Option<u32> {
    stage.last_told(|told| {
        let Told::TheMenuEnded {
            number,
            chosen_line,
        } = told
        else {
            return None;
        };
        (number == awaited).then_some(chosen_line)
    })
}

fn end_of_the_panel(stage: &Stage, awaited: u32) -> Option<String> {
    stage.last_told(|told| {
        let Told::TheFolderPanelEnded { number, folder } = told else {
            return None;
        };
        (number == awaited).then_some(folder)
    })
}

fn names_in(window: &HWND) -> Vec<String> {
    let handle = window.ptr().addr();
    lines_of_powershell(&format!(
        "Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes; \
         [Windows.Automation.AutomationElement]::FromHandle([IntPtr]{handle}).FindAll(\
         [Windows.Automation.TreeScope]::Descendants, \
         [Windows.Automation.Condition]::TrueCondition) | ForEach-Object {{ $_.Current.Name }}"
    ))
}

fn folder_made_in(stage: &Stage, name: &str) -> PathBuf {
    let folder = path::absolute(&stage.folder).unwrap().join(name);
    fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn a_menu_stands_at_its_point_with_its_items_and_the_keys_choose_a_line_of_it() {
    alone_at_the_keyboard("menu-of-keys", |stage| {
        let picture = PictureOnTheScreen::of_the_window_moved_to(stage, CORNER, SIZE_OF_THE_WINDOW);
        let opened = menu_on_the_order(stage, 7);
        let place = opened.GetWindowRect().unwrap();
        let (x, y) = PLACE;
        let awaited = picture.window.ClientToScreen(POINT { x, y }).unwrap();
        assert_eq!((place.left, place.top), (awaited.x, awaited.y));
        assert_eq!(
            lines_of_the_menu(&opened),
            [
                (PLAIN, "이름 바꾸기"),
                (PLAIN, "R&&D 폴더"),
                (GREY, ""),
                (PLAIN, "탭 닫기"),
            ]
            .map(|(state, text)| (state, text.to_owned()))
        );

        strike(A);
        for _ in 0..3 {
            strike_the_extended(DOWN_ARROW);
        }
        strike(ENTER);
        assert_eq!(end_of_the_menu(stage, 7), Some(3));
        let told = stage.told();
        let is_of_the_keys = |told: &Told| matches!(told, Told::Key(_) | Told::Text(_));
        assert!(!told.iter().any(is_of_the_keys), "{told:?}");
    });
}

fn menu_with_a_title(number: u32) -> Order {
    Order::OpenAMenu {
        number,
        point: POINT_OF_THE_PLACE,
        lines: vec![
            LineToChoose::Title("다른 폴더에서 새 탭".to_owned()),
            item("~/결제"),
        ],
    }
}

fn with_a_title_open(stage: &Stage, number: u32) -> HWND {
    send(stage, &menu_with_a_title(number));
    window_that_opened(stage, CLASS_OF_A_MENU)
}

#[test]
fn a_title_is_grey_and_neither_a_click_nor_a_key_chooses_it() {
    alone_at_the_keyboard("menu-with-a-title", |stage| {
        let picture = PictureOnTheScreen::of_the_window_moved_to(stage, CORNER, SIZE_OF_THE_WINDOW);
        let opened = with_a_title_open(stage, 7);
        assert_eq!(
            lines_of_the_menu(&opened),
            [(GREY, "다른 폴더에서 새 탭"), (PLAIN, "~/결제")]
                .map(|(state, text)| (state, text.to_owned()))
        );
        picture.point_at(PLACE_IN_THE_FIRST_ITEM);
        click(Button::Left);
        strike(ESCAPE);
        assert_eq!(end_of_the_menu(stage, 7), None);

        with_a_title_open(stage, 8);
        strike_the_extended(DOWN_ARROW);
        strike(ENTER);
        strike(ESCAPE);
        assert_eq!(end_of_the_menu(stage, 8), None);

        with_a_title_open(stage, 9);
        strike_the_extended(DOWN_ARROW);
        strike_the_extended(DOWN_ARROW);
        strike(ENTER);
        assert_eq!(end_of_the_menu(stage, 9), Some(1));
    });
}

fn modifiers_after_the_last_key_of_one(stage: &Stage) -> Option<Modifiers> {
    let told = stage.told();
    told.into_iter().rev().find_map(|told| {
        let Told::ModifierKey(key) = told else {
            return None;
        };
        Some(key.modifiers_after_it)
    })
}

#[test]
fn a_control_that_is_held_is_told_as_let_go_when_a_menu_opens() {
    alone_at_the_keyboard("control-under-a-menu", |stage| {
        strokes::send(CONTROL, co::KEYEVENTF::SCANCODE);
        let held = Modifiers::of(&[Modifier::Control]);
        let was_told = wait_until(|| modifiers_after_the_last_key_of_one(stage) == Some(held));
        send(stage, &menu(7));
        let is_let_go =
            wait_until(|| modifiers_after_the_last_key_of_one(stage) == Some(Modifiers::default()));
        let is_open = wait_until(|| window_of(stage, CLASS_OF_A_MENU).is_some());
        strokes::send(CONTROL, co::KEYEVENTF::SCANCODE | co::KEYEVENTF::KEYUP);
        assert!(was_told && is_let_go && is_open, "{:?}", stage.told());
    });
}

#[test]
fn a_menu_that_would_leave_the_screen_stands_on_it_as_a_whole() {
    alone_at_the_keyboard("menu-at-the-edge", |stage| {
        let width = GetSystemMetrics(co::SM::CXSCREEN);
        let height = GetSystemMetrics(co::SM::CYSCREEN);
        let SIZE { cx, cy } = SIZE_OF_THE_WINDOW;
        let corner = POINT {
            x: width - cx,
            y: height - cy,
        };
        PictureOnTheScreen::of_the_window_moved_to(stage, corner, SIZE_OF_THE_WINDOW);
        send(stage, &menu_at(POINT_NEAR_THE_LOWER_RIGHT_CORNER, 7));
        let opened = window_that_opened(stage, CLASS_OF_A_MENU);
        let place = opened.GetWindowRect().unwrap();
        let end = (place.right, place.bottom);
        assert!(end.0 <= width && end.1 <= height, "{end:?}");
    });
}

#[test]
fn a_menu_that_is_left_with_escape_or_by_a_click_beside_it_ends_without_a_line() {
    alone_at_the_keyboard("menu-that-is-left", |stage| {
        let picture = PictureOnTheScreen::of_the_window_moved_to(stage, CORNER, SIZE_OF_THE_WINDOW);
        menu_on_the_order(stage, 7);
        strike(ESCAPE);
        assert_eq!(end_of_the_menu(stage, 7), None);

        menu_on_the_order(stage, 8);
        picture.point_at(PLACE_BESIDE_THE_MENU);
        click(Button::Left);
        assert_eq!(end_of_the_menu(stage, 8), None);
    });
}

#[test]
fn a_menu_under_a_held_button_stays_after_its_release_and_a_click_chooses_an_item() {
    alone_at_the_keyboard("menu-of-a-button", |stage| {
        let picture = PictureOnTheScreen::of_the_window_moved_to(stage, CORNER, SIZE_OF_THE_WINDOW);
        for (number, held) in [(7, Button::Right), (8, Button::Left)] {
            picture.point_at(PLACE);
            press(held);
            stage.last_told(|told| {
                matches!(told, Told::Mouse(mouse) if mouse.button == held).then_some(())
            });
            menu_on_the_order(stage, number);
            release(held);
            thread::sleep(TIME_IN_WHICH_IT_WOULD_CLOSE);
            assert!(window_of(stage, CLASS_OF_A_MENU).is_some());

            picture.point_at(PLACE_IN_THE_FIRST_ITEM);
            click(Button::Left);
            assert_eq!(end_of_the_menu(stage, number), Some(0));
        }
    });
}

#[test]
fn under_an_open_menu_orders_are_followed_and_the_one_with_its_number_closes_it() {
    alone_at_the_keyboard("menu-that-is-closed", |stage| {
        use_a_font(stage);
        menu_on_the_order(stage, 7);
        until_a_picture_is_drawn(stage, 2);
        assert_ne!(families_told_to(stage), Vec::<String>::new());

        send(stage, &Order::CloseWhatIsOpen { number: 6 });
        until_a_picture_is_drawn(stage, 3);
        assert!(window_of(stage, CLASS_OF_A_MENU).is_some());

        send(stage, &Order::CloseWhatIsOpen { number: 7 });
        assert_eq!(end_of_the_menu(stage, 7), None);
        assert!(wait_until(|| window_of(stage, CLASS_OF_A_MENU).is_none()));
    });
}

#[test]
fn what_is_closed_before_it_opened_does_not_open_and_the_next_menu_does() {
    alone_at_the_keyboard("menu-that-never-opened", |stage| {
        let orders = [
            menu(7),
            Order::CloseWhatIsOpen { number: 7 },
            panel(9, String::new()),
            Order::CloseWhatIsOpen { number: 9 },
            menu(8),
        ];
        let bytes = orders.map(|order| order.message().unwrap()).concat();
        send_the_bytes(stage, &bytes);
        window_that_opened(stage, CLASS_OF_A_MENU);
        strike(ESCAPE);
        assert_eq!(end_of_the_menu(stage, 8), None);
        assert_eq!(window_of(stage, CLASS_OF_A_MENU), None);
        assert_eq!(window_of(stage, CLASS_OF_A_DIALOG), None);
        let is_an_end_of_what_was_closed = |told: &Told| {
            matches!(
                told,
                Told::TheMenuEnded { number: 7, .. } | Told::TheFolderPanelEnded { number: 9, .. }
            )
        };
        let told = stage.told();
        assert!(!told.iter().any(is_an_end_of_what_was_closed), "{told:?}");
    });
}

fn hanji_ends_with_the_app(stage: &Stage) {
    fs::write(stage.folder.join("end"), "").unwrap();
    let process = stage.hanji.id();
    assert!(wait_until(|| visible_windows_of(process).is_empty()));
    let asked = format!(
        "Get-Process -Id {process} -ErrorAction SilentlyContinue \
         | Where-Object {{ -not $_.HasExited }} | ForEach-Object Id"
    );
    assert!(wait_until(|| lines_of_powershell(&asked).is_empty()));
}

#[test]
fn hanji_ends_with_the_app_under_an_open_menu() {
    alone_at_the_keyboard("app-ends-under-a-menu", |stage| {
        menu_on_the_order(stage, 7);
        hanji_ends_with_the_app(stage);
    });
}

#[test]
fn hanji_ends_with_the_app_under_a_folder_panel_that_opened_for_a_folder_that_is_not_there() {
    alone_at_the_keyboard("app-ends-under-a-panel", |stage| {
        let not_there = stage.folder.join("not-there");
        send(stage, &panel(9, not_there.to_str().unwrap().to_owned()));
        window_that_opened(stage, CLASS_OF_A_DIALOG);
        hanji_ends_with_the_app(stage);
    });
}

#[test]
fn the_folder_panel_shows_folders_alone_and_gives_the_one_where_it_began() {
    alone_at_the_keyboard("panel", |stage| {
        let folder = folder_made_in(stage, "begins-here");
        fs::create_dir(folder.join("folder-in-it")).unwrap();
        fs::write(folder.join("file-in-it.txt"), "").unwrap();
        let begins_at = folder.to_str().unwrap().replace("\\begins", "/begins");
        send(stage, &panel(9, begins_at));
        let opened = window_that_opened(stage, CLASS_OF_A_DIALOG);
        assert_eq!(opened.GetWindowText().unwrap(), TEXT_OF_THE_PANEL);
        let mut names = Vec::new();
        let shows = wait_until(|| {
            names = names_in(&opened);
            let has = |awaited: &str| names.iter().any(|name| name == awaited);
            has(BUTTON_OF_THE_PANEL) && has("folder-in-it")
        });
        let is_the_file = |name: &String| name.starts_with("file-in-it");
        assert!(shows && !names.iter().any(is_the_file), "{names:?}");

        strike(ENTER);
        assert_eq!(end_of_the_panel(stage, 9).as_deref(), folder.to_str());
    });
}

#[test]
fn the_window_takes_nothing_under_a_folder_panel_until_escape_ends_it_without_a_folder() {
    alone_at_the_keyboard("panel-that-is-left", |stage| {
        let window = PictureOnTheScreen::of_the_window(stage).window;
        let folder = folder_made_in(stage, "begins-here");
        send(stage, &panel(9, folder.to_str().unwrap().to_owned()));
        window_that_opened(stage, CLASS_OF_A_DIALOG);
        assert!(!window.IsWindowEnabled());

        strike(ESCAPE);
        assert_eq!(end_of_the_panel(stage, 9), None);
        assert!(window.IsWindowEnabled());
    });
}

#[test]
fn a_picture_is_drawn_under_an_open_folder_panel_and_an_order_closes_the_panel() {
    alone_at_the_keyboard("panel-that-is-closed", |stage| {
        use_a_font(stage);
        let folder = folder_made_in(stage, "begins-here");
        send(stage, &panel(9, folder.to_str().unwrap().to_owned()));
        window_that_opened(stage, CLASS_OF_A_DIALOG);
        until_a_picture_is_drawn(stage, 2);
        assert_ne!(families_told_to(stage), Vec::<String>::new());

        let begins_at = folder.to_str().unwrap().to_owned();
        send(stage, &Order::CloseWhatIsOpen { number: 9 });
        send(stage, &panel(10, begins_at));
        assert_eq!(end_of_the_panel(stage, 9), None);
        window_that_opened(stage, CLASS_OF_A_DIALOG);
        strike(ENTER);
        assert_eq!(end_of_the_panel(stage, 10).as_deref(), folder.to_str());
        assert!(wait_until(|| window_of(stage, CLASS_OF_A_DIALOG).is_none()));
    });
}

#[test]
fn the_fonts_of_one_width_are_told() {
    let stage = Stage::open("fonts-of-one-width");
    let families = families_told_to(&stage);
    assert!(families.is_sorted());
    let holds = |family: &str| families.iter().any(|found| found == family);
    let of_one_width = ["Consolas", "Courier New", "Lucida Console"];
    assert!(of_one_width.into_iter().all(holds), "{families:?}");
    assert!(!holds("Segoe UI") && !holds("Arial"), "{families:?}");
}
