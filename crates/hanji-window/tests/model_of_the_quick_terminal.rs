#![cfg(test)]

use hanji_window::quick_terminal::presses::{Order, Presses, Stage};
use serde::Deserialize;

#[path = "../../../models/traces.rs"]
mod traces;

use traces::{Model, Number, State};

const QUICK_TERMINAL: Model = Model {
    file: "quick-terminal.qnt",
    replay,
};

#[derive(Deserialize)]
struct Act {
    #[serde(rename = "act")]
    name: String,
    told: String,
    order: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelProgram {
    stage: String,
    hides_without_the_keyboard: bool,
}

#[derive(Deserialize)]
struct ModelScreen {
    shown: Number,
}

#[derive(Default)]
struct Replayed {
    presses: Presses,
    shown: i32,
}

fn name_of_the_order(order: Option<Order>) -> &'static str {
    match order {
        None => "none",
        Some(Order::Show) => "show",
        Some(Order::AskForTheKeyboard) => "askForTheKeyboard",
        Some(Order::Hide) => "hide",
        Some(Order::HideAndGiveTheKeyboardBack) => "hideAndGiveTheKeyboardBack",
    }
}

fn name_of_the_stage(stage: Stage) -> &'static str {
    match stage {
        Stage::Hidden => "hidden",
        Stage::Asked => "asked",
        Stage::AskedAgain => "askedAgain",
        Stage::WithTheKeyboard => "withTheKeyboard",
        Stage::WithoutTheKeyboard => "withoutTheKeyboard",
    }
}

impl Replayed {
    fn tell(&mut self, told: &str, hides_without_the_keyboard: bool) -> Option<Order> {
        match told {
            "nothing" => None,
            "press" => Some(self.presses.press()),
            "theKeyboardCame" => {
                self.presses.the_keyboard_came();
                None
            }
            "theKeyboardWent" => self.presses.the_keyboard_went(hides_without_the_keyboard),
            "theKeyboardWasRefused" => self.presses.the_keyboard_was_refused(),
            "leave" => self.presses.leave(),
            told => panic!("the replay tells no {told}"),
        }
    }

    fn carry_out(&mut self, order: Option<Order>) {
        self.shown += match order {
            None | Some(Order::AskForTheKeyboard) => 0,
            Some(Order::Show) => 1,
            Some(Order::Hide | Order::HideAndGiveTheKeyboardBack) => -1,
        };
    }
}

fn replay(states: &[State]) -> Result<(), String> {
    let mut replayed = Replayed::default();
    for (index, state) in states.iter().enumerate() {
        let act: Act = state.read("last");
        let program: ModelProgram = state.read("program");
        let screen: ModelScreen = state.read("screen");
        let order = replayed.tell(&act.told, program.hides_without_the_keyboard);
        replayed.carry_out(order);
        let given = (
            name_of_the_order(order),
            name_of_the_stage(replayed.presses.stage()),
            replayed.shown,
        );
        let expected = (act.order.as_str(), program.stage.as_str(), screen.shown.0);
        if given != expected {
            return Err(format!(
                "step {index} ({}): the model has the order, the stage and the shown windows {expected:?}; the code has {given:?}",
                act.name
            ));
        }
    }
    Ok(())
}

#[test]
fn the_presses_are_decided_as_the_model_decides_them() {
    QUICK_TERMINAL.is_what_the_code_does(
        ("quickTerminalAsDesigned", "step"),
        &[
            "begin",
            "press",
            "giveTheKeyboard",
            "refuseTheKeyboard",
            "goTo",
            "closeTheWindowOfBefore",
            "pressTheKeyToClose",
            "endTheShell",
            "endTheApp",
            "takeTheScreenAway",
            "changeTheOption",
        ],
    );
}

#[test]
fn the_presses_are_not_decided_as_a_model_without_a_safeguard_decides_them() {
    QUICK_TERMINAL.is_not_what_the_code_does_in(&[
        "pressThatWaitsForTheKeyboard",
        "lateKeyboardThatIsBelieved",
        "refusalWithoutAnEnd",
        "hidingThatTakesTheKeyboard",
    ]);
}
