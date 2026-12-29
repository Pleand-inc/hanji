#![cfg(test)]

use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::Told;

use super::orders::send;
use super::stage::Stage;

pub fn families_told_to(stage: &Stage) -> Vec<String> {
    send(stage, &Order::AskForTheFontsOfOneWidth);
    stage.last_told(|told| {
        let Told::TheFontsOfOneWidth(families) = told else {
            return None;
        };
        Some(families)
    })
}
