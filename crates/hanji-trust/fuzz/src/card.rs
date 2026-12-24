use hanji_trust::bytes::Unreadable;
use hanji_trust::{Card, MOST_BYTES_OF_A_NAME};

use crate::beginning::{Beginning, card_named};
use crate::fault::{Fault, demand};

pub fn beginnings() -> Result<Vec<Beginning>, Unreadable> {
    [("one-letter", "a"), ("korean", "집 맥북")]
        .into_iter()
        .map(|(name, name_of_the_device)| {
            Ok(Beginning {
                name,
                bytes: card_named(name_of_the_device)?.to_bytes()?,
            })
        })
        .collect()
}

pub fn read_a_card(bytes: &[u8]) -> Result<(), Fault> {
    let Ok((card, rest)) = Card::at_the_start(bytes) else {
        return Ok(());
    };
    demand(
        (1..=MOST_BYTES_OF_A_NAME).contains(&card.name().len()),
        "the name of a card is within its bound",
    )?;
    let written = card.to_bytes().map_err(Fault::NotWritten)?;
    demand(
        [written.as_slice(), rest].concat() == bytes,
        "a card that is written again has the bytes that were read",
    )
}

#[cfg(test)]
mod tests {
    use super::{beginnings, read_a_card};
    use hanji_trust::{Card, MOST_BYTES_OF_A_NAME};

    #[test]
    fn each_beginning_is_a_card_that_is_read() {
        for beginning in beginnings().unwrap() {
            assert!(
                Card::at_the_start(&beginning.bytes).is_ok(),
                "{}",
                beginning.name
            );
            if let Err(fault) = read_a_card(&beginning.bytes) {
                panic!("{}: {fault}", beginning.name);
            }
        }
    }

    #[test]
    fn a_beginning_with_one_byte_changed_passes() {
        for beginning in beginnings().unwrap() {
            for place in 0..beginning.bytes.len() {
                for change in [1, 0x80, 0xFF] {
                    let mut card = beginning.bytes.clone();
                    card[place] ^= change;
                    if let Err(fault) = read_a_card(&card) {
                        panic!("{} at {place}: {fault}", beginning.name);
                    }
                }
            }
        }
    }

    #[test]
    fn a_card_with_bytes_after_it_passes() {
        for beginning in beginnings().unwrap() {
            assert!(read_a_card(&[beginning.bytes.as_slice(), b"rest"].concat()).is_ok());
        }
    }

    #[test]
    fn a_name_past_its_bound_and_bytes_that_are_no_card_pass() {
        let keys = &beginnings().unwrap()[0].bytes[..162];
        let length = u16::try_from(MOST_BYTES_OF_A_NAME + 1).unwrap();
        let name = "a".repeat(usize::from(length));
        let too_long = [keys, &length.to_be_bytes(), name.as_bytes()].concat();
        assert!(Card::at_the_start(&too_long).is_err());
        for bytes in [b"".as_slice(), b"no card", &[4; 200], &too_long] {
            assert!(read_a_card(bytes).is_ok());
        }
    }
}
