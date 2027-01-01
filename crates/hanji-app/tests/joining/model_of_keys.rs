#![cfg(test)]

use std::collections::BTreeMap;

use hanji_app::keys::{Forms, bytes_of};
use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::{Clipboard, Key, Told};
use hanji_protocol::answer::{Outcome, Refusal, WouldStop};
use hanji_protocol::numbers::{RequestNumber, TabNumber};
use hanji_protocol::screen::Modes;
use hanji_protocol::tabs::TabChange;
use hanji_protocol::viewer::FromViewer;
use serde::Deserialize;
use serde::de::IgnoredAny;

#[path = "../../../../models/traces.rs"]
mod traces;

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::{
    BACKSPACE, ENTER, ESCAPE, command, control, letter, named, released, repeated,
};
use crate::world::{World, no_modes, tab};
use traces::{Model, Number, State};

const QUESTION: &str = r#"
(define-command 'close-the-tab-beside (lambda () (close-tab 3)))
(bind-key "cmd+e" 'close-the-tab-beside)
"#;
const TAB_BESIDE_THOSE_OF_THE_MODEL: u64 = 3;
const ITEM_THAT_PASTES: u32 = 5;
const BUTTON_FOR_A_NEW_TAB: u32 = 10;
const TERMINALS: [Number; 2] = [Number(1), Number(2)];
const LETTERS: [char; 4] = ['가', '나', '다', '라'];
const FLAGS_THAT_TELL_EACH_KEY_WITH_ITS_REPEATS_AND_RELEASE: u8 = 11;

const KEYS: Model = Model {
    file: "keys.qnt",
    replay,
};

#[derive(Deserialize)]
struct Map<Value> {
    #[serde(rename = "#map")]
    pairs: Vec<(Number, Value)>,
}

#[derive(Deserialize)]
struct Item {
    what: String,
    letters: Vec<Number>,
}

#[derive(Deserialize)]
struct Composition {
    letters: Vec<Number>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelWindow {
    focused: Number,
    is_active: bool,
    open: String,
    composition: Composition,
    got: Map<Vec<Item>>,
    ran: Vec<IgnoredAny>,
    presses: Number,
}

#[derive(Deserialize)]
struct Act {
    #[serde(rename = "act")]
    name: String,
    key: String,
    terminal: Number,
}

struct Replayed {
    world: World,
    composition: Vec<Number>,
    keys: BTreeMap<Number, String>,
    requests_for_a_tab: Vec<RequestNumber>,
}

fn modes_of_a_program() -> Modes {
    Modes {
        keyboard_flags: FLAGS_THAT_TELL_EACH_KEY_WITH_ITS_REPEATS_AND_RELEASE,
        ..no_modes()
    }
}

fn key_named(name: &str) -> Key {
    match name {
        "letter" => letter("a"),
        "backspace" => named(BACKSPACE),
        "enter" => named(ENTER),
        "control" => control("c"),
        "bound" => command("t"),
        "menu" => command("0"),
        _ => panic!("the model has the key {name}"),
    }
}

fn agent_of(terminal: Number) -> u64 {
    tab(number_of(terminal)).agent.0
}

fn number_of(tab: Number) -> u64 {
    u64::try_from(tab.0).unwrap()
}

fn text_of(presses: &[Number]) -> String {
    presses
        .iter()
        .map(|press| LETTERS[usize::try_from(press.0 - 1).unwrap()])
        .collect()
}

fn items_of(window: &ModelWindow, terminal: Number) -> &[Item] {
    window
        .got
        .pairs
        .iter()
        .find(|(number, _)| *number == terminal)
        .map(|(_, items)| items.as_slice())
        .unwrap()
}

fn is_a_request_for_a_tab(change: &TabChange) -> bool {
    match change {
        TabChange::Open(_) => true,
        TabChange::Close { .. }
        | TabChange::Move { .. }
        | TabChange::Name { .. }
        | TabChange::OpenDrawer { .. }
        | TabChange::CloseDrawer { .. } => false,
    }
}

fn hold_a_field(shapes: &[Shape]) -> bool {
    shapes.iter().any(|shape| match shape {
        Shape::Field(_) => true,
        Shape::Group { shapes, .. } => hold_a_field(shapes),
        Shape::Fill { .. }
        | Shape::Outline { .. }
        | Shape::Text { .. }
        | Shape::TurningSign { .. }
        | Shape::TerminalSample(_) => false,
    })
}

impl Replayed {
    fn new(states: &[State]) -> Self {
        let tabs = [TAB_BESIDE_THOSE_OF_THE_MODEL, 1, 2].map(tab).to_vec();
        let mut world = World::with(HolderOfATest::with(tabs), QUESTION);
        world.press_and_let_go(command("1"));
        for terminal in TERMINALS {
            world.use_modes(agent_of(terminal), modes_of_a_program());
        }
        world.forget();
        let changes_of_the_focus = states
            .iter()
            .filter(|state| state.read::<Act>("last").name == "focus");
        for _ in changes_of_the_focus {
            world.tell(Told::Pressed(BUTTON_FOR_A_NEW_TAB));
        }
        let mut replayed = Self {
            world,
            composition: Vec::new(),
            keys: BTreeMap::new(),
            requests_for_a_tab: Vec::new(),
        };
        replayed.requests_for_a_tab = replayed.asked_for_a_tab();
        replayed.world.forget();
        replayed
    }

    fn asked_for_a_tab(&self) -> Vec<RequestNumber> {
        self.world
            .holder
            .heard
            .iter()
            .filter_map(|message| {
                if let FromViewer::ChangeTabs(asked) = message
                    && is_a_request_for_a_tab(&asked.change)
                {
                    Some(asked.request)
                } else {
                    None
                }
            })
            .collect()
    }

    fn compose(&mut self) {
        self.world.compose(&text_of(&self.composition));
    }

    fn confirm(&mut self) {
        if !self.composition.is_empty() {
            let text = text_of(&std::mem::take(&mut self.composition));
            self.world.confirm(&text);
        }
    }

    fn confirm_when_the_app_asks(&mut self) {
        if self.world.has_told(&Order::EndTheComposition) {
            self.confirm();
        }
    }

    fn what_is_open(&self) -> &'static str {
        let app = &self.world.session.app;
        if hold_a_field(&app.scene.panels) {
            "field"
        } else if app.a_question_or_field_takes_the_keys {
            "question"
        } else {
            "nothing"
        }
    }

    fn press(&mut self, name: &str, number: Number) {
        self.keys.insert(number, name.to_owned());
        if name == "letter" && self.what_is_open() == "nothing" {
            self.composition.push(number);
            self.compose();
        } else if name == "backspace" && self.composition.pop().is_some() {
            self.compose();
        } else {
            self.confirm();
            self.world.press(key_named(name));
        }
    }

    fn paste(&mut self, number: Number) {
        self.confirm();
        self.world.tell(Told::Chosen(ITEM_THAT_PASTES));
        let text = Clipboard::Text(text_of(&[number]));
        self.world.give_the_clipboard(text);
    }

    fn focus(&mut self, terminal: Number) {
        let request = self.requests_for_a_tab.remove(0);
        let shown = Outcome::AcceptedWithTab(TabNumber(number_of(terminal)));
        self.world.holder.answer(request, shown);
        self.world.settle();
    }

    fn open_the_field_for_a_name(&mut self) {
        self.confirm();
        self.world.press_and_let_go(command("r"));
    }

    fn open_a_question(&mut self) {
        self.confirm();
        self.world.press(command("e"));
        let needs_an_answer = Refusal::NeedsConfirmation(WouldStop::TheAgent);
        self.world.holder.refuse_the_last(needs_an_answer);
        self.world.settle();
        self.world.press(released(command("e")));
    }

    fn leave_the_app(&mut self) {
        self.confirm();
        self.world
            .change_the_window(|window| window.is_active = false);
    }

    fn end_a_terminal(&mut self, terminal: Number) {
        let mut tabs = self.world.holder.tabs.clone();
        tabs.retain(|held| held.number != TabNumber(number_of(terminal)));
        self.world.tell_the_tabs(tabs);
    }

    fn act(&mut self, act: &Act, presses: Number) {
        match act.name.as_str() {
            "press" => self.press(&act.key, presses),
            "repeat" => self.world.press(repeated(key_named(&act.key))),
            "release" => self.world.press(released(key_named(&act.key))),
            "paste" => self.paste(presses),
            "focus" => self.focus(act.terminal),
            "openAField" => self.open_the_field_for_a_name(),
            "openAQuestion" => self.open_a_question(),
            "closeWithEscape" => self.world.press_and_let_go(named(ESCAPE)),
            "leaveTheApp" => self.leave_the_app(),
            "comeBack" => self
                .world
                .change_the_window(|window| window.is_active = true),
            "endATerminal" => self.end_a_terminal(act.terminal),
            other => panic!("the model has the act {other}"),
        }
        self.confirm_when_the_app_asks();
    }

    fn bytes_of_an_item(&self, item: &Item) -> Vec<u8> {
        let forms = Forms {
            modes: modes_of_a_program(),
            option_is_alt: true,
        };
        let key = || key_named(&self.keys[&item.letters[0]]);
        match item.what.as_str() {
            "press" => bytes_of(&key(), forms),
            "repeat" => bytes_of(&repeated(key()), forms),
            "release" => bytes_of(&released(key()), forms),
            "text" | "paste" => text_of(&item.letters).into_bytes(),
            what => panic!("a program of the model gets {what}"),
        }
    }

    fn got_what_the_model_gave(
        &self,
        terminal: Number,
        (before, after): (&ModelWindow, &ModelWindow),
    ) -> Result<(), String> {
        let count_before = items_of(before, terminal).len();
        let mut expected: Vec<Vec<u8>> = items_of(after, terminal)[count_before..]
            .iter()
            .map(|item| self.bytes_of_an_item(item))
            .collect();
        let mut got: Vec<Vec<u8>> = self
            .world
            .holder
            .inputs_of(agent_of(terminal))
            .into_iter()
            .map(|(_, bytes)| bytes)
            .collect();
        let releases_every_key = before.is_active && !after.is_active;
        if releases_every_key {
            expected.sort();
            got.sort();
        }
        if got == expected {
            return Ok(());
        }
        let written = |inputs: &[Vec<u8>]| -> Vec<String> {
            inputs
                .iter()
                .map(|input| String::from_utf8_lossy(input).into_owned())
                .collect()
        };
        Err(format!(
            "the program of terminal {} got {:?} and not {:?}",
            terminal.0,
            written(&got),
            written(&expected)
        ))
    }

    fn is_as_in(&self, (before, after): (&ModelWindow, &ModelWindow)) -> Result<(), String> {
        for terminal in TERMINALS {
            self.got_what_the_model_gave(terminal, (before, after))?;
        }
        let ran = self.asked_for_a_tab().len();
        if ran != after.ran.len() - before.ran.len() {
            return Err(format!("the command of the bound key ran {ran} times"));
        }
        let app = (
            self.world.shown_tab(),
            self.what_is_open(),
            self.composition.as_slice(),
        );
        let model = (
            Some(number_of(after.focused)),
            after.open.as_str(),
            after.composition.letters.as_slice(),
        );
        if app == model {
            Ok(())
        } else {
            Err(format!(
                "the shown tab, what is open over it, and the composition are {app:?} \
                 and not {model:?}"
            ))
        }
    }

    fn follow(&mut self, states: &[State]) -> Result<(), String> {
        for (step, pair) in states.windows(2).enumerate() {
            let [before, after] = pair else {
                continue;
            };
            let act: Act = after.read("last");
            let windows: (ModelWindow, ModelWindow) = (before.read("window"), after.read("window"));
            self.act(&act, windows.1.presses);
            self.is_as_in((&windows.0, &windows.1))
                .map_err(|difference| {
                    let Act { name, key, .. } = &act;
                    format!("step {}, {name} {key}: {difference}", step + 1)
                })?;
            if !self.asked_for_a_tab().is_empty() {
                self.world.holder.refuse_the_last(Refusal::TooManyTabs);
                self.world.settle();
            }
            self.world.forget();
        }
        Ok(())
    }
}

fn replay(states: &[State]) -> Result<(), String> {
    Replayed::new(states).follow(states)
}

#[test]
fn the_app_does_what_the_model_of_the_keys_does() {
    KEYS.is_what_the_code_does(
        ("keysAsDesigned", "step"),
        &[
            "begin",
            "press",
            "repeat",
            "release",
            "paste",
            "focus",
            "openAField",
            "openAQuestion",
            "closeWithEscape",
            "leaveTheApp",
            "comeBack",
            "endATerminal",
        ],
    );
}

#[test]
fn the_app_does_not_what_the_model_does_without_a_safeguard() {
    KEYS.is_not_what_the_code_does_in(&[
        "pressWithTwoPlaces",
        "releaseThatFollowsTheFocus",
        "keyThatOvertakesTheSyllable",
        "syllableThatFollowsTheFocus",
        "syllableThatIsConfirmedTwice",
        "keyThatIsNeverReleased",
    ]);
}
