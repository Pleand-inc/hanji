use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::mem;

use hanji_protocol::answer::Answer;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::viewer::ReadHistory;

use super::rest_of_a_screen::RestOfAScreen;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MadeBy {
    ItsProgram,
    TheHolder,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Next {
    List,
    Start(TerminalNumber),
    Terminal(TerminalNumber),
    Bell(TerminalNumber),
    CopiedText(TerminalNumber),
    StandingOfTheRecords,
    RecordsSetAside,
    Refusal(FromHolder),
    Answer(Answer),
    PartOfTheHistory(Vec<u8>),
    History(ReadHistory),
    PartOfTheScreen(Vec<u8>),
    RestOfTheScreen(RestOfAScreen),
    Screen(TerminalNumber),
}

#[derive(Debug, Default)]
pub struct Pending {
    list: Option<MadeBy>,
    list_was_told_since_the_last_screen: bool,
    starts: BTreeSet<TerminalNumber>,
    terminals: BTreeMap<TerminalNumber, MadeBy>,
    bells: BTreeSet<TerminalNumber>,
    copied_texts: BTreeSet<TerminalNumber>,
    pub standing_of_the_records: bool,
    pub records_set_aside: bool,
    refusals: VecDeque<FromHolder>,
    answers: VecDeque<Answer>,
    readings: VecDeque<ReadHistory>,
    parts_of_the_history: VecDeque<Vec<u8>>,
    rest_of_the_history: Option<ReadHistory>,
    parts_of_the_screen: VecDeque<Vec<u8>>,
    rest_of_the_screen: Option<RestOfAScreen>,
    told_since_the_last_screen: BTreeSet<TerminalNumber>,
}

impl Pending {
    pub fn list(&mut self, made_by: MadeBy) {
        if made_by == MadeBy::TheHolder || self.list.is_none() {
            self.list = Some(made_by);
        }
    }

    pub fn start(&mut self, terminal: TerminalNumber) {
        self.starts.insert(terminal);
    }

    pub fn terminal(&mut self, terminal: TerminalNumber, made_by: MadeBy) {
        let kept = self.terminals.entry(terminal).or_insert(made_by);
        if made_by == MadeBy::TheHolder {
            *kept = made_by;
        }
    }

    pub fn bell(&mut self, terminal: TerminalNumber) {
        self.bells.insert(terminal);
    }

    pub fn copied_text(&mut self, terminal: TerminalNumber) {
        self.copied_texts.insert(terminal);
    }

    pub fn refusal(&mut self, refusal: FromHolder) {
        self.refusals.push_back(refusal);
    }

    pub fn count_of_refusals(&self) -> usize {
        self.refusals.len()
    }

    pub fn answer(&mut self, answer: Answer) {
        self.answers.push_back(answer);
    }

    pub fn reading(&mut self, reading: ReadHistory) {
        self.readings.push_back(reading);
    }

    pub fn history(&mut self, parts: Vec<Vec<u8>>, rest: Option<ReadHistory>) {
        self.parts_of_the_history.extend(parts);
        self.rest_of_the_history = rest;
    }

    pub fn next_part_of_the_history(&mut self) -> Option<Vec<u8>> {
        self.parts_of_the_history.pop_front()
    }

    pub fn history_goes_on(&self) -> bool {
        !self.parts_of_the_history.is_empty() || self.rest_of_the_history.is_some()
    }

    #[cfg(unix)]
    pub fn holds_an_answer(&self) -> bool {
        !(self.answers.is_empty() && self.refusals.is_empty() && self.readings.is_empty())
            || self.history_goes_on()
    }

    pub fn screen(&mut self, parts: Vec<Vec<u8>>, rest: Option<RestOfAScreen>) {
        self.parts_of_the_screen.extend(parts);
        self.rest_of_the_screen = rest;
        self.told_since_the_last_screen.clear();
        self.list_was_told_since_the_last_screen = false;
    }

    pub fn next_part_of_the_screen(&mut self) -> Option<Vec<u8>> {
        self.parts_of_the_screen.pop_front()
    }

    fn screen_goes_on(&self) -> bool {
        !self.parts_of_the_screen.is_empty() || self.rest_of_the_screen.is_some()
    }

    pub fn forget(&mut self, terminal: TerminalNumber) {
        self.starts.remove(&terminal);
        self.terminals.remove(&terminal);
        self.bells.remove(&terminal);
        self.copied_texts.remove(&terminal);
        self.told_since_the_last_screen.remove(&terminal);
    }

    pub fn next(&mut self, due: Option<TerminalNumber>) -> Option<Next> {
        let a_screen_waits = due.is_some() || self.screen_goes_on();
        self.next_list(a_screen_waits)
            .or_else(|| self.starts.pop_first().map(Next::Start))
            .or_else(|| self.next_of_a_program(a_screen_waits))
            .or_else(|| self.next_of_the_records())
            .or_else(|| self.refusals.pop_front().map(Next::Refusal))
            .or_else(|| self.answers.pop_front().map(Next::Answer))
            .or_else(|| self.next_part_of_the_history().map(Next::PartOfTheHistory))
            .or_else(|| self.rest_of_the_history.take().map(Next::History))
            .or_else(|| self.readings.pop_front().map(Next::History))
            .or_else(|| self.next_part_of_the_screen().map(Next::PartOfTheScreen))
            .or_else(|| self.rest_of_the_screen.take().map(Next::RestOfTheScreen))
            .or_else(|| due.map(Next::Screen))
    }

    fn next_list(&mut self, a_screen_waits: bool) -> Option<Next> {
        let waits_for_the_screen = a_screen_waits && self.list_was_told_since_the_last_screen;
        let made_by = self
            .list
            .take_if(|made_by| *made_by == MadeBy::TheHolder || !waits_for_the_screen)?;
        self.list_was_told_since_the_last_screen |= made_by == MadeBy::ItsProgram;
        Some(Next::List)
    }

    fn next_of_a_program(&mut self, a_screen_waits: bool) -> Option<Next> {
        let told = &self.told_since_the_last_screen;
        let may_go = |terminal: &TerminalNumber| !a_screen_waits || !told.contains(terminal);
        let terminal = self
            .terminals
            .iter()
            .find(|(terminal, made_by)| **made_by == MadeBy::TheHolder || may_go(terminal))
            .map(|(terminal, _)| *terminal);
        let bell = self.bells.iter().copied().find(may_go);
        let copied_text = self.copied_texts.iter().copied().find(may_go);
        if let Some(terminal) = terminal {
            if self.terminals.remove(&terminal) == Some(MadeBy::ItsProgram) {
                self.told_since_the_last_screen.insert(terminal);
            }
            return Some(Next::Terminal(terminal));
        }
        if let Some(terminal) = bell {
            self.bells.remove(&terminal);
            self.told_since_the_last_screen.insert(terminal);
            return Some(Next::Bell(terminal));
        }
        let terminal = copied_text?;
        self.copied_texts.remove(&terminal);
        self.told_since_the_last_screen.insert(terminal);
        Some(Next::CopiedText(terminal))
    }

    fn next_of_the_records(&mut self) -> Option<Next> {
        if mem::take(&mut self.records_set_aside) {
            return Some(Next::RecordsSetAside);
        }
        mem::take(&mut self.standing_of_the_records).then_some(Next::StandingOfTheRecords)
    }
}

#[cfg(test)]
mod tests {
    use hanji_protocol::answer::{Answer, Outcome};
    use hanji_protocol::numbers::{RequestNumber, TerminalNumber};

    use super::{MadeBy, Next, Pending};

    const ONE: TerminalNumber = TerminalNumber(1);
    const OTHER: TerminalNumber = TerminalNumber(2);

    fn accepted() -> Answer {
        Answer {
            request: RequestNumber(7),
            outcome: Outcome::Accepted,
        }
    }

    #[test]
    fn a_change_goes_before_the_answer_and_the_answer_before_a_screen() {
        let mut pending = Pending::default();
        pending.answer(accepted());
        pending.list(MadeBy::TheHolder);
        assert_eq!(pending.next(Some(ONE)), Some(Next::List));
        assert_eq!(pending.next(Some(ONE)), Some(Next::Answer(accepted())));
        assert_eq!(pending.next(Some(ONE)), Some(Next::Screen(ONE)));
        assert_eq!(pending.next(None), None);
    }

    #[test]
    fn an_answer_goes_between_the_parts_of_a_screen() {
        let mut pending = Pending::default();
        pending.screen(vec![vec![1], vec![2]], None);
        assert_eq!(pending.next(None), Some(Next::PartOfTheScreen(vec![1])));
        pending.answer(accepted());
        assert_eq!(pending.next(None), Some(Next::Answer(accepted())));
        assert_eq!(pending.next(None), Some(Next::PartOfTheScreen(vec![2])));
    }

    #[test]
    fn a_second_change_of_a_program_waits_behind_a_screen_that_is_due() {
        let mut pending = Pending::default();
        pending.terminal(ONE, MadeBy::ItsProgram);
        assert_eq!(pending.next(Some(OTHER)), Some(Next::Terminal(ONE)));
        pending.terminal(ONE, MadeBy::ItsProgram);
        pending.bell(ONE);
        assert_eq!(pending.next(Some(OTHER)), Some(Next::Screen(OTHER)));
        pending.screen(vec![vec![1]], None);
        assert_eq!(pending.next(None), Some(Next::Terminal(ONE)));
        assert_eq!(pending.next(None), Some(Next::PartOfTheScreen(vec![1])));
        assert_eq!(pending.next(None), Some(Next::Bell(ONE)));
    }

    #[test]
    fn a_second_change_of_a_program_goes_at_once_when_no_screen_is_due() {
        let mut pending = Pending::default();
        for _ in 0..2 {
            pending.terminal(ONE, MadeBy::ItsProgram);
            assert_eq!(pending.next(None), Some(Next::Terminal(ONE)));
        }
    }

    #[test]
    fn a_name_that_a_program_changes_without_end_lets_a_screen_through() {
        let mut pending = Pending::default();
        pending.list(MadeBy::ItsProgram);
        assert_eq!(pending.next(Some(ONE)), Some(Next::List));
        pending.list(MadeBy::ItsProgram);
        assert_eq!(pending.next(Some(ONE)), Some(Next::Screen(ONE)));
        pending.list(MadeBy::TheHolder);
        pending.list(MadeBy::ItsProgram);
        assert_eq!(pending.next(Some(ONE)), Some(Next::List));
    }

    #[test]
    fn a_change_of_the_holder_waits_for_no_screen() {
        let mut pending = Pending::default();
        pending.terminal(ONE, MadeBy::ItsProgram);
        assert_eq!(pending.next(Some(ONE)), Some(Next::Terminal(ONE)));
        pending.terminal(ONE, MadeBy::TheHolder);
        pending.terminal(ONE, MadeBy::ItsProgram);
        assert_eq!(pending.next(Some(ONE)), Some(Next::Terminal(ONE)));
    }

    #[test]
    fn a_start_goes_before_what_became_of_the_terminal_and_before_the_answer() {
        let mut pending = Pending::default();
        pending.terminal(ONE, MadeBy::TheHolder);
        pending.answer(accepted());
        pending.start(ONE);
        assert_eq!(pending.next(None), Some(Next::Start(ONE)));
        assert_eq!(pending.next(None), Some(Next::Terminal(ONE)));
        assert_eq!(pending.next(None), Some(Next::Answer(accepted())));
        assert_eq!(pending.next(None), None);
    }

    #[test]
    fn several_bells_and_changes_of_one_terminal_are_one() {
        let mut pending = Pending::default();
        for _ in 0..3 {
            pending.bell(ONE);
            pending.terminal(ONE, MadeBy::ItsProgram);
        }
        assert_eq!(pending.next(None), Some(Next::Terminal(ONE)));
        assert_eq!(pending.next(None), Some(Next::Bell(ONE)));
        assert_eq!(pending.next(None), None);
    }
}
