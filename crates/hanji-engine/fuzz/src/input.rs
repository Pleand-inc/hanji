use hanji_engine::terminal::Size;
use hanji_engine_reference::pieces::{Piece, Stream};

const BYTE_BEFORE_A_SIZE: u8 = 0xFF;
const FEWEST_COLUMNS: u16 = 2;
const FEWEST_ROWS: u16 = 1;

#[must_use]
pub fn stream_in(bytes: &[u8]) -> Stream {
    let (size, rest) = size_and_rest_of(bytes);
    let mut parts = rest.split(|byte| *byte == BYTE_BEFORE_A_SIZE);
    let mut stream = Stream::of_output(size, parts.next().unwrap_or_default());
    for part in parts {
        let (size, output) = size_and_rest_of(part);
        stream
            .pieces
            .extend([Piece::Size(size), Piece::Output(output.to_vec())]);
    }
    stream
}

fn size_and_rest_of(bytes: &[u8]) -> (Size, &[u8]) {
    let (size, rest) = bytes.split_at(bytes.len().min(2));
    let number = |place: usize| u16::from(size.get(place).copied().unwrap_or(0));
    let size = Size {
        columns: FEWEST_COLUMNS + number(0),
        rows: FEWEST_ROWS + number(1),
    };
    (size, rest)
}

#[cfg(test)]
mod tests {
    use super::stream_in;
    use hanji_engine::terminal::Size;
    use hanji_engine_reference::pieces::{Piece, Stream};

    #[test]
    fn the_first_two_bytes_are_the_size() {
        let size = Size {
            columns: 80,
            rows: 24,
        };
        assert_eq!(
            stream_in(b"\x4E\x17abc"),
            Stream::of_output(size, b"abc".as_slice())
        );
    }

    #[test]
    fn an_empty_input_is_the_smallest_terminal() {
        let size = Size {
            columns: 2,
            rows: 1,
        };
        assert_eq!(stream_in(b""), Stream::of_output(size, b""));
    }

    #[test]
    fn a_byte_ff_changes_the_size() {
        assert_eq!(
            stream_in(b"\x08\x02ab\xFF\x04\x01c").pieces,
            [
                Piece::Output(b"ab".to_vec()),
                Piece::Size(Size {
                    columns: 6,
                    rows: 2
                }),
                Piece::Output(b"c".to_vec()),
            ]
        );
    }
}
