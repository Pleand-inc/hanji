use hanji_channel::longest_wait;

pub const MILLISECONDS_THAT_SET_THE_WAIT_BACK: u64 = 60_000;

const HALF_A_SECOND: u64 = 500;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Waits {
    longest_in_seconds: u32,
}

fn between_the_half_and_the_whole_of(seconds: u32) -> u64 {
    let half = u64::from(seconds) * HALF_A_SECOND;
    half + getrandom::u64().map_or(half, |drawn| drawn % (half + 1))
}

impl Waits {
    pub const fn set_back(&mut self) {
        self.longest_in_seconds = 0;
    }

    #[must_use]
    pub fn after_a_connection_of(&mut self, milliseconds: u64) -> u64 {
        self.longest_in_seconds = longest_wait(
            self.longest_in_seconds,
            milliseconds >= MILLISECONDS_THAT_SET_THE_WAIT_BACK,
        );
        between_the_half_and_the_whole_of(self.longest_in_seconds)
    }

    #[must_use]
    pub fn after_a_failed_attempt(&mut self) -> u64 {
        self.after_a_connection_of(0)
    }
}
