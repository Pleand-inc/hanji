const CODES_THAT_MAY_FAIL_IN_A_ROW: u8 = 3;
const MILLISECONDS_WITHOUT_A_CODE: u64 = 600_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CodeOutcome {
    NobodyEntered,
    Failed,
    Matched,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Attempts {
    failed_in_a_row: u8,
    next_code_at: Option<u64>,
}

impl Attempts {
    #[must_use]
    pub const fn none() -> Self {
        Self {
            failed_in_a_row: 0,
            next_code_at: None,
        }
    }

    pub fn note(&mut self, outcome: CodeOutcome, now: u64) {
        match outcome {
            CodeOutcome::NobodyEntered => {}
            CodeOutcome::Matched => self.failed_in_a_row = 0,
            CodeOutcome::Failed => {
                self.failed_in_a_row += 1;
                if self.failed_in_a_row >= CODES_THAT_MAY_FAIL_IN_A_ROW {
                    *self = Self {
                        failed_in_a_row: 0,
                        next_code_at: Some(now + MILLISECONDS_WITHOUT_A_CODE),
                    };
                }
            }
        }
    }

    #[must_use]
    pub fn next_code_at(&self, now: u64) -> Option<u64> {
        self.next_code_at.filter(|next| now < *next)
    }
}
