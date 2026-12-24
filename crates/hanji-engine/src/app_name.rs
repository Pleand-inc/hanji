use std::str;

const MOST_SIGNS: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AppName {
    signs: [u8; MOST_SIGNS],
    count: usize,
}

impl AppName {
    pub const MOST_SIGNS: usize = MOST_SIGNS;

    pub fn named_by(name: &[u8]) -> Option<Self> {
        if !is_a_name(name) {
            return None;
        }
        let mut signs = [0; MOST_SIGNS];
        for (place, sign) in signs.iter_mut().zip(name) {
            *place = *sign;
        }
        Some(Self {
            signs,
            count: name.len(),
        })
    }

    pub fn as_str(&self) -> &str {
        self.signs
            .get(..self.count)
            .and_then(|signs| str::from_utf8(signs).ok())
            .unwrap_or_default()
    }
}

pub fn is_a_name(name: &[u8]) -> bool {
    (1..=MOST_SIGNS).contains(&name.len())
        && name
            .iter()
            .all(|sign| sign.is_ascii_alphanumeric() || b"_.+-".contains(sign))
}
