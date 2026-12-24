use std::vec;

#[derive(Debug)]
pub struct Choices {
    left: vec::IntoIter<u8>,
}

impl Choices {
    pub fn of(bytes: &[u8]) -> Self {
        Self {
            left: bytes.to_vec().into_iter(),
        }
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.left
            .next()
            .and_then(|byte| usize::from(byte).checked_rem(end))
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::Choices;

    #[test]
    fn each_byte_is_one_choice_and_the_first_one_is_taken_when_none_is_left() {
        let mut choices = Choices::of(&[7, 255]);
        assert_eq!([choices.below(4), choices.below(10)], [3, 5]);
        assert_eq!(choices.below(4), 0);
    }
}
