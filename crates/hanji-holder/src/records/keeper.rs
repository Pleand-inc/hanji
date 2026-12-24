use std::mem;
use std::time::{Duration, Instant};

use crate::records::content::{Content, Offered, Save, Standing};
use crate::records::failure::Failure;

const LONGEST_WAIT: Duration = Duration::from_secs(1);
const GATHERING: Duration = Duration::from_millis(250);
const BETWEEN_TRIES: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct ChangeNumber(u64);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fate {
    OnDisk,
    NotSaved,
    TakenBack,
}

#[derive(PartialEq, Eq, Debug)]
pub(crate) enum Step {
    Save(Save),
    Settled(ChangeNumber, Fate),
    Stands(Standing),
}

#[derive(Debug)]
struct Offer {
    number: ChangeNumber,
    content: Content,
    since: Instant,
}

#[derive(Clone, Copy, Debug)]
enum InFlight {
    InForce { since: Instant, last: ChangeNumber },
    Offered(ChangeNumber),
}

#[derive(Debug)]
pub(crate) struct Keeper {
    in_force: Content,
    last: ChangeNumber,
    unsaved_since: Option<Instant>,
    due: Option<Instant>,
    offer: Option<Offer>,
    in_flight: Option<InFlight>,
    unanswered: Vec<ChangeNumber>,
    standing: Standing,
    steps: Vec<Step>,
}

impl Keeper {
    pub(crate) fn new(content: Content, standing: Standing, now: Instant) -> Self {
        let (unsaved_since, due) = match standing {
            Standing::Saved => (None, None),
            Standing::NotSaved => (Some(now), Some(now + BETWEEN_TRIES)),
        };
        Self {
            in_force: content,
            last: ChangeNumber(0),
            unsaved_since,
            due,
            offer: None,
            in_flight: None,
            unanswered: Vec::new(),
            standing,
            steps: Vec::new(),
        }
    }

    pub(crate) fn standing(&self) -> Standing {
        self.standing
    }

    pub(crate) fn change(&mut self, content: Content, now: Instant) {
        self.put_in_force(content, now);
        self.due = Some(self.due_of_a_change_that_nobody_waits_for(now));
    }

    pub(crate) fn change_before_an_answer(
        &mut self,
        content: Content,
        now: Instant,
    ) -> ChangeNumber {
        self.put_in_force(content, now);
        self.due = Some(now);
        let number = self.next_number();
        self.unanswered.push(number);
        number
    }

    pub(crate) fn offer(&mut self, content: Content, now: Instant) -> ChangeNumber {
        self.take_the_offer_back();
        let number = self.next_number();
        self.offer = Some(Offer {
            number,
            content,
            since: now,
        });
        number
    }

    pub(crate) fn turn(&mut self, now: Instant) -> Vec<Step> {
        if self
            .offer
            .as_ref()
            .is_some_and(|offer| has_waited(offer.since, now))
        {
            self.take_the_offer_back();
        }
        if self
            .unsaved_from()
            .is_some_and(|since| has_waited(since, now))
        {
            self.stand(Standing::NotSaved);
        }
        if self.standing == Standing::NotSaved {
            self.settle_up_to(self.last, Fate::NotSaved);
        }
        if self.in_flight.is_none() {
            self.send(now);
        }
        mem::take(&mut self.steps)
    }

    pub(crate) fn take(&mut self, result: &Result<(), Failure>, now: Instant) {
        match self.in_flight.take() {
            None => {}
            Some(InFlight::InForce { since, last }) => match result {
                Ok(()) => self.is_on_disk_up_to(last),
                Err(_) => self.try_again_later(since, now),
            },
            Some(InFlight::Offered(number)) => {
                let offer = self.offer.take_if(|offer| offer.number == number);
                match (offer, may_have_landed(result)) {
                    (Some(offer), _) if result.is_ok() => self.put_the_offer_in_force(offer),
                    (offer, may_have_landed) => {
                        if offer.is_some() {
                            self.steps.push(Step::Settled(number, Fate::TakenBack));
                        }
                        if may_have_landed {
                            self.write_over_it(now);
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn wakes_at(&self) -> Option<Instant> {
        let end_of_the_offer = self.offer.as_ref().map(|offer| offer.since + LONGEST_WAIT);
        let end_of_the_wait = match self.standing {
            Standing::Saved => self.unsaved_from().map(|since| since + LONGEST_WAIT),
            Standing::NotSaved => None,
        };
        let next_save = match self.in_flight {
            None => self.due,
            Some(_) => None,
        };
        [end_of_the_offer, end_of_the_wait, next_save]
            .into_iter()
            .flatten()
            .min()
    }

    pub(crate) fn in_force(&self) -> &Content {
        &self.in_force
    }

    pub(crate) fn waits_for_the_disk(&self) -> bool {
        self.offer.is_some() || self.in_flight.is_some() || !self.unanswered.is_empty()
    }

    pub(crate) fn unsent(&self) -> Option<Save> {
        self.unsaved_since.map(|_| self.save_of_what_is_in_force())
    }

    fn next_number(&mut self) -> ChangeNumber {
        self.last = ChangeNumber(self.last.0.saturating_add(1));
        self.last
    }

    fn put_in_force(&mut self, content: Content, now: Instant) {
        self.take_the_offer_back();
        self.in_force = content;
        self.unsaved_since.get_or_insert(now);
    }

    fn due_of_a_change_that_nobody_waits_for(&self, now: Instant) -> Instant {
        let gathered = now + GATHERING;
        match (self.standing, self.due) {
            (Standing::NotSaved, Some(due)) => due,
            (Standing::Saved, Some(due)) => due.min(gathered),
            (Standing::Saved | Standing::NotSaved, None) => gathered,
        }
    }

    fn take_the_offer_back(&mut self) {
        if let Some(offer) = self.offer.take() {
            self.steps
                .push(Step::Settled(offer.number, Fate::TakenBack));
        }
    }

    fn put_the_offer_in_force(&mut self, offer: Offer) {
        self.in_force = offer.content;
        self.unsaved_since = None;
        self.due = None;
        self.steps.push(Step::Settled(offer.number, Fate::OnDisk));
        self.is_on_disk_up_to(offer.number);
    }

    fn write_over_it(&mut self, now: Instant) {
        self.unsaved_since.get_or_insert(now);
        self.due = Some(now);
    }

    fn try_again_later(&mut self, since: Instant, now: Instant) {
        self.unsaved_since = Some(since);
        self.due.get_or_insert(now + BETWEEN_TRIES);
        self.stand(Standing::NotSaved);
    }

    fn is_on_disk_up_to(&mut self, last: ChangeNumber) {
        self.settle_up_to(last, Fate::OnDisk);
        if self.unsaved_since.is_none() {
            self.stand(Standing::Saved);
        }
    }

    fn settle_up_to(&mut self, last: ChangeNumber, fate: Fate) {
        let settled = self.unanswered.extract_if(.., |number| *number <= last);
        self.steps
            .extend(settled.map(|number| Step::Settled(number, fate)));
    }

    fn stand(&mut self, standing: Standing) {
        if self.standing != standing {
            self.standing = standing;
            self.steps.push(Step::Stands(standing));
        }
    }

    fn unsaved_from(&self) -> Option<Instant> {
        match self.in_flight {
            Some(InFlight::InForce { since, .. }) => Some(since),
            Some(InFlight::Offered(_)) | None => self.unsaved_since,
        }
    }

    fn send(&mut self, now: Instant) {
        if let Some(offer) = &self.offer {
            self.in_flight = Some(InFlight::Offered(offer.number));
            self.steps.push(Step::Save(Save {
                content: offer.content.clone(),
                offered: Some(Offered {
                    not_after: offer.since + LONGEST_WAIT,
                    in_force: self.in_force.clone(),
                }),
            }));
        } else if let Some(since) = self.unsaved_since
            && self.due.is_some_and(|due| due <= now)
        {
            self.in_flight = Some(InFlight::InForce {
                since,
                last: self.last,
            });
            self.unsaved_since = None;
            self.due = None;
            self.steps.push(Step::Save(self.save_of_what_is_in_force()));
        }
    }

    fn save_of_what_is_in_force(&self) -> Save {
        Save {
            content: self.in_force.clone(),
            offered: None,
        }
    }
}

fn has_waited(since: Instant, now: Instant) -> bool {
    now.saturating_duration_since(since) >= LONGEST_WAIT
}

fn may_have_landed(result: &Result<(), Failure>) -> bool {
    match result {
        Ok(()) | Err(Failure::PerhapsWritten(_)) => true,
        Err(
            Failure::NotWritten(_)
            | Failure::NotText(_)
            | Failure::TooLate
            | Failure::InTheWay(_)
            | Failure::TooMuchWaits
            | Failure::ThreadEnded
            | Failure::NotEndedInTime,
        ) => false,
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::time::{Duration, Instant};

    use super::{Fate, Keeper, Step};
    use crate::records::content::{Content, Offered, Save, Standing};
    use crate::records::failure::Failure;

    const SECOND: Duration = Duration::from_secs(1);

    fn content(name: &str) -> Content {
        Content::Trust(name.as_bytes().to_vec())
    }

    fn save_of(name: &str) -> Step {
        Step::Save(Save {
            content: content(name),
            offered: None,
        })
    }

    fn keeper(now: Instant) -> Keeper {
        Keeper::new(content("first"), Standing::Saved, now)
    }

    fn not_written() -> Result<(), Failure> {
        Err(Failure::NotWritten(io::ErrorKind::StorageFull.into()))
    }

    #[test]
    fn a_change_before_an_answer_is_sent_at_once_and_settled_by_its_outcome() {
        let now = Instant::now();
        let mut keeper = keeper(now);
        let number = keeper.change_before_an_answer(content("a"), now);
        assert_eq!(keeper.turn(now), [save_of("a")]);
        assert_eq!(keeper.turn(now), []);
        keeper.take(&Ok(()), now);
        assert_eq!(keeper.turn(now), [Step::Settled(number, Fate::OnDisk)]);
        assert_eq!(keeper.wakes_at(), None);
    }

    #[test]
    fn changes_that_nobody_waits_for_are_gathered_into_one_save_from_the_first_on() {
        let now = Instant::now();
        let mut keeper = keeper(now);
        keeper.change(content("a"), now);
        let due = keeper.wakes_at().unwrap();
        assert!(now < due && due < now + SECOND);
        assert_eq!(keeper.turn(now), []);
        keeper.change(content("b"), now + SECOND / 10);
        assert_eq!(keeper.wakes_at(), Some(due));
        assert_eq!(keeper.turn(due), [save_of("b")]);
    }

    #[test]
    fn a_change_during_a_write_is_sent_after_it_and_settled_by_its_own_outcome() {
        let now = Instant::now();
        let mut keeper = keeper(now);
        let first = keeper.change_before_an_answer(content("a"), now);
        assert_eq!(keeper.turn(now), [save_of("a")]);
        let second = keeper.change_before_an_answer(content("b"), now);
        assert_eq!(keeper.turn(now), []);
        keeper.take(&Ok(()), now);
        assert_eq!(
            keeper.turn(now),
            [Step::Settled(first, Fate::OnDisk), save_of("b")]
        );
        keeper.take(&Ok(()), now);
        assert_eq!(keeper.turn(now), [Step::Settled(second, Fate::OnDisk)]);
    }

    #[test]
    fn a_failed_write_is_tried_again_every_ten_seconds() {
        let begun = Instant::now();
        let mut keeper = keeper(begun);
        let number = keeper.change_before_an_answer(content("a"), begun);
        assert_eq!(keeper.turn(begun), [save_of("a")]);
        keeper.take(&not_written(), begun);
        assert_eq!(
            keeper.turn(begun),
            [
                Step::Stands(Standing::NotSaved),
                Step::Settled(number, Fate::NotSaved)
            ]
        );
        for count in 1..=2 {
            let next = begun + 10 * SECOND * count;
            assert_eq!(keeper.wakes_at(), Some(next));
            assert_eq!(keeper.turn(next), [save_of("a")]);
            keeper.take(&not_written(), next);
            assert_eq!(keeper.turn(next), []);
        }
        let last = begun + 30 * SECOND;
        assert_eq!(keeper.turn(last), [save_of("a")]);
        keeper.take(&Ok(()), last);
        assert_eq!(keeper.turn(last), [Step::Stands(Standing::Saved)]);
        assert_eq!(keeper.standing(), Standing::Saved);
    }

    #[test]
    fn a_change_while_nothing_can_be_saved_is_settled_at_once_and_tried() {
        let now = Instant::now();
        let mut keeper = Keeper::new(content("first"), Standing::NotSaved, now);
        let number = keeper.change_before_an_answer(content("a"), now);
        assert_eq!(
            keeper.turn(now),
            [Step::Settled(number, Fate::NotSaved), save_of("a")]
        );
    }

    #[test]
    fn a_change_that_nobody_waits_for_waits_for_the_next_try_of_a_failed_write() {
        let now = Instant::now();
        let mut keeper = Keeper::new(content("first"), Standing::NotSaved, now);
        keeper.change(content("a"), now);
        assert_eq!(keeper.wakes_at(), Some(now + 10 * SECOND));
    }

    #[test]
    fn a_change_that_waited_a_second_behind_a_write_is_told_as_not_saved() {
        let now = Instant::now();
        let mut keeper = keeper(now);
        keeper.offer(content("offer"), now);
        assert_eq!(keeper.turn(now).len(), 1);
        let number = keeper.change_before_an_answer(content("a"), now);
        keeper.turn(now);
        assert_eq!(keeper.wakes_at(), Some(now + SECOND));
        assert_eq!(
            keeper.turn(now + SECOND),
            [
                Step::Stands(Standing::NotSaved),
                Step::Settled(number, Fate::NotSaved)
            ]
        );
    }

    #[test]
    fn an_offer_may_reach_the_disk_for_a_second() {
        let now = Instant::now();
        let mut keeper = keeper(now);
        keeper.offer(content("offer"), now);
        assert_eq!(
            keeper.turn(now),
            [Step::Save(Save {
                content: content("offer"),
                offered: Some(Offered {
                    not_after: now + SECOND,
                    in_force: content("first"),
                })
            })]
        );
        assert_eq!(keeper.wakes_at(), Some(now + SECOND));
    }

    #[test]
    fn an_offer_that_is_on_disk_is_what_is_written_over_a_later_one() {
        let now = Instant::now();
        let mut keeper = keeper(now);
        let first = keeper.offer(content("a"), now);
        keeper.turn(now);
        keeper.take(&Ok(()), now);
        assert_eq!(keeper.turn(now), [Step::Settled(first, Fate::OnDisk)]);
        let second = keeper.offer(content("b"), now);
        keeper.turn(now);
        assert_eq!(
            keeper.turn(now + SECOND),
            [Step::Settled(second, Fate::TakenBack)]
        );
        keeper.take(&Ok(()), now + SECOND);
        assert_eq!(keeper.turn(now + SECOND), [save_of("a")]);
    }

    #[test]
    fn a_change_and_a_second_offer_each_take_the_offer_before_them_back() {
        let now = Instant::now();
        let mut keeper = keeper(now);
        let first = keeper.offer(content("a"), now);
        let second = keeper.offer(content("b"), now);
        let third = keeper.change_before_an_answer(content("c"), now);
        assert_eq!(
            keeper.turn(now),
            [
                Step::Settled(first, Fate::TakenBack),
                Step::Settled(second, Fate::TakenBack),
                save_of("c")
            ]
        );
        keeper.take(&Ok(()), now);
        assert_eq!(keeper.turn(now), [Step::Settled(third, Fate::OnDisk)]);
    }

    #[test]
    fn an_offer_on_disk_saves_the_change_that_could_not_be_saved_before_it() {
        let now = Instant::now();
        let mut keeper = Keeper::new(content("first"), Standing::NotSaved, now);
        let number = keeper.offer(content("a"), now);
        keeper.turn(now);
        keeper.take(&Ok(()), now);
        assert_eq!(
            keeper.turn(now),
            [
                Step::Settled(number, Fate::OnDisk),
                Step::Stands(Standing::Saved)
            ]
        );
        assert_eq!(keeper.wakes_at(), None);
    }

    #[test]
    fn what_was_not_sent_is_handed_out_at_the_end() {
        let now = Instant::now();
        let mut keeper = keeper(now);
        assert_eq!(keeper.unsent(), None);
        keeper.change(content("a"), now);
        assert_eq!(keeper.unsent().map(Step::Save), Some(save_of("a")));
        keeper.turn(now + SECOND / 2);
        assert_eq!(keeper.unsent(), None);
    }
}
