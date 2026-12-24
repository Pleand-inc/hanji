use hanji_channel::Frame;

use crate::fault::{Fault, demand};

pub fn read_a_frame(bytes: &[u8]) -> Result<(), Fault> {
    let Ok(frame) = Frame::read(bytes) else {
        return Ok(());
    };
    demand(
        frame.to_bytes() == bytes,
        "a frame that is written again has the bytes that were read",
    )
}

#[cfg(test)]
mod tests {
    use super::read_a_frame;
    use hanji_channel::{EndReason, Frame};

    #[test]
    fn a_frame_of_each_kind_passes() {
        for frame in [
            Frame::Data(b"bytes".to_vec()),
            Frame::Statements(b"statements".to_vec()),
            Frame::Acknowledgement(1_000),
            Frame::Alive,
            Frame::End(EndReason::Age),
            Frame::Proof(vec![7; 64]),
        ] {
            let bytes = frame.to_bytes();
            assert!(Frame::read(&bytes).is_ok(), "{frame:?}");
            assert!(read_a_frame(&bytes).is_ok(), "{frame:?}");
        }
    }

    #[test]
    fn bytes_that_are_no_frame_pass() {
        for bytes in [&[][..], &[0], &[3, 1], &[4, 0], &[5, 11], &[7]] {
            assert!(Frame::read(bytes).is_err(), "{bytes:?}");
            assert!(read_a_frame(bytes).is_ok(), "{bytes:?}");
        }
    }
}
