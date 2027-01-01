#![cfg(windows)]
#![cfg(test)]

#[path = "program_on_windows/cursor_that_is_shown.rs"]
mod cursor_that_is_shown;
#[path = "program_on_windows/front.rs"]
mod front;
#[path = "program_on_windows/mouse.rs"]
mod mouse;
#[path = "program_on_windows/orders.rs"]
mod orders;
#[path = "program_on_windows/pictures.rs"]
mod pictures;
#[path = "program_on_windows/powershell.rs"]
mod powershell;
#[path = "program_on_windows/shapes.rs"]
mod shapes;
#[path = "program_on_windows/stage.rs"]
mod stage;
#[path = "program_on_windows/windows_of_a_process.rs"]
mod windows_of_a_process;

use std::fs;
use std::path::Path;

use winsafe::{HWND, POINT, SIZE, co};

use cursor_that_is_shown::until_windows_shows;
use front::alone_at_the_keyboard;
use mouse::PictureOnTheScreen;
use orders::send_the_bytes;
use pictures::{until_a_picture_is_drawn, use_a_font};
use powershell::lines_of_powershell;
use shapes::{ARROW, HAND, Shape, TEXT, order_to_show, until_it_stands_under_the_pointer};
use stage::{Stage, wait_until};

const CORNER: POINT = POINT { x: 200, y: 20 };
const SIZE_OF_THE_WINDOW: SIZE = SIZE { cx: 400, cy: 400 };
const LARGER_SIZE: SIZE = SIZE { cx: 700, cy: 640 };
const PLACE: (i32, i32) = (40, 50);
const PLACE_IN_THE_LARGER_PICTURE_ALONE: (i32, i32) = (600, 550);
const PLACE_ON_THE_TITLE: (i32, i32) = (150, -15);
const PIXELS_INTO_THE_EDGE: i32 = 3;
const BLUE_GREEN_AND_RED_OF_THE_PICTURE: [u8; 3] = [50, 100, 200];

fn with_the_pointer_over_the_picture(name: &str, test: impl FnOnce(&Stage, &PictureOnTheScreen)) {
    alone_at_the_keyboard(name, |stage| {
        let picture = PictureOnTheScreen::of_the_window_moved_to(stage, CORNER, SIZE_OF_THE_WINDOW);
        picture.point_at(PLACE);
        test(stage, &picture);
    });
}

fn until_it_is_shown_over_the_picture(shape: Shape) {
    until_it_stands_under_the_pointer(shape);
    until_windows_shows(shape.cursor);
}

fn have_shown(stage: &Stage, shape: Shape) {
    send_the_bytes(stage, &order_to_show(shape));
    until_it_is_shown_over_the_picture(shape);
}

fn picture_on_the_screen(window: &HWND, file: &Path) -> Vec<u8> {
    let corner = window.ClientToScreen(POINT::default()).unwrap();
    let room = window.GetClientRect().unwrap();
    let (left, top, width, height) = (corner.x, corner.y, room.right, room.bottom);
    let file_on_disk = file.display();
    lines_of_powershell(&format!(
        "Add-Type -AssemblyName System.Drawing; \
         $picture = New-Object System.Drawing.Bitmap {width}, {height}; \
         $drawing = [System.Drawing.Graphics]::FromImage($picture); \
         $drawing.CopyFromScreen({left}, {top}, 0, 0, $picture.Size); \
         $picture.Save('{file_on_disk}', [System.Drawing.Imaging.ImageFormat]::Bmp)"
    ));
    fs::read(file).unwrap()
}

#[test]
fn each_shape_that_the_app_gives_is_shown_under_a_pointer_that_stands_still() {
    with_the_pointer_over_the_picture("shape-each", |stage, _| {
        for shape in [HAND, TEXT, ARROW] {
            have_shown(stage, shape);
        }
    });
}

#[test]
fn before_the_first_shape_the_arrow_is_shown() {
    with_the_pointer_over_the_picture("shape-first", |_, _| {
        until_it_is_shown_over_the_picture(ARROW);
    });
}

#[test]
fn the_title_and_an_edge_keep_the_shapes_of_windows_while_the_hand_is_given() {
    with_the_pointer_over_the_picture("shape-around", |stage, picture| {
        have_shown(stage, HAND);
        picture.point_at(PLACE_ON_THE_TITLE);
        until_windows_shows(co::IDC::ARROW);

        let room = picture.window.GetClientRect().unwrap();
        picture.point_at((room.right + PIXELS_INTO_THE_EDGE, room.bottom / 2));
        until_windows_shows(co::IDC::SIZEWE);
    });
}

#[test]
fn a_window_that_is_made_larger_shows_the_hand_where_its_picture_did_not_reach() {
    with_the_pointer_over_the_picture("shape-larger", |stage, _| {
        have_shown(stage, HAND);
        let larger = PictureOnTheScreen::of_the_window_moved_to(stage, CORNER, LARGER_SIZE);
        larger.point_at(PLACE_IN_THE_LARGER_PICTURE_ALONE);
        until_it_is_shown_over_the_picture(HAND);
    });
}

#[test]
fn each_pixel_of_the_picture_is_the_same_under_each_shape() {
    with_the_pointer_over_the_picture("shape-pixels", |stage, picture| {
        use_a_font(stage);
        until_a_picture_is_drawn(stage, 1);
        let file = stage.folder.join("screen.bmp");
        let mut before = Vec::new();
        let is_seen = wait_until(|| {
            before = picture_on_the_screen(&picture.window, &file);
            before
                .windows(BLUE_GREEN_AND_RED_OF_THE_PICTURE.len())
                .any(|bytes| bytes == BLUE_GREEN_AND_RED_OF_THE_PICTURE)
        });
        assert!(is_seen);

        for shape in [HAND, TEXT, ARROW] {
            send_the_bytes(stage, &order_to_show(shape));
            until_it_stands_under_the_pointer(shape);
            let under_it = picture_on_the_screen(&picture.window, &file);
            assert!(under_it == before, "the picture changed under {shape:?}");
        }
    });
}
