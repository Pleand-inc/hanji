use std::env::{temp_dir, var_os};
use std::fs;
use std::process::{self, Command};

use hanji_app::drawing::notice::{PlacedNotice, Side};
use hanji_app::drawing::scene::Scene;
use hanji_app::fonts::Fonts;
use hanji_app::own_look::Touch;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::shape::Area;

use crate::world::{cursor_at, situation, terminal_with_the_cursor};

#[test]
#[ignore = "needs the path of the built window program in HANJI_WINDOW_PROGRAM"]
fn the_built_window_program_draws_a_picture_of_a_terminal_with_a_notice() {
    let program = var_os("HANJI_WINDOW_PROGRAM").unwrap();
    let place = (Area::at_the_origin(situation().size), 1.25);
    let notice = PlacedNotice::of("복사하지 못했어요", place, Side::Top);
    let scene = Scene {
        terminals: vec![terminal_with_the_cursor("a한b", cursor_at(1))],
        ..Scene::default()
    };
    let over_everything = notice.shapes(&situation().colors, Touch::AtRest);
    let picture = Order::Draw {
        number: 1,
        picture: scene.picture(&situation(), &over_everything),
    };
    let fonts = Fonts::default().order().unwrap();
    let messages = [fonts.message().unwrap(), picture.message().unwrap()].concat();
    let folder = temp_dir().join(format!("hanji-app-drawn-{}", process::id()));
    fs::create_dir_all(&folder).unwrap();
    let file_of_the_messages = folder.join("messages");
    let image = folder.join("image.png");
    fs::write(&file_of_the_messages, messages).unwrap();
    let status = Command::new(program)
        .arg("--draw")
        .arg(&file_of_the_messages)
        .arg(&image)
        .arg("2")
        .status()
        .unwrap();
    assert!(status.success());
    assert!(fs::metadata(&image).unwrap().len() > 0);
    fs::remove_dir_all(&folder).unwrap();
}
