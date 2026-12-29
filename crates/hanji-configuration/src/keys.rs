use std::fmt;

use hanji_lisp::Kind;

use crate::complaint::Complaint;
use crate::pipe::order::{BoundKey, BoundTo};
use crate::pipe::told::{Key, Letters, Modifier, Modifiers};

const NAMED_KEYS: [(&str, u16); 34] = [
    ("enter", 0x24),
    ("tab", 0x30),
    ("space", 0x31),
    ("escape", 0x35),
    ("backspace", 0x33),
    ("delete", 0x75),
    ("up", 0x7E),
    ("down", 0x7D),
    ("left", 0x7B),
    ("right", 0x7C),
    ("home", 0x73),
    ("end", 0x77),
    ("page-up", 0x74),
    ("page-down", 0x79),
    ("f1", 0x7A),
    ("f2", 0x78),
    ("f3", 0x63),
    ("f4", 0x76),
    ("f5", 0x60),
    ("f6", 0x61),
    ("f7", 0x62),
    ("f8", 0x64),
    ("f9", 0x65),
    ("f10", 0x6D),
    ("f11", 0x67),
    ("f12", 0x6F),
    ("f13", 0x69),
    ("f14", 0x6B),
    ("f15", 0x71),
    ("f16", 0x6A),
    ("f17", 0x40),
    ("f18", 0x4F),
    ("f19", 0x50),
    ("f20", 0x5A),
];
const JOINT: char = '+';
const END_OF_A_PREFIX: char = ':';
const EVERY_APP: &str = "global";
pub const KEY_OF_THE_APP: Combination = Combination {
    held: HeldKeys(HeldKey::Command.bit()),
    key: PressedKey::Sign('q'),
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HeldKey {
    Command,
    Control,
    Option,
    Shift,
}

impl HeldKey {
    pub const ALL: [Self; 4] = [Self::Command, Self::Control, Self::Option, Self::Shift];

    const fn bit(self) -> u8 {
        match self {
            Self::Command => 1,
            Self::Control => 2,
            Self::Option => 4,
            Self::Shift => 8,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Command => "cmd",
            Self::Control => "ctrl",
            Self::Option => "opt",
            Self::Shift => "shift",
        }
    }

    #[must_use]
    pub fn modifier(self) -> Modifier {
        match self {
            Self::Command => Modifier::Command,
            Self::Control => Modifier::Control,
            Self::Option => Modifier::Option,
            Self::Shift => Modifier::Shift,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct HeldKeys(u8);

impl HeldKeys {
    fn with(self, held: HeldKey) -> Self {
        Self(self.0 | held.bit())
    }

    #[must_use]
    pub fn hold(self, held: HeldKey) -> bool {
        self.0 & held.bit() != 0
    }

    #[must_use]
    pub fn modifiers(self) -> Modifiers {
        let held = HeldKey::ALL.into_iter().filter(|held| self.hold(*held));
        Modifiers::of(&held.map(HeldKey::modifier).collect::<Vec<_>>())
    }

    fn hold_one_besides_shift(self) -> bool {
        self.hold(HeldKey::Command) || self.hold(HeldKey::Control) || self.hold(HeldKey::Option)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PressedKey {
    Sign(char),
    Named(u16),
}

impl PressedKey {
    fn written(text: &str) -> Option<Self> {
        if let Some((_, code)) = NAMED_KEYS.iter().find(|(name, _)| *name == text) {
            return Some(Self::Named(*code));
        }
        let mut letters = text.chars().flat_map(char::to_lowercase);
        let letter = letters
            .next()
            .filter(|letter| !letter.is_whitespace() && !letter.is_control())?;
        letters.next().is_none().then_some(Self::Sign(letter))
    }

    fn is_a_function_key(self) -> bool {
        match self {
            Self::Sign(_) => false,
            Self::Named(code) => NAMED_KEYS
                .iter()
                .any(|(name, named)| *named == code && name.starts_with('f')),
        }
    }
}

impl From<PressedKey> for BoundTo {
    fn from(key: PressedKey) -> Self {
        match key {
            PressedKey::Sign(sign) => Self::Sign(sign.to_string()),
            PressedKey::Named(code) => Self::Code(code),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Combination {
    pub held: HeldKeys,
    pub key: PressedKey,
}

impl fmt::Display for Combination {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for held in HeldKey::ALL {
            if self.held.hold(held) {
                write!(formatter, "{}{JOINT}", held.word())?;
            }
        }
        match self.key {
            PressedKey::Sign(sign) => write!(formatter, "{sign}"),
            PressedKey::Named(code) => {
                let named = NAMED_KEYS.iter().find(|(_, named)| *named == code);
                formatter.write_str(named.map_or("", |(name, _)| name))
            }
        }
    }
}

fn divided(text: &str) -> (&str, &str) {
    if text == "+" {
        return ("", text);
    }
    text.strip_suffix("++")
        .map(|held| (held, "+"))
        .or_else(|| text.rsplit_once(JOINT))
        .unwrap_or(("", text))
}

fn held_keys_written(text: &str) -> Result<HeldKeys, Complaint> {
    let mut held_keys = HeldKeys::default();
    if text.is_empty() {
        return Ok(held_keys);
    }
    for word in text.split(JOINT) {
        let Some(held) = HeldKey::ALL.into_iter().find(|held| held.word() == word) else {
            return Err(Complaint::new(
                Kind::Value,
                format!("the key names the modifier `{word}`, which is none"),
            )
            .expecting("`cmd`, `ctrl`, `opt` or `shift`")
            .finding(format!("`{word}`")));
        };
        if held_keys.hold(held) {
            return Err(
                Complaint::new(Kind::Value, format!("`{word}` stands twice in the key"))
                    .expecting(format!("`{word}` once"))
                    .finding(format!("{text:?}")),
            );
        }
        held_keys = held_keys.with(held);
    }
    Ok(held_keys)
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Reach {
    ItsWindows,
    EveryApp { written: String },
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct WrittenKey {
    pub combination: Combination,
    pub reach: Reach,
}

fn prefix_and_key(text: &str) -> Option<(&str, &str)> {
    let (prefix, key) = text.split_once(END_OF_A_PREFIX)?;
    let is_a_word = !prefix.is_empty() && !prefix.contains(JOINT);
    is_a_word.then_some((prefix, key))
}

fn without_a_key(text: &str) -> Complaint {
    Complaint::new(Kind::Value, format!("no key stands after `{text}`"))
        .expecting("a key at the end")
        .finding(format!("{text:?}"))
}

impl WrittenKey {
    pub fn read(text: &str) -> Result<Self, Complaint> {
        let Some((prefix, key)) = prefix_and_key(text) else {
            return Ok(Self {
                combination: Combination::written(text)?,
                reach: Reach::ItsWindows,
            });
        };
        if prefix != EVERY_APP {
            let prefix = format!("`{prefix}{END_OF_A_PREFIX}`");
            return Err(Complaint::new(
                Kind::Value,
                format!("{prefix} before the key is no prefix of a key"),
            )
            .expecting(format!("`{EVERY_APP}{END_OF_A_PREFIX}` or no prefix"))
            .finding(prefix));
        }
        if key.is_empty() {
            return Err(without_a_key(text));
        }
        Ok(Self {
            combination: Combination::written(key)?,
            reach: Reach::EveryApp {
                written: text.to_owned(),
            },
        })
    }
}

impl Combination {
    pub fn written(text: &str) -> Result<Self, Complaint> {
        let (held, key) = divided(text);
        let is_without_a_key = key.is_empty() && !text.is_empty();
        let held = held_keys_written(held)?;
        if is_without_a_key {
            return Err(without_a_key(text));
        }
        let Some(key) = PressedKey::written(key) else {
            return Err(Complaint::new(
                Kind::Value,
                format!("`{key}` after the modifiers names no key"),
            )
            .expecting(
                "a letter, a digit, a sign, `enter`, `tab`, `space`, `escape`, `backspace`, \
                 `delete`, `up`, `down`, `left`, `right`, `home`, `end`, `page-up`, \
                 `page-down` or `f1` to `f20`",
            )
            .finding(format!("`{key}`")));
        };
        let combination = Self { held, key };
        if !held.hold_one_besides_shift() && !key.is_a_function_key() {
            return Err(Complaint::new(
                Kind::Value,
                format!("`{combination}` needs `cmd`, `ctrl` or `opt`"),
            )
            .expecting("a key with `cmd`, `ctrl` or `opt`, or `f1` to `f20`")
            .finding(format!("{text:?}")));
        }
        if combination == KEY_OF_THE_APP {
            return Err(
                Complaint::new(Kind::Value, "the app keeps `cmd+q` for its own end")
                    .expecting("another key")
                    .finding(format!("{text:?}")),
            );
        }
        Ok(combination)
    }

    #[must_use]
    pub fn pressed(key: &Key) -> Option<Self> {
        let mut held = HeldKeys::default();
        for one in HeldKey::ALL {
            if key.modifiers.hold(one.modifier()) {
                held = held.with(one);
            }
        }
        let is_named = NAMED_KEYS.iter().any(|(_, code)| *code == key.code);
        let pressed = if is_named {
            PressedKey::Named(key.code)
        } else {
            PressedKey::Sign(latin_sign_in(&key.letters, key.modifiers)?)
        };
        Some(Self { held, key: pressed })
    }

    #[must_use]
    pub fn for_the_window(self) -> Option<BoundKey> {
        if self.held.hold(HeldKey::Command) || self.held.hold(HeldKey::Control) {
            return None;
        }
        Some(BoundKey {
            is_with_shift: self.held.hold(HeldKey::Shift),
            is_with_option: self.held.hold(HeldKey::Option),
            key: self.key.into(),
        })
    }
}

#[must_use]
pub fn latin_sign_in(letters: &Letters, modifiers: Modifiers) -> Option<char> {
    let letters = [
        letters.with_command.as_str(),
        letters.without_modifiers.as_str(),
    ];
    let [with_command, plain] =
        letters.map(|text| text.chars().flat_map(char::to_lowercase).next());
    if modifiers.hold(Modifier::Command) {
        with_command.or(plain)
    } else {
        plain.filter(char::is_ascii).or(with_command).or(plain)
    }
}
