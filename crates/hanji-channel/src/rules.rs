pub const MOST_BYTES_ON_THE_WAY: usize = 262_144;

const SHORTEST_WAIT_IN_SECONDS: u32 = 1;
const LONGEST_WAIT_IN_SECONDS: u32 = 60;

#[must_use]
pub fn longest_wait(before: u32, is_set_back: bool) -> u32 {
    if is_set_back || before < SHORTEST_WAIT_IN_SECONDS {
        SHORTEST_WAIT_IN_SECONDS
    } else if before >= LONGEST_WAIT_IN_SECONDS / 2 {
        LONGEST_WAIT_IN_SECONDS
    } else {
        before * 2
    }
}

#[must_use]
pub fn may_send(on_the_way: usize, length: usize) -> bool {
    on_the_way <= MOST_BYTES_ON_THE_WAY && length <= MOST_BYTES_ON_THE_WAY - on_the_way
}
