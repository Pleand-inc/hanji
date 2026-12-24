use crate::refusal::Refusal;

const SIGNS_OF_A_GROUP: usize = 4;
const BYTES_OF_A_GROUP: usize = 3;
const BITS_OF_A_SIGN: usize = 6;

pub const fn most_bytes_in(signs: usize) -> usize {
    signs * BYTES_OF_A_GROUP / SIGNS_OF_A_GROUP
}

pub fn text_in(data: &[u8]) -> Result<String, Refusal> {
    let Ok(text) = String::from_utf8(bytes_in(data)?) else {
        return Err(Refusal::NotTaken);
    };
    Ok(text)
}

fn bytes_in(data: &[u8]) -> Result<Vec<u8>, Refusal> {
    let signs = without_padding(data)?;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(signs.len().div_ceil(SIGNS_OF_A_GROUP) * BYTES_OF_A_GROUP)?;
    for group in signs.chunks(SIGNS_OF_A_GROUP) {
        if group.len() == 1 {
            return Err(Refusal::NotTaken);
        }
        let mut bits: u32 = 0;
        for sign in group {
            bits = (bits << BITS_OF_A_SIGN) | value_of(*sign).ok_or(Refusal::NotTaken)?;
        }
        let missing = SIGNS_OF_A_GROUP - group.len();
        let [_, decoded @ ..] = (bits << (missing * BITS_OF_A_SIGN)).to_be_bytes();
        bytes.extend(decoded.iter().take(BYTES_OF_A_GROUP - missing));
    }
    Ok(bytes)
}

fn without_padding(data: &[u8]) -> Result<&[u8], Refusal> {
    match data {
        [signs @ .., b'=', b'='] | [signs @ .., b'='] => {
            if data.len().is_multiple_of(SIGNS_OF_A_GROUP) {
                Ok(signs)
            } else {
                Err(Refusal::NotTaken)
            }
        }
        _ => Ok(data),
    }
}

fn value_of(sign: u8) -> Option<u32> {
    let value = match sign {
        b'A'..=b'Z' => sign - b'A',
        b'a'..=b'z' => sign - b'a' + 26,
        b'0'..=b'9' => sign - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    };
    Some(u32::from(value))
}

#[cfg(test)]
mod tests {
    use super::{bytes_in, text_in};
    use crate::refusal::Refusal;

    #[test]
    fn every_sign_has_its_value() {
        let signs = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let bytes = bytes_in(signs).unwrap();
        assert_eq!(
            bytes,
            [
                0x00, 0x10, 0x83, 0x10, 0x51, 0x87, 0x20, 0x92, 0x8B, 0x30, 0xD3, 0x8F, 0x41, 0x14,
                0x93, 0x51, 0x55, 0x97, 0x61, 0x96, 0x9B, 0x71, 0xD7, 0x9F, 0x82, 0x18, 0xA3, 0x92,
                0x59, 0xA7, 0xA2, 0x9A, 0xAB, 0xB2, 0xDB, 0xAF, 0xC3, 0x1C, 0xB3, 0xD3, 0x5D, 0xB7,
                0xE3, 0x9E, 0xBB, 0xF3, 0xDF, 0xBF,
            ]
        );
    }

    #[test]
    fn a_text_of_each_length_is_read_with_and_without_its_padding() {
        for (data, text) in [
            ("", ""),
            ("YQ==", "a"),
            ("YQ", "a"),
            ("YWI=", "ab"),
            ("YWI", "ab"),
            ("YWJj", "abc"),
            ("7ZWc", "한"),
            ("YWJjZA==", "abcd"),
        ] {
            assert_eq!(text_in(data.as_bytes()), Ok(text.to_owned()), "{data}");
        }
    }

    #[test]
    fn what_is_no_base64_of_text_is_not_taken() {
        for data in ["Y", "YWJjZ", "YQ=", "YWI==", "====", "Y=Q=", "Y-Q_", "/w=="] {
            assert_eq!(text_in(data.as_bytes()), Err(Refusal::NotTaken), "{data}");
        }
    }
}
