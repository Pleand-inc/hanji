#![cfg(windows)]
#![cfg(test)]

#[path = "program_on_windows/buttons.rs"]
mod buttons;
#[path = "program_on_windows/front.rs"]
mod front;
#[path = "program_on_windows/mouse.rs"]
mod mouse;
#[path = "program_on_windows/orders.rs"]
mod orders;
#[path = "program_on_windows/stage.rs"]
mod stage;
#[path = "program_on_windows/strokes.rs"]
mod strokes;
#[path = "program_on_windows/windows_of_a_process.rs"]
mod windows_of_a_process;

use std::fs;
use std::path::{self, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use hanji_configuration::pipe::order::{FolderPanel, FontOrder, LineToChoose, Order};
use hanji_configuration::pipe::picture::Picture;
use hanji_configuration::pipe::shape::{Color, Point, Size};
use hanji_configuration::pipe::told::{Answer, Button, Told};
use winsafe::{HWND, POINT, SIZE};

use buttons::{click, press, release};
use front::alone_at_the_keyboard;
use mouse::PictureOnTheScreen;
use orders::{send, send_the_bytes};
use stage::{Stage, wait_until};
use strokes::{strike, strike_the_extended};
use windows_of_a_process::visible_windows_of;

const A: u16 = 0x1E;
const ENTER: u16 = 0x1C;
const ESCAPE: u16 = 0x01;
const DOWN_ARROW: u16 = 0x50;
const CLASS_OF_A_MENU: &str = "#32768";
const CLASS_OF_A_DIALOG: &str = "#32770";
const MESSAGE_THAT_GIVES_THE_MENU: u32 = 0x01E1;
const BY_ITS_PLACE: u32 = 0x0400;
const CORNER: POINT = POINT { x: 200, y: 20 };
const SIZE_OF_THE_WINDOW: SIZE = SIZE { cx: 400, cy: 400 };
const PLACE: (i32, i32) = (60, 80);
const POINT_OF_THE_PLACE: Point = Point { x: 60.0, y: 80.0 };
const PLACE_IN_THE_FIRST_ITEM: (i32, i32) = (80, 94);
const TIME_IN_WHICH_IT_WOULD_CLOSE: Duration = Duration::from_millis(500);
const TEXT_OF_THE_PANEL: &str = "새 탭을 열 폴더를 골라 주세요";
const BUTTON_OF_THE_PANEL: &str = "열기";
const COLOR: Color = Color {
    red: 200,
    green: 100,
    blue: 50,
    alpha: 255,
};

fn item(text: &str) -> LineToChoose {
    LineToChoose::Item(text.to_owned())
}

fn menu(number: u32) -> Order {
    Order::OpenAMenu {
        number,
        point: POINT_OF_THE_PLACE,
        lines: vec![
            item("이름 바꾸기"),
            item("R&D\t폴더"),
            LineToChoose::Separator,
            item("탭 닫기"),
        ],
    }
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

fn lines_of_powershell(script: &str) -> Vec<String> {
    let command = format!("[Console]::OutputEncoding = [Text.Encoding]::UTF8; {script}");
    let told = Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", &command])
        .output()
        .unwrap();
    String::from_utf8_lossy(&told.stdout)
        .lines()
        .map(str::to_owned)
        .collect()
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

fn texts_that_windows_holds_for(menu: &HWND) -> Vec<String> {
    let handle = menu.ptr().addr();
    lines_of_powershell(&format!(
        "$user = Add-Type -PassThru -Name User -Namespace Tests -MemberDefinition \
         '[DllImport(\"user32.dll\")] \
         public static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr first, IntPtr second); \
         [DllImport(\"user32.dll\")] public static extern int GetMenuItemCount(IntPtr menu); \
         [DllImport(\"user32.dll\", CharSet = CharSet.Unicode)] \
         public static extern int GetMenuString(IntPtr menu, uint place, System.Text.StringBuilder text, int most, uint by);'; \
         $menu = $user::SendMessage([IntPtr]{handle}, {MESSAGE_THAT_GIVES_THE_MENU}, [IntPtr]::Zero, [IntPtr]::Zero); \
         for ($place = 0; $place -lt $user::GetMenuItemCount($menu); $place++) {{ \
         $text = New-Object System.Text.StringBuilder 100; \
         [void]$user::GetMenuString($menu, $place, $text, 100, {BY_ITS_PLACE}); $text.ToString() }}"
    ))
}

fn until_a_picture_is_drawn(stage: &Stage, number: u32) {
    let picture = Picture {
        size: Size {
            width: 300.0,
            height: 200.0,
        },
        base: COLOR,
        items: Vec::new(),
    };
    send(stage, &Order::Draw { number, picture });
    let answer = Answer {
        number,
        is_done: true,
    };
    stage.last_told(|told| (told == Told::Drawn(answer)).then_some(()));
}

fn use_a_font(stage: &Stage) {
    send(
        stage,
        &Order::UseFonts(FontOrder {
            number: 1,
            size: 14.0,
            families: Vec::new(),
        }),
    );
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
            texts_that_windows_holds_for(&opened),
            ["이름 바꾸기", "R&&D 폴더", "", "탭 닫기"]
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

#[test]
fn a_menu_that_is_left_with_escape_ends_without_a_line() {
    alone_at_the_keyboard("menu-that-is-left", |stage| {
        menu_on_the_order(stage, 7);
        strike(ESCAPE);
        assert_eq!(end_of_the_menu(stage, 7), None);
    });
}

#[test]
fn a_menu_under_a_held_button_stays_after_its_release_and_a_click_chooses_an_item() {
    alone_at_the_keyboard("menu-of-a-button", |stage| {
        let picture = PictureOnTheScreen::of_the_window_moved_to(stage, CORNER, SIZE_OF_THE_WINDOW);
        picture.point_at(PLACE);
        press(Button::Right);
        stage.last_told(|told| matches!(told, Told::Mouse(_)).then_some(()));
        menu_on_the_order(stage, 7);
        release(Button::Right);
        thread::sleep(TIME_IN_WHICH_IT_WOULD_CLOSE);
        assert!(window_of(stage, CLASS_OF_A_MENU).is_some());

        picture.point_at(PLACE_IN_THE_FIRST_ITEM);
        click(Button::Left);
        assert_eq!(end_of_the_menu(stage, 7), Some(0));
    });
}

#[test]
fn a_picture_is_drawn_under_an_open_menu_and_an_order_closes_the_menu() {
    alone_at_the_keyboard("menu-that-is-closed", |stage| {
        use_a_font(stage);
        menu_on_the_order(stage, 7);
        until_a_picture_is_drawn(stage, 2);
        assert!(window_of(stage, CLASS_OF_A_MENU).is_some());

        send(stage, &Order::CloseWhatIsOpen { number: 7 });
        assert_eq!(end_of_the_menu(stage, 7), None);
        assert!(wait_until(|| window_of(stage, CLASS_OF_A_MENU).is_none()));
    });
}

#[test]
fn a_menu_that_is_closed_before_it_opened_does_not_open_and_the_next_one_does() {
    alone_at_the_keyboard("menu-that-never-opened", |stage| {
        let orders = [menu(7), Order::CloseWhatIsOpen { number: 7 }, menu(8)];
        let bytes = orders.map(|order| order.message().unwrap()).concat();
        send_the_bytes(stage, &bytes);
        window_that_opened(stage, CLASS_OF_A_MENU);
        strike(ESCAPE);
        assert_eq!(end_of_the_menu(stage, 8), None);
        assert_eq!(window_of(stage, CLASS_OF_A_MENU), None);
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
fn the_folder_panel_has_its_text_and_its_button_and_gives_the_folder_where_it_began() {
    alone_at_the_keyboard("panel", |stage| {
        let folder = folder_made_in(stage, "begins-here");
        let begins_at = folder.to_str().unwrap().replace("\\begins", "/begins");
        send(stage, &panel(9, begins_at));
        let opened = window_that_opened(stage, CLASS_OF_A_DIALOG);
        assert_eq!(opened.GetWindowText().unwrap(), TEXT_OF_THE_PANEL);
        let names = names_in(&opened);
        assert!(
            names.iter().any(|name| name == BUTTON_OF_THE_PANEL),
            "{names:?}"
        );

        strike(ENTER);
        assert_eq!(end_of_the_panel(stage, 9).as_deref(), folder.to_str());
    });
}

#[test]
fn a_folder_panel_that_is_left_with_escape_ends_without_a_folder() {
    alone_at_the_keyboard("panel-that-is-left", |stage| {
        let folder = folder_made_in(stage, "begins-here");
        send(stage, &panel(9, folder.to_str().unwrap().to_owned()));
        window_that_opened(stage, CLASS_OF_A_DIALOG);
        strike(ESCAPE);
        assert_eq!(end_of_the_panel(stage, 9), None);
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
    send(&stage, &Order::AskForTheFontsOfOneWidth);
    let families = stage.last_told(|told| {
        let Told::TheFontsOfOneWidth(families) = told else {
            return None;
        };
        Some(families)
    });
    assert!(families.is_sorted());
    let holds = |family: &str| families.iter().any(|found| found == family);
    assert!(
        holds("Consolas") && holds("Courier New") && !holds("Segoe UI") && !holds("Arial"),
        "{families:?}"
    );
}
