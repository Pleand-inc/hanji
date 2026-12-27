use crate::{Failure, OpenFiles};

impl OpenFiles {
    #[must_use]
    pub fn of_this_process() -> Self {
        Self {
            soft: None,
            hard: None,
        }
    }

    pub fn set(self) -> Result<(), Failure> {
        Ok(())
    }
}
