use std::str;

use crate::refusal::Refusal;
use crate::unicode::joins;
use hanji_engine_rules::fits;

pub const MOST_BYTES_OF_A_TITLE: usize = 1_024;

pub fn title_in(bytes: &[u8]) -> Result<String, Refusal> {
    let Ok(text) = str::from_utf8(bytes) else {
        return Err(Refusal::NotTaken);
    };
    let most_bytes = text.len().min(MOST_BYTES_OF_A_TITLE);
    let mut title = String::new();
    title.try_reserve_exact(most_bytes)?;
    let mut last_cluster = Vec::new();
    last_cluster.try_reserve_exact(most_bytes)?;
    let mut start_of_the_last_cluster = 0;
    for point in text.chars().filter(|point| !point.is_control()) {
        if !joins(&last_cluster, point) {
            last_cluster.clear();
            start_of_the_last_cluster = title.len();
        }
        if !fits(title.len(), point.len_utf8(), MOST_BYTES_OF_A_TITLE) {
            title.truncate(start_of_the_last_cluster);
            break;
        }
        title.push(point);
        last_cluster.push(point);
    }
    Ok(title)
}
