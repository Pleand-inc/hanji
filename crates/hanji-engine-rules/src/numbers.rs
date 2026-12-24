const LARGEST_PARAMETER: u16 = 65_535;
const LARGEST_PARAMETER_THAT_TAKES_EVERY_DIGIT: u16 = 6_552;
const LARGEST_PARAMETER_THAT_TAKES_A_DIGIT: u16 = 6_553;
const LARGEST_DIGIT_AFTER_IT: u16 = 5;
const LARGEST_DIGIT: u16 = 9;

#[must_use]
pub fn parameter_after(value: u16, digit: u16) -> u16 {
    if digit > LARGEST_DIGIT {
        value
    } else if value <= LARGEST_PARAMETER_THAT_TAKES_EVERY_DIGIT
        || (value == LARGEST_PARAMETER_THAT_TAKES_A_DIGIT && digit <= LARGEST_DIGIT_AFTER_IT)
    {
        value * 10 + digit
    } else {
        LARGEST_PARAMETER
    }
}

#[must_use]
pub fn forward_within(place: u16, count: u16, last: u16) -> u16 {
    if place >= last || count >= last - place {
        last
    } else {
        place + count
    }
}

#[must_use]
pub fn back_within(place: u16, count: u16, first: u16) -> u16 {
    if place <= first || count >= place - first {
        first
    } else {
        place - count
    }
}

#[must_use]
pub fn bounded_count(asked: u16, limit: u16) -> u16 {
    if asked >= limit {
        limit
    } else if asked == 0 {
        1
    } else {
        asked
    }
}

#[must_use]
pub fn fits(held: usize, added: usize, limit: usize) -> bool {
    held <= limit && added <= limit - held
}

#[must_use]
pub fn changed_since(row: u64, reader: u64, present: u64) -> bool {
    row > reader || reader > present
}
