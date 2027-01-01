use hanji_lisp::{Call, Data};

use crate::complaint::{Complaint, unknown};
use crate::keys::{Combination, PressedKey};
use crate::layers::Layers;
use crate::pipe::told::{Modifier, Modifiers};

pub const KEY_OF_THE_ITEM_FOR_THE_SETTINGS: &str = "cmd+,";
const OPENS_THE_SETTINGS: &str = "open-settings";
const CODE_OF_THE_SPACE_BAR: u16 = 0x31;
const SIGN_OF_THE_SPACE_BAR: &str = " ";
const NAME_OF_THE_SPACE_BAR: &str = "Space";
const JOINT_ON_WINDOWS: &str = "+";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ShownKey {
    pub sign: String,
    pub held: Modifiers,
}

impl ShownKey {
    #[must_use]
    pub fn of(key: Combination) -> Option<Self> {
        let sign = match key.key {
            PressedKey::Sign(sign) => sign.to_string(),
            PressedKey::Named(CODE_OF_THE_SPACE_BAR) => SIGN_OF_THE_SPACE_BAR.to_owned(),
            PressedKey::Named(_) => return None,
        };
        Some(Self {
            sign,
            held: key.held.modifiers(),
        })
    }

    fn name(&self) -> String {
        if self.sign == SIGN_OF_THE_SPACE_BAR {
            NAME_OF_THE_SPACE_BAR.to_owned()
        } else {
            self.sign.to_uppercase()
        }
    }

    #[must_use]
    pub fn on_macos(&self) -> String {
        let signs = [
            (Modifier::Control, "⌃"),
            (Modifier::Option, "⌥"),
            (Modifier::Shift, "⇧"),
            (Modifier::Command, "⌘"),
        ];
        let held = signs
            .into_iter()
            .filter(|(modifier, _)| self.held.hold(*modifier))
            .map(|(_, sign)| sign.to_owned());
        held.chain([self.name()]).collect()
    }

    #[must_use]
    pub fn on_windows(&self) -> Option<String> {
        let held = names_on_windows(self.held)?;
        let parts: Vec<String> = held
            .into_iter()
            .map(str::to_owned)
            .chain([self.name()])
            .collect();
        Some(parts.join(JOINT_ON_WINDOWS))
    }

    fn on_this_system(&self) -> Option<String> {
        if cfg!(windows) {
            self.on_windows()
        } else {
            Some(self.on_macos())
        }
    }
}

fn names_on_windows(held: Modifiers) -> Option<Vec<&'static str>> {
    let holds = |modifier| held.hold(modifier);
    let (control, option) = (holds(Modifier::Control), holds(Modifier::Option));
    let shift = holds(Modifier::Shift);
    let (is_control, is_alt, is_shift) = if holds(Modifier::Command) {
        if control || option {
            return None;
        }
        (true, shift, true)
    } else if control && shift {
        return None;
    } else {
        (control, option, shift)
    };
    let names = [(is_control, "Ctrl"), (is_alt, "Alt"), (is_shift, "Shift")];
    let held = names.into_iter().filter(|(is_held, _)| *is_held);
    Some(held.map(|(_, name)| name).collect())
}

impl Layers {
    #[must_use]
    pub fn key_shown_for(&self, command: &str) -> Option<ShownKey> {
        self.keys_that_run(command)
            .into_iter()
            .filter_map(ShownKey::of)
            .find(|key| key.on_this_system().is_some())
    }

    #[must_use]
    pub fn key_of_an_item(&self, key: Combination) -> Option<ShownKey> {
        ShownKey::of(key).filter(|_| self.order_of(key).is_none())
    }

    pub(super) fn text_of_the_key_named_in(&self, call: &Call) -> Result<Data, Complaint> {
        let command = match call.arguments.first().map(|argument| &argument.data) {
            Some(Data::Symbol(command)) => command.as_str(),
            Some(_) | None => "",
        };
        if self.command(command).is_none() {
            return Err(unknown("command", (command, &self.names_of_the_commands())));
        }
        let of_the_item = || {
            let key = Combination::written(KEY_OF_THE_ITEM_FOR_THE_SETTINGS).ok()?;
            self.key_of_an_item(key)
                .filter(|_| command == OPENS_THE_SETTINGS)
        };
        let key = self.key_shown_for(command).or_else(of_the_item);
        let text = key.and_then(|key| key.on_this_system());
        Ok(Data::Text(text.unwrap_or_default()))
    }
}
