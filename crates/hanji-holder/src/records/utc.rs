use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SECONDS_OF_A_DAY: u64 = 86_400;
const FIRST_YEAR: u64 = 1970;

pub(crate) fn text_of(time: SystemTime) -> String {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO);
    let seconds = since.as_secs();
    let second_of_the_day = seconds % SECONDS_OF_A_DAY;
    format!(
        "{}T{:02}:{:02}:{:02}.{:03}Z",
        date_after(seconds / SECONDS_OF_A_DAY),
        second_of_the_day / 3600,
        second_of_the_day / 60 % 60,
        second_of_the_day % 60,
        since.subsec_millis()
    )
}

fn date_after(days: u64) -> String {
    let mut year = FIRST_YEAR;
    let mut left = days;
    while left >= days_of(year) {
        left -= days_of(year);
        year += 1;
    }
    let mut month = 1;
    for length in months_of(year) {
        if left < length {
            break;
        }
        left -= length;
        month += 1;
    }
    format!("{year:04}-{month:02}-{:02}", left + 1)
}

fn days_of(year: u64) -> u64 {
    months_of(year).iter().sum()
}

fn months_of(year: u64) -> [u64; 12] {
    let february = if is_a_leap_year(year) { 29 } else { 28 };
    [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
}

fn is_a_leap_year(year: u64) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::text_of;

    #[test]
    fn a_time_is_read_as_its_date_and_its_clock() {
        let cases = [
            (0, "1970-01-01T00:00:00.000Z"),
            (951_782_399_999, "2000-02-28T23:59:59.999Z"),
            (951_782_400_000, "2000-02-29T00:00:00.000Z"),
            (1_798_675_199_000, "2026-12-30T23:59:59.000Z"),
            (1_798_761_600_000, "2027-01-01T00:00:00.000Z"),
            (4_107_542_400_000, "2100-03-01T00:00:00.000Z"),
        ];
        for (milliseconds, text) in cases {
            assert_eq!(
                text_of(UNIX_EPOCH + Duration::from_millis(milliseconds)),
                text
            );
        }
    }
}
