#![cfg(test)]

use hanji_configuration::pipe::order::{FontOrder, Order};
use hanji_configuration::pipe::picture::Picture;
use hanji_configuration::pipe::shape::{Color, Size};
use hanji_configuration::pipe::told::{Answer, Told};

use super::orders::send;
use super::stage::Stage;

const COLOR: Color = Color {
    red: 200,
    green: 100,
    blue: 50,
    alpha: 255,
};

pub fn use_a_font(stage: &Stage) {
    send(
        stage,
        &Order::UseFonts(FontOrder {
            number: 1,
            size: 14.0,
            families: Vec::new(),
        }),
    );
}

pub fn until_a_picture_is_drawn(stage: &Stage, number: u32) {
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
