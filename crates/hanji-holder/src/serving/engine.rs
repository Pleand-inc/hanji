use std::ops::Range;

use hanji_engine::terminal::{Failure, Numbering, ReadHistory, ReadScreen, Size, Terminal};

pub trait Engine: Sized + Send + 'static {
    fn of_size(size: Size) -> Result<Self, Failure>;

    fn read_the_state(state: &[u8]) -> Result<Self, Failure>;

    fn terminal(&self) -> &Terminal;

    fn terminal_mut(&mut self) -> &mut Terminal;

    fn take(&mut self, output: &[u8]) {
        self.terminal_mut().take(output);
    }

    fn write_the_state(&self) -> Result<Vec<u8>, Failure> {
        self.terminal().write_the_state()
    }

    fn change_the_size(&mut self, size: Size) -> Result<(), Failure> {
        self.terminal_mut().change_the_size(size)
    }

    fn read_the_screen(&self, since: Option<u64>) -> Result<ReadScreen, Failure> {
        self.terminal().read_the_screen(since)
    }

    fn read_the_history(
        &self,
        numbering: Numbering,
        rows: &Range<u64>,
    ) -> Result<ReadHistory, Failure> {
        self.terminal().read_the_history(numbering, rows)
    }
}

impl Engine for Terminal {
    fn of_size(size: Size) -> Result<Self, Failure> {
        Self::new(size)
    }

    fn read_the_state(state: &[u8]) -> Result<Self, Failure> {
        Self::read_the_state(state)
    }

    fn terminal(&self) -> &Terminal {
        self
    }

    fn terminal_mut(&mut self) -> &mut Terminal {
        self
    }
}
