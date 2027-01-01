#![cfg(test)]

use hanji_configuration::pipe::shape::{Area, Color, Point};
use hanji_configuration::pipe::told::{Clipboard, Key, Modifier};
use hanji_protocol::tabs::Tab;

use crate::as_shipped::middle_of;
use crate::drawn::{area, fills_of, last_picture, opaque};
use crate::names::field;
use crate::pressed_keys::{DOWN, ENTER, command, letter, named, with};
use crate::settings::shown::started_with;
use crate::world::World;

pub const NAME_OF_THE_FIELD: &str = "명령 이름이나 (식)";
pub const NOTHING_IS_FOUND: &str = "맞는 명령이 없어요";
pub const NEW_TAB: &str = "새 탭";
pub const ANOTHER_FOLDER: &str = "다른 폴더에서 새 탭…";
pub const TAB_AFTER: &str = "다음 탭";
pub const DRAWER: &str = "서랍 열고 닫기";
pub const CLOSES: &str = "탭이나 서랍 닫기";
pub const SETTINGS: &str = "설정";
pub const LAST: &str = "Claude에게 설정 맡기기";
pub const COUNT_OF_THE_DEFAULT_COMMANDS: usize = 19;
const THE_CHOSEN_ONE: &str = ", 고름";
const BACKGROUND_OF_THE_PALETTE: Color = opaque(0xf6, 0xf6, 0xf8);

pub fn key_of_the_palette() -> Key {
    with(letter("p"), &[Modifier::Command, Modifier::Shift])
}

pub fn press_the_key_of_the_palette(world: &mut World) {
    world.press_and_let_go(key_of_the_palette());
}

pub fn is_open(world: &World) -> bool {
    world.labels().contains(&NAME_OF_THE_FIELD)
}

pub fn opened_with(tabs: Vec<Tab>, files: &[(&str, &str)]) -> World {
    let mut world = started_with(tabs, files);
    press_the_key_of_the_palette(&mut world);
    assert!(is_open(&world));
    world
}

pub fn opened_over(tabs: Vec<Tab>) -> World {
    opened_with(tabs, &[])
}

pub fn opened_with_the_init(tabs: Vec<Tab>, init: &str) -> World {
    opened_with(tabs, &[("init.scm", init)])
}

pub fn write(world: &mut World, text: &str) {
    world.compose(text);
    world.confirm(text);
}

pub fn paste(world: &mut World, text: &str) {
    world.press_and_let_go(command("v"));
    world.give_the_clipboard(Clipboard::Text(text.to_owned()));
}

pub fn text_of_the_field(world: &World) -> String {
    let field = field(world).unwrap();
    [
        &field.before,
        &field.selected,
        &field.composition,
        &field.after,
    ]
    .map(String::as_str)
    .concat()
}

fn labels_of_the_rows(world: &World) -> impl Iterator<Item = &str> {
    let labels = world.labels().into_iter();
    labels
        .skip_while(|label| *label != NAME_OF_THE_FIELD)
        .skip(1)
}

pub fn answer(world: &World) -> Vec<&str> {
    labels_of_the_rows(world).collect()
}

pub fn runs(world: &mut World, expression: &str) {
    world.press_and_let_go(command("a"));
    write(world, expression);
    world.press_and_let_go(named(ENTER));
}

pub fn rows(world: &World) -> Vec<&str> {
    labels_of_the_rows(world)
        .filter(|label| *label != NOTHING_IS_FOUND)
        .map(|label| label.strip_suffix(THE_CHOSEN_ONE).unwrap_or(label))
        .collect()
}

pub fn chosen(world: &World) -> Option<&str> {
    labels_of_the_rows(world).find_map(|label| label.strip_suffix(THE_CHOSEN_ONE))
}

pub fn press_times(world: &mut World, (code, times): (u16, usize)) {
    for _ in 0..times {
        world.press_and_let_go(named(code));
    }
}

pub fn every_command(world: &mut World) -> Vec<String> {
    let mut commands: Vec<String> = Vec::new();
    while let Some(next) = chosen(world).map(str::to_owned)
        && commands.last() != Some(&next)
    {
        commands.push(next);
        world.press_and_let_go(named(DOWN));
    }
    commands
}

pub fn area_of_the_row(world: &World, title: &str) -> Area {
    let elements = world.elements().iter();
    let mut of_the_palette = elements
        .skip_while(|held| held.label != NAME_OF_THE_FIELD)
        .skip(1);
    let row = of_the_palette.find(|held| {
        let label = held.label.as_str();
        label.strip_suffix(THE_CHOSEN_ONE).unwrap_or(label) == title
    });
    row.unwrap_or_else(|| panic!("{title}: {:?}", rows(world)))
        .area
}

pub fn on_the_row(world: &World, title: &str) -> Point {
    middle_of(area_of_the_row(world, title))
}

pub fn click_the_row(world: &mut World, title: &str) {
    let point = on_the_row(world, title);
    world.click(1, (point, &[]));
}

pub fn stands_at(world: &World, (x, y): (f32, f32), size: (f32, f32)) -> bool {
    let whole = area((x, y), size);
    fills_of(last_picture(world), whole) == [BACKGROUND_OF_THE_PALETTE]
}
