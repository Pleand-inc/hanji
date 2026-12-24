use hanji_channel::{Envelope, MOST_BYTES_OF_AN_ENVELOPE};

use crate::fault::{Fault, demand};

pub fn read_an_envelope(bytes: &[u8]) -> Result<(), Fault> {
    let Ok(envelope) = Envelope::read(bytes) else {
        return Ok(());
    };
    demand(
        bytes.len() <= MOST_BYTES_OF_AN_ENVELOPE,
        "an envelope is within its bound",
    )?;
    demand(
        envelope.to_bytes() == bytes,
        "an envelope that is written again has the bytes that were read",
    )
}

#[cfg(test)]
mod tests {
    use super::read_an_envelope;
    use hanji_channel::{Envelope, MOST_BYTES_OF_AN_ENVELOPE};
    use hanji_trust::DeviceId;

    #[test]
    fn an_envelope_of_each_kind_passes() {
        let device = DeviceId::from_bytes([9; 32]);
        for envelope in [
            Envelope::ToAMember(device, b"content".to_vec()),
            Envelope::FromAMember(device, Vec::new()),
            Envelope::NotConnected(device),
            Envelope::Statements(b"statements".to_vec()),
            Envelope::Ping(b"ping".to_vec()),
        ] {
            let bytes = envelope.to_bytes();
            assert!(Envelope::read(&bytes).is_ok(), "{envelope:?}");
            assert!(read_an_envelope(&bytes).is_ok(), "{envelope:?}");
        }
    }

    #[test]
    fn an_envelope_past_its_bound_and_bytes_that_are_none_pass() {
        let mut too_long = vec![0; MOST_BYTES_OF_AN_ENVELOPE + 1];
        too_long[1] = 4;
        assert!(Envelope::read(&too_long[..MOST_BYTES_OF_AN_ENVELOPE]).is_ok());
        assert!(Envelope::read(&too_long).is_err());
        for bytes in [&[][..], &[0], &[0, 6], &[1, 4], &[0, 1, 9], &too_long] {
            assert!(read_an_envelope(bytes).is_ok());
        }
    }
}
