#[must_use]
pub fn fits(used: usize, cost: usize, limit: usize) -> bool {
    used <= limit && cost <= limit - used
}

#[must_use]
pub fn after(used: usize, cost: usize) -> usize {
    if cost > usize::MAX - used {
        usize::MAX
    } else {
        used + cost
    }
}
