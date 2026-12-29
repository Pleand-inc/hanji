use hanji_configuration::keys::latin_sign_in;
use hanji_configuration::pipe::order::{BoundTo, KeyFromEveryApp};
use hanji_configuration::pipe::told::{KeysNotTaken, Modifiers};

use crate::typing::{Held, LetterOfAKey};

const HIGHEST_NUMBER_OF_A_KEY: i32 = 0xBFFF;
const VK_F12: u16 = 0x7B;
const VIRTUAL_KEYS_OF_THE_NAMED_KEYS: [(u16, u16); 34] = [
    (0x24, 0x0D),
    (0x30, 0x09),
    (0x31, 0x20),
    (0x35, 0x1B),
    (0x33, 0x08),
    (0x75, 0x2E),
    (0x7E, 0x26),
    (0x7D, 0x28),
    (0x7B, 0x25),
    (0x7C, 0x27),
    (0x73, 0x24),
    (0x77, 0x23),
    (0x74, 0x21),
    (0x79, 0x22),
    (0x7A, 0x70),
    (0x78, 0x71),
    (0x63, 0x72),
    (0x76, 0x73),
    (0x60, 0x74),
    (0x61, 0x75),
    (0x62, 0x76),
    (0x64, 0x77),
    (0x65, 0x78),
    (0x6D, 0x79),
    (0x67, 0x7A),
    (0x6F, VK_F12),
    (0x69, 0x7C),
    (0x6B, 0x7D),
    (0x71, 0x7E),
    (0x6A, 0x7F),
    (0x40, 0x80),
    (0x4F, 0x81),
    (0x50, 0x82),
    (0x5A, 0x83),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Form {
    pub held: Held,
    pub virtual_key: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    AnotherProgramHasIt,
    Other,
}

pub trait HoldsKeys {
    fn take(&mut self, number: i32, form: Form) -> Result<(), Refusal>;
    fn give_back(&mut self, number: i32);
}

#[derive(Debug, Default)]
pub struct KeysToHold {
    asked: Vec<KeyFromEveryApp>,
    forms: Vec<Option<Form>>,
    taken: Vec<(i32, Form)>,
}

impl Form {
    #[must_use]
    pub fn of(key: &KeyFromEveryApp, layout: &[LetterOfAKey]) -> Option<Self> {
        let held = Held::that_is_told_as(key.modifiers)?;
        let virtual_key = match &key.key {
            BoundTo::Code(code) => VIRTUAL_KEYS_OF_THE_NAMED_KEYS
                .iter()
                .find(|(named, _)| named == code)
                .map(|(_, virtual_key)| *virtual_key),
            BoundTo::Sign(sign) => key_that_gives((sign, key.modifiers), layout),
        }?;
        (virtual_key != VK_F12).then_some(Self { held, virtual_key })
    }
}

fn key_that_gives((sign, modifiers): (&str, Modifiers), layout: &[LetterOfAKey]) -> Option<u16> {
    layout
        .iter()
        .find(|key| {
            latin_sign_in(&key.told(), modifiers).is_some_and(|given| sign.chars().eq([given]))
        })
        .map(|key| key.virtual_key)
}

impl KeysToHold {
    #[must_use]
    pub fn hang_on_the_layout(&self) -> bool {
        let mut keys = self.asked.iter().map(|asked| &asked.key);
        keys.any(|key| matches!(key, BoundTo::Sign(_)))
    }

    pub fn hold(
        &mut self,
        asked: Vec<KeyFromEveryApp>,
        (layout, system): (&[LetterOfAKey], &mut impl HoldsKeys),
    ) -> KeysNotTaken {
        self.forms = asked.iter().map(|key| Form::of(key, layout)).collect();
        self.asked = asked;
        self.ask(system)
    }

    pub fn follow(
        &mut self,
        (layout, system): (&[LetterOfAKey], &mut impl HoldsKeys),
    ) -> Option<KeysNotTaken> {
        let forms: Vec<_> = self.asked.iter().map(|key| Form::of(key, layout)).collect();
        if forms == self.forms {
            return None;
        }
        self.forms = forms;
        Some(self.ask(system))
    }

    pub fn ask(&mut self, system: &mut impl HoldsKeys) -> KeysNotTaken {
        let forms = &self.forms;
        self.taken.retain(|(number, form)| {
            let is_asked_for = forms.contains(&Some(*form));
            if !is_asked_for {
                system.give_back(*number);
            }
            is_asked_for
        });
        let mut not_taken = KeysNotTaken::default();
        for (key, form) in self.asked.iter().zip(forms) {
            let taken = form
                .ok_or(Refusal::Other)
                .and_then(|form| take_once(form, (&mut self.taken, system)));
            let refused = match taken {
                Ok(()) => continue,
                Err(Refusal::AnotherProgramHasIt) => &mut not_taken.of_other_programs,
                Err(Refusal::Other) => &mut not_taken.without_use,
            };
            refused.push(key.written.clone());
        }
        not_taken
    }
}

fn take_once(
    form: Form,
    (taken, system): (&mut Vec<(i32, Form)>, &mut impl HoldsKeys),
) -> Result<(), Refusal> {
    if taken.iter().any(|(_, held)| *held == form) {
        return Ok(());
    }
    let is_free = |number: &i32| taken.iter().all(|(in_use, _)| in_use != number);
    let number = (1..=HIGHEST_NUMBER_OF_A_KEY)
        .find(is_free)
        .ok_or(Refusal::Other)?;
    system.take(number, form)?;
    taken.push((number, form));
    Ok(())
}
