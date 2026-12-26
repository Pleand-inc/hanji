use hanji_configuration::pipe::fault::Fault as NotUnderstood;
use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::told::Told;

use crate::fault::{Fault, demand};

const BYTES_OF_A_LENGTH: usize = size_of::<u32>();

#[derive(PartialEq, Debug, Default)]
struct Heard {
    told: Vec<Result<Told, NotUnderstood>>,
    messages: Vec<Vec<u8>>,
    ended_by: Option<NotUnderstood>,
}

impl Heard {
    fn count_of_bytes(&self) -> usize {
        self.messages
            .iter()
            .map(|message| BYTES_OF_A_LENGTH + message.len())
            .sum()
    }
}

pub fn read_messages(bytes: &[u8]) -> Result<(), Fault> {
    let Some((length_of_a_piece, stream)) = bytes.split_first() else {
        return Ok(());
    };
    let at_once = heard_in(stream, stream.len());
    demand(
        at_once == heard_in(stream, usize::from(*length_of_a_piece)),
        "a stream in pieces has the messages of the same stream at once",
    )?;
    demand(
        at_once.count_of_bytes() <= stream.len(),
        "the messages hold no more bytes than came",
    )?;
    for (told, message) in at_once.told.iter().zip(&at_once.messages) {
        if told.is_ok() {
            check_the_end_of(message)?;
        }
    }
    Ok(())
}

fn heard_in(stream: &[u8], length_of_a_piece: usize) -> Heard {
    let mut incoming = Incoming::default();
    let mut heard = Heard::default();
    for piece in stream.chunks(length_of_a_piece.max(1)) {
        incoming.add(piece);
        loop {
            match incoming.message() {
                Ok(Some(message)) => {
                    heard.told.push(Told::read(&message));
                    heard.messages.push(message);
                }
                Ok(None) => break,
                Err(cause) => {
                    heard.ended_by = Some(cause);
                    return heard;
                }
            }
        }
    }
    heard
}

fn check_the_end_of(message: &[u8]) -> Result<(), Fault> {
    let without_its_last_byte = message.split_last().map_or(message, |(_, before)| before);
    demand(
        Told::read(without_its_last_byte) == Err(NotUnderstood::EndsEarly),
        "a message without its last byte ends early",
    )?;
    demand(
        Told::read(&[message, &[0]].concat()) == Err(NotUnderstood::GoesOn(1)),
        "a message with one more byte goes on",
    )
}

#[cfg(test)]
mod tests {
    use super::{heard_in, read_messages};

    const HANGUL: [u8; 7] = [3, 0, 0, 0, 0xED, 0x95, 0x9C];

    fn messages() -> Vec<Vec<u8>> {
        let key = [2, 1, 8, 0, 0, 0, 4, 0];
        let clipboard = [10, 7, 0, 0, 0, 2, 1, 0];
        vec![
            [[1].as_slice(), &[0; 16], &[0xF4, 1, 0, 0]].concat(),
            [key.as_slice(), &HANGUL.repeat(5)].concat(),
            vec![3, 0x38, 0, 2, 0, 2, 0],
            [[4].as_slice(), &HANGUL].concat(),
            [[5].as_slice(), &HANGUL].concat(),
            [[6, 1, 0, 2].as_slice(), &[0; 20]].concat(),
            [[7].as_slice(), &[0; 20], &[1]].concat(),
            vec![8],
            vec![9, 7, 0, 0, 0],
            [clipboard.as_slice(), &HANGUL].concat(),
            vec![11, 7, 0, 0, 0, 1],
            [[12].as_slice(), &[0; 24], &[1, 0], &HANGUL].concat(),
            vec![13, 1],
            vec![14, 7, 0, 0, 0],
            vec![15, 7, 0, 0, 0, 1],
            vec![16, 7, 0, 0, 0, 1],
            vec![17],
        ]
    }

    fn stream_of(messages: &[Vec<u8>]) -> Vec<u8> {
        messages
            .iter()
            .flat_map(|message| {
                let length = u32::try_from(message.len()).unwrap();
                [length.to_le_bytes().as_slice(), message].concat()
            })
            .collect()
    }

    #[test]
    fn a_message_of_each_kind_is_read_in_pieces_of_each_length() {
        let messages = messages();
        let stream = stream_of(&messages);
        let heard = heard_in(&stream, stream.len());
        assert_eq!(heard.messages, messages);
        for (told, message) in heard.told.iter().zip(&messages) {
            assert!(told.is_ok(), "{told:?} for {message:?}");
        }
        for length_of_a_piece in 0..=u8::MAX {
            let input = [&[length_of_a_piece], stream.as_slice()].concat();
            if let Err(fault) = read_messages(&input) {
                panic!("in pieces of {length_of_a_piece}: {fault}");
            }
        }
    }

    #[test]
    fn a_stream_that_is_refused_passes() {
        let refused: [&[u8]; 6] = [
            &[],
            &[1, 0, 0, 0, 0],
            &[1, 1, 0, 0, 1, 8],
            &[2, 1, 0, 0, 0, 18],
            &[3, 2, 0, 0, 0, 13, 2, 1, 0, 0, 0, 8],
            &[4, 5, 0, 0, 0, 4, 9],
        ];
        for bytes in refused {
            if let Err(fault) = read_messages(bytes) {
                panic!("{bytes:?}: {fault}");
            }
        }
    }
}
