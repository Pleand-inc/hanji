use hanji_system::{LocalTime, local_time};

fn written(seconds: u64, write: impl FnOnce(LocalTime) -> String) -> String {
    local_time(seconds)
        .inspect_err(|cause| eprintln!("hanji-app: the time was not read: {cause}"))
        .map_or_default(write)
}

fn time_in(time: LocalTime) -> String {
    format!("{:02}:{:02}", time.hour, time.minute)
}

#[must_use]
pub fn time_of_day(seconds: u64) -> String {
    written(seconds, time_in)
}

#[must_use]
pub fn day_and_time(seconds: u64) -> String {
    written(seconds, |time| {
        format!(
            "{}년 {}월 {}일 {}",
            time.year,
            time.month,
            time.day,
            time_in(time)
        )
    })
}
