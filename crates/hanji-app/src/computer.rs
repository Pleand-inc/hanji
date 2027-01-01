use std::collections::{BTreeMap, BTreeSet};
use std::mem;

use hanji_configuration::view::{Condition, TerminalOfATab, ViewedTab};
use hanji_protocol::answer::Refusal;
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{State, Terminal};

use crate::contents::Contents;

const ENDED: &str = "에이전트가 끝났어요. Enter를 누르면 다시 시작해요";
const ENDED_AT_THE_START: &str = "셸이 시작하자마자 끝났어요. Enter를 누르면 다시 시작해요";

#[derive(Debug, Default)]
pub struct KnownTerminal {
    pub contents: Contents,
    pub refusals_with_input_full: u64,
    told: Option<Terminal>,
    distribution: Option<String>,
    a_start_was_told: bool,
    condition: Option<Condition>,
    why_it_did_not_start: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum InPlaceOfAProgram {
    Nothing,
    BelowItsLastScreen(&'static str),
    InsteadOfItsScreen(String),
}

#[must_use]
pub fn why_it_did_not_start(refusal: &Refusal) -> Option<String> {
    let text = match refusal {
        Refusal::FolderMissing { folder } => {
            return Some(format!(
                "폴더를 열 수 없어요: {folder}. 폴더를 되돌린 뒤 Enter를 눌러 주세요"
            ));
        }
        Refusal::CommandMissing { program } => {
            return Some(format!(
                "명령을 찾지 못했어요: {program}. 설치한 뒤 Enter를 눌러 주세요"
            ));
        }
        Refusal::NoTerminal => {
            "새 터미널을 만들지 못했어요. 쓰지 않는 터미널을 닫고 Enter를 눌러 주세요"
        }
        Refusal::NoMemory => {
            "메모리가 모자라서 시작하지 못했어요. 쓰지 않는 앱을 닫고 Enter를 눌러 주세요"
        }
        Refusal::ShellNotStarted => {
            "셸을 시작하지 못했어요. 사용자 계정의 로그인 셸을 확인한 뒤 Enter를 눌러 주세요"
        }
        Refusal::StartTimedOut => {
            "10초 안에 시작하지 못했어요. 셸의 시작 파일을 확인한 뒤 Enter를 눌러 주세요"
        }
        Refusal::AlreadyRunning => {
            "이전 에이전트가 아직 끝나지 않아서 시작하지 못했어요. 잠시 뒤에 Enter를 눌러 주세요"
        }
        Refusal::TerminalUnknown
        | Refusal::TooManyShown
        | Refusal::SizeRefused
        | Refusal::CountRefused
        | Refusal::HistoryChanged(_)
        | Refusal::NeedsConfirmation(_)
        | Refusal::NoSuchTab
        | Refusal::NoSuchPlace
        | Refusal::NameTooLong
        | Refusal::TooManyTabs
        | Refusal::SessionRefused
        | Refusal::TellRefused
        | Refusal::TextTooLong
        | Refusal::TextEmpty
        | Refusal::SessionUnknown
        | Refusal::NotRunning
        | Refusal::StatusMissing
        | Refusal::AgentBlocked
        | Refusal::PasteNotMarked
        | Refusal::InputFull => return None,
    };
    Some(text.to_owned())
}

impl KnownTerminal {
    #[must_use]
    pub fn state(&self) -> Option<State> {
        self.told.as_ref().map(|told| told.state)
    }

    #[must_use]
    pub fn distribution(&self) -> Option<&str> {
        self.distribution.as_deref()
    }

    #[must_use]
    pub fn runs(&self) -> bool {
        self.state() == Some(State::Running)
    }

    #[must_use]
    pub fn was_never_started(&self) -> bool {
        self.state() == Some(State::NotStarted)
    }

    #[must_use]
    pub fn can_be_started(&self) -> bool {
        match self.state() {
            Some(State::NotStarted | State::Ended(_)) => true,
            Some(State::Starting | State::Running) | None => false,
        }
    }

    pub fn note_that_it_did_not_start(&mut self, refusal: &Refusal) {
        self.why_it_did_not_start = why_it_did_not_start(refusal).filter(|_| !self.runs());
    }

    pub fn note_that_it_is_started(&mut self) {
        self.why_it_did_not_start = None;
    }

    #[must_use]
    pub fn in_place_of_the_program(&self, which: TerminalOfATab) -> InPlaceOfAProgram {
        if let Some(why) = &self.why_it_did_not_start {
            return InPlaceOfAProgram::InsteadOfItsScreen(why.clone());
        }
        match (self.state(), which) {
            (Some(State::Ended(_)), TerminalOfATab::Agent) => {
                InPlaceOfAProgram::BelowItsLastScreen(ENDED)
            }
            (Some(State::Ended(_)), TerminalOfATab::Drawer) => {
                InPlaceOfAProgram::BelowItsLastScreen(ENDED_AT_THE_START)
            }
            (Some(State::NotStarted | State::Starting | State::Running) | None, _) => {
                InPlaceOfAProgram::Nothing
            }
        }
    }

    pub fn take_the_told_start(&mut self) -> bool {
        mem::take(&mut self.a_start_was_told)
    }

    fn take(&mut self, told: Terminal) {
        if told.state == State::Running {
            self.why_it_did_not_start = None;
        }
        self.a_start_was_told |= told.state == State::Starting;
        self.condition = Some(Condition::of(told.state, self.condition));
        self.told = Some(told);
    }
}

fn not_told_of(number: TerminalNumber) -> Terminal {
    Terminal {
        number,
        state: State::NotStarted,
        size: None,
        title: None,
        records: Vec::new(),
    }
}

#[derive(Debug, Default)]
pub struct Computer {
    tabs: Vec<Tab>,
    terminals: BTreeMap<TerminalNumber, KnownTerminal>,
    has_told_its_tabs: bool,
    told_since_the_tabs_were_awaited: BTreeSet<TerminalNumber>,
}

impl Computer {
    #[must_use]
    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    #[must_use]
    pub fn has_told_its_tabs(&self) -> bool {
        self.has_told_its_tabs
    }

    #[must_use]
    pub fn has_told_every_agent(&self) -> bool {
        let told = &self.told_since_the_tabs_were_awaited;
        self.has_told_its_tabs && self.tabs.iter().all(|tab| told.contains(&tab.agent))
    }

    pub fn waits_for_its_tabs(&mut self) {
        self.has_told_its_tabs = false;
        self.told_since_the_tabs_were_awaited.clear();
    }

    pub fn is_another_one(&mut self) {
        self.terminals.clear();
        self.waits_for_its_tabs();
    }

    pub fn take_the_tabs(&mut self, tabs: Vec<Tab>) {
        let before: Vec<TerminalNumber> = self.numbers_of_the_terminals().collect();
        self.tabs = tabs;
        self.has_told_its_tabs = true;
        let present: Vec<TerminalNumber> = self.numbers_of_the_terminals().collect();
        self.terminals
            .retain(|number, _| present.contains(number) || !before.contains(number));
    }

    fn numbers_of_the_terminals(&self) -> impl Iterator<Item = TerminalNumber> {
        self.tabs
            .iter()
            .flat_map(|tab| [tab.agent].into_iter().chain(tab.drawer))
    }

    pub fn take_the_terminal(&mut self, told: Terminal, distribution: Option<String>) {
        self.told_since_the_tabs_were_awaited.insert(told.number);
        let known = self.terminals.entry(told.number).or_default();
        known.distribution = distribution;
        known.take(told);
    }

    pub fn forget_the_terminal(&mut self, number: TerminalNumber) {
        self.terminals.remove(&number);
    }

    pub fn keep_only(&mut self, number: Option<TerminalNumber>) {
        self.terminals.retain(|held, _| Some(*held) == number);
    }

    #[must_use]
    pub fn tab(&self, number: TabNumber) -> Option<&Tab> {
        self.tabs.iter().find(|tab| tab.number == number)
    }

    #[must_use]
    pub fn terminal(&self, number: TerminalNumber) -> Option<&KnownTerminal> {
        self.terminals.get(&number)
    }

    pub fn terminal_mut(&mut self, number: TerminalNumber) -> Option<&mut KnownTerminal> {
        self.terminals.get_mut(&number)
    }

    pub fn terminals_mut(&mut self) -> impl Iterator<Item = (TerminalNumber, &mut KnownTerminal)> {
        self.terminals
            .iter_mut()
            .map(|(number, known)| (*number, known))
    }

    #[must_use]
    pub fn terminal_of(&self, tab: TabNumber, which: TerminalOfATab) -> Option<TerminalNumber> {
        let tab = self.tab(tab)?;
        match which {
            TerminalOfATab::Agent => Some(tab.agent),
            TerminalOfATab::Drawer => tab.drawer.filter(|_| tab.drawer_is_open),
        }
    }

    #[must_use]
    pub fn holds_the_terminal(&self, number: TerminalNumber) -> bool {
        self.numbers_of_the_terminals().any(|held| held == number)
    }

    #[must_use]
    pub fn viewed_tabs(&self) -> Vec<ViewedTab> {
        let viewed = |tab: &Tab| {
            let agent = self.terminals.get(&tab.agent);
            let unknown = not_told_of(tab.agent);
            let told = agent.and_then(|agent| agent.told.as_ref());
            let before = agent.and_then(|agent| agent.condition);
            let viewed = ViewedTab::of(tab.clone(), told.unwrap_or(&unknown), before);
            let shell = tab
                .drawer
                .and_then(|drawer| self.terminals.get(&drawer)?.told.as_ref());
            match shell {
                Some(shell) => viewed.with_the_shell(shell),
                None => viewed,
            }
        };
        self.tabs.iter().map(viewed).collect()
    }

    #[must_use]
    pub fn neighbour_of(&self, place: usize) -> Option<TabNumber> {
        self.tabs
            .get(place)
            .or(self.tabs.last())
            .map(|tab| tab.number)
    }

    #[must_use]
    pub fn place_of(&self, number: TabNumber) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.number == number)
    }

    #[must_use]
    pub fn count_of_kept_rows(&self) -> usize {
        self.terminals
            .values()
            .map(|known| known.contents.count_of_kept_rows())
            .sum()
    }
}
