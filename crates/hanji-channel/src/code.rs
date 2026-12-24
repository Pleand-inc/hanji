use crate::failure::Failure;
use hanji_trust::in_parts_of_four;
use std::fmt;
use zeroize::Zeroizing;

const DIGITS_OF_A_ROOM: usize = 4;
const DIGITS_OF_A_SECRET: usize = 7;
const DIGITS_OF_A_CODE: usize = DIGITS_OF_A_ROOM + DIGITS_OF_A_SECRET + 1;
const ROOMS: u16 = 10_000;
const SECRETS: u32 = 10_000_000;
const DRAWS_THAT_GIVE_EACH_SECRET_AS_OFTEN: u32 = u32::MAX - u32::MAX % SECRETS;

const QUASIGROUP_OF_DAMM: [[u8; 10]; 10] = [
    [0, 3, 1, 7, 5, 9, 8, 6, 4, 2],
    [7, 0, 9, 2, 1, 5, 4, 8, 6, 3],
    [4, 2, 0, 6, 8, 7, 1, 3, 5, 9],
    [1, 7, 5, 0, 9, 8, 3, 4, 2, 6],
    [6, 1, 2, 3, 0, 4, 5, 9, 7, 8],
    [3, 6, 7, 4, 2, 0, 9, 5, 8, 1],
    [5, 8, 6, 9, 7, 2, 0, 1, 3, 4],
    [8, 9, 4, 5, 3, 6, 2, 0, 1, 7],
    [9, 4, 3, 8, 6, 1, 7, 2, 0, 5],
    [2, 5, 8, 1, 4, 3, 6, 7, 9, 0],
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotACode {
    NotTwelveDigits,
    ADigitIsWrong,
}

impl fmt::Display for NotACode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotTwelveDigits => "a code has 12 digits",
            Self::ADigitIsWrong => "the last digit does not fit the others",
        })
    }
}

pub struct Code {
    digits: Zeroizing<String>,
}

impl Code {
    pub fn draw(room: u16) -> Result<Self, Failure> {
        if room >= ROOMS {
            return Err(Failure::NotARoom(room));
        }
        loop {
            let draw = getrandom::u32().map_err(Failure::NoRandomNumbers)?;
            if let Some(secret) = secret_of_a_draw(draw) {
                return Ok(Self::of(room, secret));
            }
        }
    }

    fn of(room: u16, secret: u32) -> Self {
        let room = format!("{room:04}");
        let secret = Zeroizing::new(format!("{secret:07}"));
        let mut digits = Zeroizing::new(String::with_capacity(DIGITS_OF_A_CODE));
        digits.push_str(&room);
        digits.push_str(&secret);
        if let Some(check) = remainder_of(&digits) {
            digits.push(char::from(b'0' + check));
        }
        Self { digits }
    }

    pub fn typed(text: &str) -> Result<Self, NotACode> {
        let digits = Zeroizing::new(
            text.chars()
                .filter(|character| !character.is_whitespace())
                .collect::<String>(),
        );
        if digits.len() != DIGITS_OF_A_CODE || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(NotACode::NotTwelveDigits);
        }
        if remainder_of(&digits) == Some(0) {
            Ok(Self { digits })
        } else {
            Err(NotACode::ADigitIsWrong)
        }
    }

    #[must_use]
    pub fn room(&self) -> &str {
        self.digits.get(..DIGITS_OF_A_ROOM).unwrap_or_default()
    }

    pub(crate) fn secret(&self) -> &str {
        self.digits
            .get(DIGITS_OF_A_ROOM..DIGITS_OF_A_ROOM + DIGITS_OF_A_SECRET)
            .unwrap_or_default()
    }

    #[must_use]
    pub fn shown(&self) -> Zeroizing<String> {
        Zeroizing::new(in_parts_of_four(&self.digits))
    }
}

fn secret_of_a_draw(draw: u32) -> Option<u32> {
    (draw < DRAWS_THAT_GIVE_EACH_SECRET_AS_OFTEN).then_some(draw % SECRETS)
}

fn remainder_of(digits: &str) -> Option<u8> {
    digits.bytes().try_fold(0, |row: u8, byte| {
        let digit = byte.checked_sub(b'0')?;
        QUASIGROUP_OF_DAMM
            .get(usize::from(row))?
            .get(usize::from(digit))
            .copied()
    })
}

#[cfg(test)]
mod tests {
    use super::{Code, NotACode, SECRETS, remainder_of, secret_of_a_draw};

    #[test]
    fn a_code_ends_with_the_digit_that_the_scheme_of_damm_gives() {
        assert_eq!(remainder_of("572"), Some(4));
        assert_eq!(Code::of(4821, 7_301_942).shown().as_str(), "4821 7301 9426");
        assert_eq!(Code::of(7, 42).room(), "0007");
        assert_eq!(Code::of(7, 42).secret(), "0000042");
    }

    #[test]
    fn a_code_with_one_wrong_digit_is_no_code() {
        let digits = Code::of(4821, 7_301_942).digits;
        for place in 0..digits.len() {
            for digit in '0'..='9' {
                let mut typed = digits.chars().collect::<Vec<_>>();
                if typed[place] == digit {
                    continue;
                }
                typed[place] = digit;
                let typed = typed.into_iter().collect::<String>();
                assert!(
                    matches!(Code::typed(&typed), Err(NotACode::ADigitIsWrong)),
                    "{typed}"
                );
            }
        }
    }

    #[test]
    fn two_neighbouring_digits_that_differ_and_are_exchanged_give_no_code_from_whatever_row() {
        for before in ["", "4", "7", "1", "6", "3", "5", "8", "9", "2"] {
            for one in '0'..='9' {
                for other in '0'..='9' {
                    let row = remainder_of(&format!("{before}{one}{other}"));
                    let exchanged = remainder_of(&format!("{before}{other}{one}"));
                    assert_eq!(row == exchanged, one == other, "{before} {one} {other}");
                }
            }
        }
        let rows = ["", "4", "7", "1", "6", "3", "5", "8", "9", "2"].map(remainder_of);
        for row in 0..10 {
            assert!(rows.contains(&Some(row)), "no beginning leads to row {row}");
        }
    }

    #[test]
    fn a_code_is_read_with_spaces_and_without_them_and_nothing_else_is() {
        assert!(Code::typed("4821 7301 9426").is_ok());
        assert!(Code::typed("482173019426").is_ok());
        for text in [
            "",
            "4821 7301 942",
            "4821 7301 9426 0",
            "4821-7301-9426",
            "４８21 7301 9426",
        ] {
            assert!(
                matches!(Code::typed(text), Err(NotACode::NotTwelveDigits)),
                "{text}"
            );
        }
    }

    #[test]
    fn each_secret_comes_from_as_many_draws_as_any_other() {
        assert_eq!(secret_of_a_draw(0), Some(0));
        assert_eq!(secret_of_a_draw(SECRETS - 1), Some(9_999_999));
        assert_eq!(secret_of_a_draw(SECRETS), Some(0));
        assert_eq!(secret_of_a_draw(4_289_999_999), Some(9_999_999));
        assert_eq!(secret_of_a_draw(4_290_000_000), None);
        assert_eq!(secret_of_a_draw(u32::MAX), None);
    }

    #[test]
    fn a_thousand_codes_of_one_room_spread_over_the_secrets() {
        let mut secrets = (0..1_000)
            .map(|_| Code::draw(4821).unwrap().secret().to_owned())
            .collect::<Vec<_>>();
        secrets.sort();
        secrets.dedup();
        assert!(secrets.len() > 990, "{} differ", secrets.len());
        for first in '0'..='9' {
            assert!(
                secrets.iter().any(|secret| secret.starts_with(first)),
                "no secret starts with {first}"
            );
        }
        assert!(Code::draw(10_000).is_err());
    }
}
