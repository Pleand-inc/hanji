pub fn split_once(bytes: &[u8], sign: u8) -> Option<(&[u8], &[u8])> {
    let place = bytes.iter().position(|byte| *byte == sign)?;
    let (before, from_the_sign) = bytes.split_at_checked(place)?;
    let (_, after) = from_the_sign.split_first()?;
    Some((before, after))
}
