#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Letter(char),
    Number {
        old: u8,
        kitty: u16,
    },
    ControlByte {
        byte: u8,
    },
    Keypad {
        sign: char,
        letter: char,
        kitty: u16,
    },
    KeypadEnter,
}

const LETTER_OF_THE_ENTER_OF_THE_KEYPAD: char = 'M';
pub const KITTY_NUMBER_OF_THE_ENTER_OF_THE_KEYPAD: u16 = 57_414;
pub const FIRST_KITTY_NUMBER_OUTSIDE_THE_OLD_FORM: u16 = 57_344;
pub const CARRIAGE_RETURN: u8 = 0x0D;
pub const TAB: u8 = 0x09;
pub const BACKSPACE: u8 = 0x7F;
pub const ESCAPE: u8 = 0x1B;

pub const CODE_OF_ENTER: u16 = 0x24;
pub const CODE_OF_ESCAPE: u16 = 0x35;
pub const CODE_OF_THE_ENTER_OF_THE_KEYPAD: u16 = 0x4C;
pub const CODE_OF_BACKSPACE: u16 = 0x33;
pub const CODE_OF_DELETE: u16 = 0x75;
pub const CODE_OF_TAB: u16 = 0x30;
pub const CODE_OF_SPACE: u16 = 0x31;
pub const CODE_OF_THE_LEFT_ARROW: u16 = 0x7B;
pub const CODE_OF_THE_RIGHT_ARROW: u16 = 0x7C;
pub const CODE_OF_THE_DOWN_ARROW: u16 = 0x7D;
pub const CODE_OF_THE_UP_ARROW: u16 = 0x7E;
pub const CODE_OF_HOME: u16 = 0x73;
pub const CODE_OF_END: u16 = 0x77;
pub const CODE_OF_INSERT: u16 = 0x72;

const KEYS_WITHOUT_A_TEXT: [(u16, Place); 50] = [
    (0x7E, Place::Letter('A')),
    (0x7D, Place::Letter('B')),
    (0x7C, Place::Letter('C')),
    (0x7B, Place::Letter('D')),
    (0x73, Place::Letter('H')),
    (0x77, Place::Letter('F')),
    (0x7A, Place::Letter('P')),
    (0x78, Place::Letter('Q')),
    (0x63, Place::Letter('R')),
    (0x76, Place::Letter('S')),
    (CODE_OF_INSERT, Place::Number { old: 2, kitty: 2 }),
    (0x75, Place::Number { old: 3, kitty: 3 }),
    (0x74, Place::Number { old: 5, kitty: 5 }),
    (0x79, Place::Number { old: 6, kitty: 6 }),
    (0x60, Place::Number { old: 15, kitty: 15 }),
    (0x61, Place::Number { old: 17, kitty: 17 }),
    (0x62, Place::Number { old: 18, kitty: 18 }),
    (0x64, Place::Number { old: 19, kitty: 19 }),
    (0x65, Place::Number { old: 20, kitty: 20 }),
    (0x6D, Place::Number { old: 21, kitty: 21 }),
    (0x67, Place::Number { old: 23, kitty: 23 }),
    (0x6F, Place::Number { old: 24, kitty: 24 }),
    (
        0x69,
        Place::Number {
            old: 25,
            kitty: 57_376,
        },
    ),
    (
        0x6B,
        Place::Number {
            old: 26,
            kitty: 57_377,
        },
    ),
    (
        0x71,
        Place::Number {
            old: 28,
            kitty: 57_378,
        },
    ),
    (
        0x6A,
        Place::Number {
            old: 29,
            kitty: 57_379,
        },
    ),
    (
        0x40,
        Place::Number {
            old: 31,
            kitty: 57_380,
        },
    ),
    (
        0x4F,
        Place::Number {
            old: 32,
            kitty: 57_381,
        },
    ),
    (
        0x50,
        Place::Number {
            old: 33,
            kitty: 57_382,
        },
    ),
    (
        0x5A,
        Place::Number {
            old: 34,
            kitty: 57_383,
        },
    ),
    (
        CODE_OF_ENTER,
        Place::ControlByte {
            byte: CARRIAGE_RETURN,
        },
    ),
    (0x30, Place::ControlByte { byte: TAB }),
    (0x33, Place::ControlByte { byte: BACKSPACE }),
    (CODE_OF_ESCAPE, Place::ControlByte { byte: ESCAPE }),
    (
        0x52,
        Place::Keypad {
            sign: '0',
            letter: 'p',
            kitty: 57_399,
        },
    ),
    (
        0x53,
        Place::Keypad {
            sign: '1',
            letter: 'q',
            kitty: 57_400,
        },
    ),
    (
        0x54,
        Place::Keypad {
            sign: '2',
            letter: 'r',
            kitty: 57_401,
        },
    ),
    (
        0x55,
        Place::Keypad {
            sign: '3',
            letter: 's',
            kitty: 57_402,
        },
    ),
    (
        0x56,
        Place::Keypad {
            sign: '4',
            letter: 't',
            kitty: 57_403,
        },
    ),
    (
        0x57,
        Place::Keypad {
            sign: '5',
            letter: 'u',
            kitty: 57_404,
        },
    ),
    (
        0x58,
        Place::Keypad {
            sign: '6',
            letter: 'v',
            kitty: 57_405,
        },
    ),
    (
        0x59,
        Place::Keypad {
            sign: '7',
            letter: 'w',
            kitty: 57_406,
        },
    ),
    (
        0x5B,
        Place::Keypad {
            sign: '8',
            letter: 'x',
            kitty: 57_407,
        },
    ),
    (
        0x5C,
        Place::Keypad {
            sign: '9',
            letter: 'y',
            kitty: 57_408,
        },
    ),
    (
        0x41,
        Place::Keypad {
            sign: '.',
            letter: 'n',
            kitty: 57_409,
        },
    ),
    (
        0x4B,
        Place::Keypad {
            sign: '/',
            letter: 'o',
            kitty: 57_410,
        },
    ),
    (
        0x43,
        Place::Keypad {
            sign: '*',
            letter: 'j',
            kitty: 57_411,
        },
    ),
    (
        0x4E,
        Place::Keypad {
            sign: '-',
            letter: 'm',
            kitty: 57_412,
        },
    ),
    (
        0x45,
        Place::Keypad {
            sign: '+',
            letter: 'k',
            kitty: 57_413,
        },
    ),
    (CODE_OF_THE_ENTER_OF_THE_KEYPAD, Place::KeypadEnter),
];

const LETTERS_OF_THE_US_LAYOUT: [(u16, char); 47] = [
    (0, 'a'),
    (1, 's'),
    (2, 'd'),
    (3, 'f'),
    (4, 'h'),
    (5, 'g'),
    (6, 'z'),
    (7, 'x'),
    (8, 'c'),
    (9, 'v'),
    (11, 'b'),
    (12, 'q'),
    (13, 'w'),
    (14, 'e'),
    (15, 'r'),
    (16, 'y'),
    (17, 't'),
    (18, '1'),
    (19, '2'),
    (20, '3'),
    (21, '4'),
    (22, '6'),
    (23, '5'),
    (24, '='),
    (25, '9'),
    (26, '7'),
    (27, '-'),
    (28, '8'),
    (29, '0'),
    (30, ']'),
    (31, 'o'),
    (32, 'u'),
    (33, '['),
    (34, 'i'),
    (35, 'p'),
    (37, 'l'),
    (38, 'j'),
    (39, '\''),
    (40, 'k'),
    (41, ';'),
    (42, '\\'),
    (43, ','),
    (44, '/'),
    (45, 'n'),
    (46, 'm'),
    (47, '.'),
    (50, '`'),
];

const KITTY_NUMBERS_OF_THE_MODIFIERS: [(u16, u16); 7] = [
    (56, 57_441),
    (59, 57_442),
    (58, 57_443),
    (60, 57_447),
    (62, 57_448),
    (61, 57_449),
    (57, 57_358),
];

#[must_use]
pub fn place_of(code: u16) -> Option<Place> {
    let mut places = KEYS_WITHOUT_A_TEXT.iter();
    places
        .find(|(held, _)| *held == code)
        .map(|(_, place)| *place)
}

#[must_use]
pub fn letter_of_the_us_layout(code: u16) -> Option<char> {
    let mut letters = LETTERS_OF_THE_US_LAYOUT.iter();
    letters
        .find(|(held, _)| *held == code)
        .map(|(_, letter)| *letter)
}

#[must_use]
pub fn kitty_number_of_a_modifier(code: u16) -> Option<u16> {
    let mut numbers = KITTY_NUMBERS_OF_THE_MODIFIERS.iter();
    numbers
        .find(|(held, _)| *held == code)
        .map(|(_, number)| *number)
}

impl Place {
    #[must_use]
    pub fn letter_in_the_application_form(self) -> Option<char> {
        match self {
            Self::Keypad { letter, .. } => Some(letter),
            Self::KeypadEnter => Some(LETTER_OF_THE_ENTER_OF_THE_KEYPAD),
            Self::Letter(_) | Self::Number { .. } | Self::ControlByte { .. } => None,
        }
    }

    #[must_use]
    pub fn sign(self) -> Option<char> {
        match self {
            Self::Keypad { sign, .. } => Some(sign),
            Self::KeypadEnter
            | Self::Letter(_)
            | Self::Number { .. }
            | Self::ControlByte { .. } => None,
        }
    }
}
