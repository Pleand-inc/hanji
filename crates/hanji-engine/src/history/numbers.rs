const FIRST_CODE_AFTER_THE_CONTROLS: u32 = 0x80;
const FIRST_SURROGATE: u32 = 0xD800;
const COUNT_OF_SURROGATES: u32 = 0x800;

pub fn character_of(number: u16) -> char {
    let code = u32::from(number) + FIRST_CODE_AFTER_THE_CONTROLS;
    let code = if code < FIRST_SURROGATE {
        code
    } else {
        code + COUNT_OF_SURROGATES
    };
    char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER)
}

pub fn number_of(character: char) -> u16 {
    let code = u32::from(character);
    let code = if code < FIRST_SURROGATE {
        code
    } else {
        code - COUNT_OF_SURROGATES
    };
    u16::try_from(code.saturating_sub(FIRST_CODE_AFTER_THE_CONTROLS)).unwrap_or(u16::MAX)
}

#[cfg(test)]
mod tests {
    use super::{character_of, number_of};

    #[test]
    fn every_number_has_a_character_of_its_own_that_is_no_control() {
        for number in 0..=u16::MAX {
            let character = character_of(number);
            assert!(!character.is_ascii(), "{number}");
            assert_eq!(number_of(character), number);
        }
    }
}
