use hanji_protocol::numbers::{TabNumber, TerminalNumber};

#[derive(Debug, Default)]
pub struct Numbers {
    pub highest_of_a_tab: u64,
    pub highest_of_a_terminal: u64,
}

impl Numbers {
    pub fn after_the_tab(highest_of_a_tab: u64) -> Self {
        Self {
            highest_of_a_tab,
            highest_of_a_terminal: 0,
        }
    }

    pub fn next_tab(&mut self) -> TabNumber {
        self.highest_of_a_tab += 1;
        TabNumber(self.highest_of_a_tab)
    }

    pub fn next_terminal(&mut self) -> TerminalNumber {
        self.highest_of_a_terminal += 1;
        TerminalNumber(self.highest_of_a_terminal)
    }
}
