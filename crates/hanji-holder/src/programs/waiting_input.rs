use std::collections::VecDeque;

use hanji_system::{Failure, PseudoTerminal};

use crate::rules::input_fits;

const MOST_WRITTEN_A_ROUND: usize = 64 * 1_024;

#[derive(Debug, Default)]
pub struct WaitingInput {
    bytes: VecDeque<u8>,
}

impl WaitingInput {
    #[cfg(unix)]
    pub fn that_holds(bytes: Vec<u8>) -> Self {
        Self {
            bytes: bytes.into(),
        }
    }

    #[cfg(unix)]
    pub fn bytes(&self) -> Vec<u8> {
        self.bytes.iter().copied().collect()
    }

    pub fn length(&self) -> usize {
        self.bytes.len()
    }

    pub fn takes(&mut self, message: &[u8]) -> bool {
        let taken = input_fits(self.bytes.len(), message.len());
        if taken {
            self.bytes.extend(message);
        }
        taken
    }

    pub fn drop_all(&mut self) {
        self.bytes = VecDeque::new();
    }

    pub fn write_to(&mut self, terminal: &mut PseudoTerminal) -> Result<(), Failure> {
        let mut written = 0;
        while written < MOST_WRITTEN_A_ROUND && !self.bytes.is_empty() {
            let count = terminal.write(self.bytes.as_slices().0)?;
            if count == 0 {
                return Ok(());
            }
            self.bytes.drain(..count);
            written += count;
        }
        if self.bytes.is_empty() {
            self.drop_all();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::WaitingInput;
    use crate::rules::MOST_WAITING_INPUT;

    #[test]
    fn a_message_that_does_not_fit_leaves_nothing_of_itself() {
        let mut input = WaitingInput::default();
        assert!(input.takes(&vec![b'a'; MOST_WAITING_INPUT - 5]));
        assert!(!input.takes(b"0123456789"));
        assert_eq!(input.length(), MOST_WAITING_INPUT - 5);
    }
}
