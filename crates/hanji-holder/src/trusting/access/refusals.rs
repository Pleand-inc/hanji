use std::collections::BTreeMap;
use std::time::{Duration, Instant, SystemTime};

use hanji_trust::DeviceId;

use super::file::Line;
use super::{AccessEvent, Who};

const GATHERING_OF_A_KNOWN_DEVICE: Duration = Duration::from_mins(1);
const GATHERING_OF_STRANGERS: Duration = Duration::from_hours(1);

type Sort = (AccessEvent, String, Option<DeviceId>);

#[derive(Debug)]
struct Repeated {
    due: Instant,
    line: Line,
}

#[derive(Debug, Default)]
pub struct Refusals {
    repeated: BTreeMap<Sort, Repeated>,
}

impl Refusals {
    pub fn count(&mut self, (event, who): (AccessEvent, Who), (reason, now): (String, Instant)) {
        let (device, gathering) = if who.name.is_some() {
            (Some(who.identity), GATHERING_OF_A_KNOWN_DEVICE)
        } else {
            (None, GATHERING_OF_STRANGERS)
        };
        self.repeated
            .entry((event, reason.clone(), device))
            .or_insert_with(|| Repeated {
                due: now + gathering,
                line: Line {
                    time: SystemTime::now(),
                    event,
                    who: Some(who),
                    reason,
                    count: 0,
                    dropped_before: 0,
                },
            })
            .line
            .count += 1;
    }

    pub fn due_at(&mut self, now: Instant) -> Vec<Line> {
        self.repeated
            .extract_if(.., |_, repeated| now >= repeated.due)
            .map(|(_, repeated)| repeated.line)
            .collect()
    }

    pub fn next_is_due_at(&self) -> Option<Instant> {
        self.repeated.values().map(|repeated| repeated.due).min()
    }

    pub fn all(self) -> impl Iterator<Item = Line> {
        self.repeated.into_values().map(|repeated| repeated.line)
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use hanji_trust::DeviceId;

    use super::Refusals;
    use crate::trusting::{AccessEvent, Who};

    const MINUTE: Duration = Duration::from_mins(1);

    fn device(number: u8, name: Option<&str>) -> Who {
        Who {
            identity: DeviceId::from_bytes([number; 32]),
            name: name.map(str::to_owned),
        }
    }

    fn counts_at(refusals: &mut Refusals, now: Instant) -> Vec<u64> {
        refusals.due_at(now).iter().map(|line| line.count).collect()
    }

    #[test]
    fn refusals_of_one_device_and_one_reason_within_a_minute_are_one_line() {
        let now = Instant::now();
        let mut refusals = Refusals::default();
        for (number, reason) in [
            (1, "not let in"),
            (1, "too many openings"),
            (2, "not let in"),
        ] {
            for second in 0..10 {
                let at = now + Duration::from_secs(second);
                let who = (AccessEvent::ChannelRefused, device(number, Some("name")));
                refusals.count(who, (reason.to_owned(), at));
            }
        }
        assert_eq!(refusals.next_is_due_at(), Some(now + MINUTE));
        assert_eq!(
            counts_at(&mut refusals, now + Duration::from_secs(59)),
            [0_u64; 0]
        );
        assert_eq!(counts_at(&mut refusals, now + MINUTE), [10, 10, 10]);
        assert_eq!(refusals.next_is_due_at(), None);
    }

    #[test]
    fn strangers_are_one_line_an_hour_whatever_identities_they_give() {
        let now = Instant::now();
        let mut refusals = Refusals::default();
        for number in 0..=u8::MAX {
            let who = (AccessEvent::ChannelRefused, device(number, None));
            refusals.count(who, ("not a member".to_owned(), now));
        }
        assert_eq!(counts_at(&mut refusals, now + 59 * MINUTE), [0_u64; 0]);
        assert_eq!(counts_at(&mut refusals, now + 60 * MINUTE), [256]);
    }
}
