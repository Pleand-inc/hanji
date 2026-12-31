use hanji_system::{LocalTime, local_time};

const NOON_ON_THE_FIFTEENTH_OF_JUNE_2026: u64 = 1_781_524_800;
const A_DAY: u64 = 86_400;
const AN_HOUR: u64 = 3_600;
const A_MINUTE: u64 = 60;

#[test]
fn a_moment_has_the_year_and_the_month_that_it_has_in_every_zone() {
    let time = local_time(NOON_ON_THE_FIFTEENTH_OF_JUNE_2026).unwrap();
    assert_eq!((time.year, time.month), (2026, 6));
    assert!((14..=16).contains(&time.day), "{time:?}");
}

#[test]
fn the_time_goes_on_with_the_seconds() {
    let time = local_time(NOON_ON_THE_FIFTEENTH_OF_JUNE_2026).unwrap();
    let after = |seconds| local_time(NOON_ON_THE_FIFTEENTH_OF_JUNE_2026 + seconds).unwrap();
    assert_eq!(
        after(A_DAY),
        LocalTime {
            day: time.day + 1,
            ..time
        }
    );
    assert_eq!(after(AN_HOUR).hour, (time.hour + 1) % 24);
    assert_eq!(after(AN_HOUR).minute, time.minute);
    assert_eq!(after(A_MINUTE).minute, (time.minute + 1) % 60);
}
