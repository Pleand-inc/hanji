#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::Told;

use super::shown::{
    NAMES, READS_AGAIN, choose_in, chosen_in, open_in, opened_with, path_of_the_file, press_in,
    press_the_key_of_the_settings, shown_in, started_with, text_of_the_file,
};
use crate::configurations::save;
use crate::world::{World, tabs};

const SIZE: &str = "글자 크기";
const NOT_SAVED: &str = "설정을 저장하지 못했어요. 디스크의 빈 공간과 폴더의 권한을 확인해 주세요";
const NOT_READ: &str =
    "settings.scm을 읽지 못해서 저장하지 못했어요. 파일을 지우고 다시 시도해 주세요";
const COUNT_OF_THE_OPTIONS: usize = 12;

fn drawn_size(world: &World) -> String {
    world.session.app.fonts.size().to_string()
}

fn give_the_folder(world: &World, mode: u32) {
    let folder = world.folder.join(".config/hanji");
    fs::set_permissions(folder, Permissions::from_mode(mode)).unwrap();
}

#[test]
fn a_row_offers_its_values_again_when_the_file_of_the_user_leaves_the_option_out() {
    let sets_the_size = format!("{READS_AGAIN}\n(set-options! :font-size 15)");
    let mut world = opened_with(tabs(1), &[("init.scm", sets_the_size.as_str())]);
    assert_eq!(shown_in(&world, SIZE), ["init.scm에서 정한 값이에요: 15"]);
    save(&mut world, READS_AGAIN);
    assert_eq!(shown_in(&world, SIZE), ["−", "14", "+"]);
}

#[test]
fn a_row_names_the_loaded_file_that_sets_its_option() {
    let files = [
        ("init.scm", "(load \"look/fonts.scm\")"),
        (
            "look/fonts.scm",
            "(set-options! :font-families '(\"Monaco\"))",
        ),
    ];
    let world = opened_with(tabs(1), &files);
    assert_eq!(
        shown_in(&world, "글꼴"),
        ["look/fonts.scm에서 정한 값이에요: Monaco"]
    );
}

#[test]
fn a_size_that_is_chosen_beside_a_broken_file_is_drawn_once_the_file_is_repaired() {
    let mut world = opened_with(tabs(1), &[("init.scm", READS_AGAIN)]);
    save(&mut world, &format!("{READS_AGAIN}\n(define-value 'one 1"));

    press_in(&mut world, SIZE, "크게");
    assert!(text_of_the_file(&world, "settings.scm").contains(":font-size 15"));
    assert_eq!(shown_in(&world, SIZE)[1], "14");
    assert_eq!(drawn_size(&world), "14");

    save(&mut world, &format!("{READS_AGAIN}\n(define-value 'one 1)"));
    assert_eq!(shown_in(&world, SIZE)[1], "15");
    assert_eq!(drawn_size(&world), "15");
}

#[test]
fn a_switch_that_is_clicked_twice_beside_a_broken_file_keeps_what_the_first_click_kept() {
    let mut world = opened_with(tabs(1), &[("init.scm", READS_AGAIN)]);
    save(&mut world, &format!("{READS_AGAIN}\n(define-value 'one 1"));

    for _ in 0..2 {
        choose_in(&mut world, "알림", "끔");
        assert!(text_of_the_file(&world, "settings.scm").contains(":notifications #f"));
        assert_eq!(chosen_in(&world, "알림").as_deref(), Some("켬"));
    }

    save(&mut world, &format!("{READS_AGAIN}\n(define-value 'one 1)"));
    assert_eq!(chosen_in(&world, "알림").as_deref(), Some("끔"));
}

#[test]
fn a_folder_that_may_not_be_written_to_keeps_the_value_and_is_told() {
    let mut world = opened_with(tabs(1), &[("init.scm", "")]);
    give_the_folder(&world, 0o500);
    press_in(&mut world, SIZE, "크게");
    give_the_folder(&world, 0o700);
    assert_eq!(world.notice(), Some(NOT_SAVED));
    assert_eq!(shown_in(&world, SIZE)[1], "14");
}

#[test]
fn a_file_that_holds_something_else_keeps_the_value_and_is_told() {
    let other = "(bind-key \"cmd+g\" 'new-tab)";
    let mut world = opened_with(tabs(1), &[("settings.scm", other)]);
    choose_in(&mut world, "커서 모양", "막대");
    assert_eq!(world.notice(), Some(NOT_READ));
    assert_eq!(chosen_in(&world, "커서 모양").as_deref(), Some("네모"));
    assert_eq!(text_of_the_file(&world, "settings.scm"), other);
}

#[test]
fn no_row_offers_a_value_while_the_default_configuration_is_chosen() {
    let chosen = "(set-options! :font-size 16)";
    let mut world = started_with(tabs(1), &[("settings.scm", chosen)]);
    world.tell(Told::Chosen(MenuItem::UseTheDefaultConfiguration.number()));
    press_the_key_of_the_settings(&mut world);
    for name in &NAMES[..COUNT_OF_THE_OPTIONS] {
        let [words] = &shown_in(&world, name)[..] else {
            panic!("{name}: {:?}", shown_in(&world, name));
        };
        assert!(words.starts_with("기본 설정을 쓰고 있어요: "), "{words}");
    }
    assert_eq!(shown_in(&world, SIZE), ["기본 설정을 쓰고 있어요: 14"]);
}

#[test]
fn the_first_file_opens_as_plain_text_by_its_button_and_by_its_item() {
    let ways: [fn(&mut World); 2] = [
        |world| open_in(world, "설정 파일"),
        |world| {
            let item = MenuItem::OpenTheFileOfTheConfiguration.number();
            world.tell(Told::Chosen(item));
        },
    ];
    for open in ways {
        for text in [Some("(define-value 'one 1)"), None] {
            let files = text.map(|text| ("init.scm", text));
            let mut world = opened_with(tabs(1), files.as_slice());
            let path = path_of_the_file(&world, "init.scm");
            let opens = Order::OpenAsPlainText(path.to_str().unwrap().to_owned());

            open(&mut world);

            assert!(world.has_told(&opens));
            let held = text_of_the_file(&world, "init.scm");
            assert_eq!(held, text.unwrap_or_default());
            assert_eq!(world.notice(), None);
        }
    }
}
