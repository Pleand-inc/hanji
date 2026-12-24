use crate::failure::Failure;
use hanji_trust::{BYTES_OF_A_CHANNEL_KEY, BYTES_OF_A_DIGEST, ChannelKey};
use snow::{Builder, HandshakeState, TransportState};
use zeroize::Zeroizing;

pub const MOST_BYTES_OF_A_SEALED_FRAME: usize = 65_535;
pub const BYTES_OF_A_TAG: usize = 16;
pub const MOST_BYTES_IN_A_FRAME: usize = MOST_BYTES_OF_A_SEALED_FRAME - BYTES_OF_A_TAG;

const HANDSHAKE_OF_A_CHANNEL: &str = "Noise_KK_25519_ChaChaPoly_SHA256";
const HANDSHAKE_OF_A_PAIRING: &str = "Noise_NNpsk0_25519_ChaChaPoly_SHA256";
const FRAMES_UNDER_ONE_KEY: u64 = 1_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Asking,
    Answering,
}

pub struct ChannelSecret(Zeroizing<[u8; BYTES_OF_A_CHANNEL_KEY]>);

impl ChannelSecret {
    #[must_use]
    pub fn from_bytes(bytes: [u8; BYTES_OF_A_CHANNEL_KEY]) -> Self {
        Self(Zeroizing::new(bytes))
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8; BYTES_OF_A_CHANNEL_KEY] {
        &self.0
    }

    pub fn make() -> Result<(Self, ChannelKey), Failure> {
        let pair = builder_for(HANDSHAKE_OF_A_CHANNEL)?
            .generate_keypair()
            .map_err(Failure::Noise)?;
        let private = Zeroizing::new(pair.private);
        let mut secret = Zeroizing::new([0; BYTES_OF_A_CHANNEL_KEY]);
        let mut public = [0; BYTES_OF_A_CHANNEL_KEY];
        secret
            .iter_mut()
            .zip(private.iter())
            .for_each(|(to, from)| *to = *from);
        public
            .iter_mut()
            .zip(pair.public)
            .for_each(|(to, from)| *to = from);
        Ok((Self(secret), ChannelKey::from_bytes(public)))
    }
}

fn builder_for(pattern: &str) -> Result<Builder<'_>, Failure> {
    Ok(Builder::new(pattern.parse().map_err(Failure::Noise)?))
}

fn built(builder: Builder<'_>, side: Side) -> Result<HandshakeState, Failure> {
    match side {
        Side::Asking => builder.build_initiator(),
        Side::Answering => builder.build_responder(),
    }
    .map_err(Failure::Noise)
}

pub fn handshake_of_a_channel(
    (own, other): (&ChannelSecret, &ChannelKey),
    prologue: &[u8],
    side: Side,
) -> Result<HandshakeState, Failure> {
    let builder = builder_for(HANDSHAKE_OF_A_CHANNEL)?
        .local_private_key(own.bytes())
        .and_then(|builder| builder.remote_public_key(other.bytes()))
        .and_then(|builder| builder.prologue(prologue))
        .map_err(Failure::Noise)?;
    built(builder, side)
}

pub fn handshake_of_a_pairing(
    key: &[u8; BYTES_OF_A_DIGEST],
    prologue: &[u8],
    side: Side,
) -> Result<HandshakeState, Failure> {
    let builder = builder_for(HANDSHAKE_OF_A_PAIRING)?
        .psk(0, key)
        .and_then(|builder| builder.prologue(prologue))
        .map_err(Failure::Noise)?;
    built(builder, side)
}

pub fn message_of(handshake: &mut HandshakeState) -> Result<Vec<u8>, Failure> {
    let mut message = vec![0; MOST_BYTES_OF_A_SEALED_FRAME];
    let length = handshake
        .write_message(&[], &mut message)
        .map_err(Failure::Noise)?;
    message.truncate(length);
    Ok(message)
}

pub fn takes_the_message(handshake: &mut HandshakeState, message: &[u8]) -> bool {
    let mut payload = vec![0; MOST_BYTES_OF_A_SEALED_FRAME];
    handshake.read_message(message, &mut payload) == Ok(0)
}

pub struct Line {
    transport: TransportState,
    handshake_hash: Vec<u8>,
    sealed: u64,
    opened: u64,
    is_broken: bool,
}

impl Line {
    pub fn after(handshake: HandshakeState) -> Result<Self, Failure> {
        Ok(Self {
            handshake_hash: handshake.get_handshake_hash().to_vec(),
            transport: handshake.into_transport_mode().map_err(Failure::Noise)?,
            sealed: 0,
            opened: 0,
            is_broken: false,
        })
    }

    pub fn handshake_hash(&self) -> &[u8] {
        &self.handshake_hash
    }

    pub fn seal(&mut self, plain: &[u8]) -> Result<Vec<u8>, Failure> {
        let mut sealed = vec![0; plain.len() + BYTES_OF_A_TAG];
        let length = self
            .transport
            .write_message(plain, &mut sealed)
            .map_err(Failure::Noise)?;
        sealed.truncate(length);
        self.sealed += 1;
        if self.sealed.is_multiple_of(FRAMES_UNDER_ONE_KEY) {
            self.transport.rekey_outgoing();
        }
        Ok(sealed)
    }

    pub fn open(&mut self, sealed: &[u8]) -> Option<Vec<u8>> {
        if self.is_broken {
            return None;
        }
        let mut plain = vec![0; sealed.len()];
        if let Ok(length) = self.transport.read_message(sealed, &mut plain) {
            plain.truncate(length);
            self.opened += 1;
            if self.opened.is_multiple_of(FRAMES_UNDER_ONE_KEY) {
                self.transport.rekey_incoming();
            }
            Some(plain)
        } else {
            self.is_broken = true;
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ChannelSecret, Line, Side, handshake_of_a_channel, handshake_of_a_pairing, message_of,
        takes_the_message,
    };
    use noise_protocol::patterns::{HandshakePattern, noise_kk, noise_nn_psk0};
    use noise_protocol::{HandshakeStateBuilder, U8Array};
    use noise_rust_crypto::{ChaCha20Poly1305, Sha256, X25519};
    use snow::HandshakeState;

    type OtherHandshake = noise_protocol::HandshakeState<X25519, ChaCha20Poly1305, Sha256>;

    fn other_handshake(
        pattern: HandshakePattern,
        keys: Option<(&[u8; 32], &[u8; 32])>,
        side: Side,
    ) -> OtherHandshake {
        let mut builder = HandshakeStateBuilder::<X25519>::new();
        builder
            .set_pattern(pattern)
            .set_is_initiator(side == Side::Asking)
            .set_prologue(b"prologue");
        if let Some((secret, public)) = keys {
            builder
                .set_s(U8Array::from_slice(secret))
                .set_rs(U8Array::from_slice(public));
        }
        builder.build_handshake_state()
    }

    fn agree(mut ours: HandshakeState, mut other: OtherHandshake, side: Side) {
        for turn in [Side::Asking, Side::Answering] {
            if turn == side {
                let message = message_of(&mut ours).unwrap();
                assert_eq!(other.read_message_vec(&message).unwrap(), b"");
            } else {
                let message = other.write_message_vec(b"").unwrap();
                assert!(takes_the_message(&mut ours, &message));
            }
        }
        let mut line = Line::after(ours).unwrap();
        assert_eq!(line.handshake_hash(), other.get_hash());
        let (of_the_asking, of_the_answering) = other.get_ciphers();
        let (mut theirs, mut mine) = match side {
            Side::Asking => (of_the_answering, of_the_asking),
            Side::Answering => (of_the_asking, of_the_answering),
        };
        for number in 0..1_001_u64 {
            let plain = frame_number(number);
            assert_eq!(
                mine.decrypt_vec(&line.seal(&plain).unwrap()),
                Ok(plain.clone())
            );
            assert_eq!(line.open(&theirs.encrypt_vec(&plain)), Some(plain));
            if number == 999 {
                mine.rekey();
                theirs.rekey();
            }
        }
    }

    #[test]
    fn the_handshake_of_a_channel_agrees_with_another_implementation_on_both_sides() {
        for side in [Side::Asking, Side::Answering] {
            let (our_secret, our_key) = ChannelSecret::make().unwrap();
            let (their_secret, their_key) = ChannelSecret::make().unwrap();
            let ours = handshake_of_a_channel((&our_secret, &their_key), b"prologue", side);
            let keys = Some((their_secret.bytes(), our_key.bytes()));
            let of_the_other = other_handshake(noise_kk(), keys, opposite(side));
            agree(ours.unwrap(), of_the_other, side);
        }
    }

    #[test]
    fn the_handshake_of_a_pairing_agrees_with_another_implementation_on_both_sides() {
        for side in [Side::Asking, Side::Answering] {
            let ours = handshake_of_a_pairing(&[7; 32], b"prologue", side);
            let mut of_the_other = other_handshake(noise_nn_psk0(), None, opposite(side));
            of_the_other.push_psk(&[7; 32]);
            agree(ours.unwrap(), of_the_other, side);
        }
    }

    const fn opposite(side: Side) -> Side {
        match side {
            Side::Asking => Side::Answering,
            Side::Answering => Side::Asking,
        }
    }

    #[test]
    fn a_frame_with_any_one_byte_changed_does_not_open() {
        let length = lines().0.seal(b"a frame of output").unwrap().len();
        for place in 0..length {
            let (mut sender, mut receiver) = lines();
            let mut sealed = sender.seal(b"a frame of output").unwrap();
            sealed[place] ^= 1;
            assert_eq!(receiver.open(&sealed), None, "byte {place}");
        }
    }

    fn lines() -> (Line, Line) {
        let mut asking = handshake_of_a_pairing(&[7; 32], b"room", Side::Asking).unwrap();
        let mut answering = handshake_of_a_pairing(&[7; 32], b"room", Side::Answering).unwrap();
        let first = message_of(&mut asking).unwrap();
        assert!(takes_the_message(&mut answering, &first));
        let second = message_of(&mut answering).unwrap();
        assert!(takes_the_message(&mut asking, &second));
        (
            Line::after(asking).unwrap(),
            Line::after(answering).unwrap(),
        )
    }

    fn frame_number(number: u64) -> Vec<u8> {
        number.to_be_bytes().to_vec()
    }

    fn reads_again(line: &mut Line, sealed: &[u8], place: u64) -> bool {
        line.transport.set_receiving_nonce(place);
        let mut plain = vec![0; sealed.len()];
        line.transport.read_message(sealed, &mut plain).is_ok()
    }

    #[test]
    fn the_thousand_and_first_frame_is_under_a_key_that_reads_none_of_the_thousand_before_it() {
        let (mut sender, mut receiver) = lines();
        let mut frames = Vec::new();
        for number in 0..999 {
            let sealed = sender.seal(&frame_number(number)).unwrap();
            assert_eq!(receiver.open(&sealed), Some(frame_number(number)));
            frames.push(sealed);
        }
        assert!(reads_again(&mut receiver, &frames[0], 0));
        receiver.transport.set_receiving_nonce(999);

        let thousandth = sender.seal(&frame_number(999)).unwrap();
        assert_eq!(receiver.open(&thousandth), Some(frame_number(999)));
        frames.push(thousandth);
        for (place, sealed) in (0..).zip(&frames) {
            assert!(!reads_again(&mut receiver, sealed, place), "frame {place}");
        }
        receiver.transport.set_receiving_nonce(1_000);

        let next = sender.seal(&frame_number(1_000)).unwrap();
        assert_eq!(receiver.open(&next), Some(frame_number(1_000)));
    }

    #[test]
    fn each_thousand_of_ten_thousand_frames_is_under_a_key_of_its_own() {
        let (mut sender, mut receiver) = lines();
        let mut first_of_each_thousand = Vec::<Vec<u8>>::new();
        for number in 0..10_000 {
            let sealed = sender.seal(&frame_number(number)).unwrap();
            assert_eq!(receiver.open(&sealed), Some(frame_number(number)));
            if number % 1_000 == 0 {
                for (place, earlier) in (0..).step_by(1_000).zip(&first_of_each_thousand) {
                    assert!(!reads_again(&mut receiver, earlier, place));
                }
                receiver.transport.set_receiving_nonce(number + 1);
                first_of_each_thousand.push(sealed);
            }
        }
    }

    #[test]
    fn a_line_that_met_a_changed_frame_opens_no_further_one() {
        let (mut sender, mut receiver) = lines();
        let mut changed = sender.seal(b"first").unwrap();
        changed[0] ^= 1;
        let unchanged = sender.seal(b"second").unwrap();
        assert_eq!(receiver.open(&changed), None);
        assert_eq!(receiver.open(&unchanged), None);
    }
}
