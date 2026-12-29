#![cfg(test)]

use hanji_configuration::pipe::order::MenuEntry;
use hanji_configuration::pipe::told::{Modifier, Modifiers};
use hanji_window::menus_of_the_app::{
    number_in_the_menu, number_of_the_chosen_item, text_with_its_key,
};

fn text_with(key: &str, held: &[Modifier]) -> String {
    text_with_its_key(&MenuEntry {
        number: 1,
        title: "복사".to_owned(),
        key: key.to_owned(),
        modifiers: Modifiers::of(held),
        is_checked: false,
        is_enabled: true,
    })
}

#[test]
fn an_item_names_the_keys_that_a_person_presses_on_windows() {
    let command = Modifier::Command;
    let shift = Modifier::Shift;
    let control = Modifier::Control;
    let option = Modifier::Option;
    let written: [(&str, &[Modifier], &str); 9] = [
        ("c", &[command], "복사\tCtrl+Shift+C"),
        ("=", &[command], "복사\tCtrl+Shift+="),
        ("]", &[command, shift], "복사\tCtrl+Alt+Shift+]"),
        ("b", &[option], "복사\tAlt+B"),
        ("x", &[control, option], "복사\tCtrl+Alt+X"),
        (" ", &[control], "복사\tCtrl+Space"),
        ("&", &[command], "복사\tCtrl+Shift+&&"),
        ("w", &[command, option], "복사"),
        ("", &[], "복사"),
    ];
    for (key, held, awaited) in written {
        assert_eq!(text_with(key, held), awaited);
    }
    assert_eq!(text_with(" ", &[command, control]), "복사");
}

#[test]
fn an_item_has_a_number_below_those_of_windows_that_gives_its_own_back() {
    for number in [1, 15, 0xEFF] {
        let in_the_menu = usize::from(number_in_the_menu(number).unwrap());
        assert_eq!(number_of_the_chosen_item(in_the_menu), Some(number));
        assert_eq!(number_of_the_chosen_item(in_the_menu | 0xF), Some(number));
    }
    for number in [0, 0xF00, 0x1000, u32::MAX] {
        assert_eq!(number_in_the_menu(number), None);
    }
    for of_windows in [0, 0xF, 0xF000, 0xF020, 0xF060] {
        assert_eq!(number_of_the_chosen_item(of_windows), None);
    }
}
