use std::time::Duration;

use winsafe::GetTickCount64;

#[must_use]
pub fn time_with_the_sleep() -> Duration {
    Duration::from_millis(GetTickCount64())
}
