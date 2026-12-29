use std::alloc::System;

use cap::Cap;
use hanji_protocol::fault::Fault as Malformed;
use hanji_protocol::first::{FirstFault, FirstMessage};
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::trust::FromApp;
use hanji_protocol::viewer::FromViewer;

use crate::fault::{Fault, demand};

const MOST_BYTES_BESIDE_WHAT_CAME: usize = 65_536;

#[global_allocator]
static SYSTEM: Cap<System> = Cap::new(System, usize::MAX);

#[derive(PartialEq, Debug)]
enum Told {
    First(FirstMessage),
    ByAViewer(FromViewer),
    ByTheApp(FromApp),
}

#[derive(Clone, Copy, Debug)]
enum Reader {
    OfTheFirst,
    OfAViewer(Purpose),
    OfTheApp,
}

type Found = Result<Option<(Told, usize)>, FirstFault>;

#[derive(PartialEq, Debug, Default)]
struct Heard {
    told: Vec<Told>,
    count_of_bytes: usize,
    ended_by: Option<FirstFault>,
}

fn told_at_the_start(
    came: &[u8],
    read: impl FnOnce(&[u8]) -> Result<Told, Malformed>,
) -> Result<Option<(Told, usize)>, Malformed> {
    let Some((message, rest)) = message_at_the_start(came)? else {
        return Ok(None);
    };
    read(message).map(|told| Some((told, rest.len())))
}

impl Reader {
    fn next_in(self, came: &[u8]) -> Found {
        match self {
            Self::OfTheFirst => FirstMessage::at_the_start(came)
                .map(|found| found.map(|(first, rest)| (Told::First(first), rest.len()))),
            Self::OfAViewer(purpose) => told_at_the_start(came, |message| {
                FromViewer::read(message, purpose).map(Told::ByAViewer)
            })
            .map_err(FirstFault::Faulty),
            Self::OfTheApp => {
                told_at_the_start(came, |message| FromApp::read(message).map(Told::ByTheApp))
                    .map_err(FirstFault::Faulty)
            }
        }
    }

    const fn after(self, told: &Told) -> Self {
        match told {
            Told::First(first) => Self::OfAViewer(first.purpose),
            Told::ByAViewer(_) | Told::ByTheApp(_) => self,
        }
    }
}

fn with_room_for<Answer>(bytes: usize, call: impl FnOnce() -> Answer) -> Result<Answer, Fault> {
    let limit = SYSTEM.allocated().saturating_add(bytes);
    demand(
        SYSTEM.set_limit(limit).is_ok(),
        "the memory can be limited before a message is read",
    )?;
    let answer = call();
    demand(
        SYSTEM.set_limit(usize::MAX).is_ok(),
        "the limit of the memory can be lifted after a message was read",
    )?;
    Ok(answer)
}

fn heard_in(
    stream: &[u8],
    (mut reader, length_of_a_piece): (Reader, usize),
) -> Result<Heard, Fault> {
    let mut came = Vec::with_capacity(stream.len());
    let mut heard = Heard::default();
    for piece in stream.chunks(length_of_a_piece.max(1)) {
        came.extend_from_slice(piece);
        loop {
            let room = came.len().saturating_add(MOST_BYTES_BESIDE_WHAT_CAME);
            match with_room_for(room, || reader.next_in(&came))? {
                Ok(Some((told, left))) => {
                    let handled = came.len().saturating_sub(left);
                    drop(came.drain(..handled));
                    heard.count_of_bytes = heard.count_of_bytes.saturating_add(handled);
                    reader = reader.after(&told);
                    heard.told.push(told);
                }
                Ok(None) => break,
                Err(cause) => {
                    heard.ended_by = Some(cause);
                    return Ok(heard);
                }
            }
        }
    }
    Ok(heard)
}

pub fn read_messages(bytes: &[u8]) -> Result<(), Fault> {
    let Some((length_of_a_piece, stream)) = bytes.split_first() else {
        return Ok(());
    };
    for reader in [Reader::OfTheFirst, Reader::OfTheApp] {
        let at_once = heard_in(stream, (reader, stream.len()))?;
        demand(
            at_once == heard_in(stream, (reader, usize::from(*length_of_a_piece)))?,
            "a stream in pieces has the messages of the same stream at once",
        )?;
        demand(
            at_once.count_of_bytes <= stream.len(),
            "the messages hold no more bytes than came",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use hanji_protocol::first::FirstMessage;
    use hanji_protocol::purpose::Purpose;
    use hanji_protocol::versions::SPOKEN;

    use super::{Heard, Reader, heard_in, read_messages};
    use crate::memory_of_the_process::for_this_test_alone;

    const BY_AN_ATTACHED_VIEWER: [&[u8]; 9] = [
        b"\x02\x07\x00\x06~/work\x06claude\x02\x07--model\x03x y\x00\x50\x18\x08\x10\x01",
        b"\x03\x07\x03\x50\x18\x08\x10",
        b"\x04\x07\x02\x03\x50\x18\x08\x10\x01\x02\xF4\x03\x04\x50\x18\x08\x10\x00",
        b"\x05\x01\x05\x01",
        b"\x06\x03\x50\x18\x08\x10",
        b"\x07\x03\x00\x01\x03ls\r",
        b"\x08\x03\x02\xF4\x03",
        b"\x09\x07\x03\x02\xD6\x26\x64",
        b"\x0A\xFF\xFE\xFD\x10\x20\x30",
    ];
    const BY_AN_AGENT: [&[u8]; 5] = [
        b"\x0B\x07\x02k9\x02s1\x00",
        b"\x0B\x07\x02k9\x02s1\x01\x03fix\x01\x05/work",
        b"\x0C\x07\x02k9\x00",
        b"\x0D\x07\x02k9\x01\x03fix\x00",
        b"\x0E\x07\x02s1\x03fix",
    ];
    const BY_THE_APP: [&[u8]; 7] = [
        b"\x41",
        b"\x42\x05",
        b"\x43\x00",
        b"\x44\x01",
        b"\x45mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm\x03abc",
        b"\x46",
        b"\x47\x01",
    ];

    fn stream_of(messages: &[&[u8]]) -> Vec<u8> {
        messages
            .iter()
            .flat_map(|message| {
                let length = u32::try_from(message.len()).unwrap();
                [length.to_le_bytes().as_slice(), message].concat()
            })
            .collect()
    }

    fn stream_of_a_viewer((purpose, messages): (Purpose, &[&[u8]])) -> Vec<u8> {
        let first = FirstMessage {
            versions: SPOKEN,
            purpose,
            version_of_the_program: "0.1.0".to_owned(),
        };
        [first.to_bytes().unwrap(), stream_of(messages)].concat()
    }

    fn heard_at_once(stream: &[u8], reader: Reader) -> Heard {
        match heard_in(stream, (reader, stream.len())) {
            Ok(heard) => heard,
            Err(fault) => panic!("{fault}"),
        }
    }

    #[test]
    fn a_message_of_each_kind_is_read_in_pieces_of_each_length() {
        let _memory = for_this_test_alone();
        let streams = [
            (
                stream_of_a_viewer((Purpose::Attach, &BY_AN_ATTACHED_VIEWER)),
                Reader::OfTheFirst,
                1 + BY_AN_ATTACHED_VIEWER.len(),
            ),
            (
                stream_of_a_viewer((Purpose::Report, &BY_AN_AGENT)),
                Reader::OfTheFirst,
                1 + BY_AN_AGENT.len(),
            ),
            (
                stream_of_a_viewer((Purpose::TakeOver, &[])),
                Reader::OfTheFirst,
                1,
            ),
            (stream_of(&BY_THE_APP), Reader::OfTheApp, BY_THE_APP.len()),
        ];
        for (stream, reader, count) in streams {
            let heard = heard_at_once(&stream, reader);
            assert_eq!(heard.ended_by, None);
            assert_eq!(heard.told.len(), count);
            assert_eq!(heard.count_of_bytes, stream.len());
            for length_of_a_piece in 0..=u8::MAX {
                let input = [&[length_of_a_piece], stream.as_slice()].concat();
                if let Err(fault) = read_messages(&input) {
                    panic!("in pieces of {length_of_a_piece}: {fault}");
                }
            }
        }
    }

    #[test]
    fn a_stream_that_is_refused_passes() {
        let _memory = for_this_test_alone();
        let before_the_first = stream_of(&BY_AN_ATTACHED_VIEWER);
        let of_another_purpose = stream_of_a_viewer((Purpose::Report, &BY_AN_ATTACHED_VIEWER));
        let goes_on = stream_of_a_viewer((Purpose::Attach, &[b"\x05\x01\x05\x01\x00"]));
        let names_more_than_came =
            stream_of_a_viewer((Purpose::Attach, &[b"\x04\x07\xFF\xFF\xFF\x7F"]));
        let longer_than_any = [0xFF; 5];
        for stream in [
            before_the_first.as_slice(),
            &of_another_purpose,
            &goes_on,
            &names_more_than_came,
            &longer_than_any,
        ] {
            assert!(heard_at_once(stream, Reader::OfTheFirst).ended_by.is_some());
            for length_of_a_piece in [1, 3, u8::MAX] {
                let input = [&[length_of_a_piece], stream].concat();
                if let Err(fault) = read_messages(&input) {
                    panic!("{stream:?} in pieces of {length_of_a_piece}: {fault}");
                }
            }
        }
        assert!(read_messages(&[]).is_ok());
    }
}
