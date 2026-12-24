use std::process::Command;

const PROGRAM: &str = "/bin/date";
const TIME_OF_DAY: &str = "+%H:%M";
const DAY_AND_TIME: &str = "+%Y년 %-m월 %-d일 %H:%M";

fn written_as(form: &str, seconds: u64) -> String {
    let output = Command::new(PROGRAM)
        .args(["-r", &seconds.to_string(), form])
        .output();
    match output {
        Ok(output) => String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        Err(cause) => {
            eprintln!("hanji-app: the time was not written: {cause}");
            String::new()
        }
    }
}

#[must_use]
pub fn time_of_day(seconds: u64) -> String {
    written_as(TIME_OF_DAY, seconds)
}

#[must_use]
pub fn day_and_time(seconds: u64) -> String {
    written_as(DAY_AND_TIME, seconds)
}
