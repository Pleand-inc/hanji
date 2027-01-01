#![cfg(test)]

use super::picture::{Picture, Rgb};

const PLACE_BESIDE_THE_ROWS: usize = 4;
const HEIGHT_IN_THE_LIST: usize = 100;

#[derive(Clone, Copy)]
pub struct ColorsOfTheWindow {
    pub list: Rgb,
    pub group: Rgb,
    pub shown_tab: Rgb,
    pub tab_under_the_pointer: Rgb,
    pub line: Rgb,
    pub terminal: Rgb,
    pub text: Rgb,
    pub selection: Rgb,
    pub accent: Rgb,
}

const LIGHT: ColorsOfTheWindow = ColorsOfTheWindow {
    list: Rgb(0xF3, 0xF3, 0xF5),
    group: Rgb(0xF6, 0xF6, 0xF8),
    shown_tab: Rgb(0xCF, 0xCF, 0xD8),
    tab_under_the_pointer: Rgb(0xDE, 0xDE, 0xE4),
    line: Rgb(0xCF, 0xCF, 0xD6),
    terminal: Rgb(0xFF, 0xFF, 0xFF),
    text: Rgb(0x1D, 0x1D, 0x1F),
    selection: Rgb(0xB3, 0xD7, 0xFF),
    accent: Rgb(0x2F, 0x6B, 0xDB),
};
const DARK: ColorsOfTheWindow = ColorsOfTheWindow {
    list: Rgb(0x23, 0x23, 0x26),
    group: Rgb(0x22, 0x22, 0x26),
    shown_tab: Rgb(0x3F, 0x3F, 0x46),
    tab_under_the_pointer: Rgb(0x34, 0x34, 0x3A),
    line: Rgb(0x3F, 0x3F, 0x46),
    terminal: Rgb(0x1C, 0x1C, 0x1E),
    text: Rgb(0xE6, 0xE6, 0xE8),
    selection: Rgb(0x3F, 0x63, 0x8B),
    accent: Rgb(0x6F, 0x9C, 0xF3),
};

impl ColorsOfTheWindow {
    pub fn of(picture: &Picture) -> Option<Self> {
        let of_the_list = picture.at(PLACE_BESIDE_THE_ROWS, HEIGHT_IN_THE_LIST);
        [LIGHT, DARK]
            .into_iter()
            .find(|colors| colors.list == of_the_list)
    }
}
