use hanji_protocol::answer::Refusal;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::{State, Status};

use super::table::Tabs;

impl Tabs {
    pub fn terminal_that_takes_a_text_for(&self, session: &str) -> Result<TerminalNumber, Refusal> {
        let agent = self
            .in_order
            .iter()
            .chain(&self.openings)
            .find(|tab| tab.session.as_deref() == Some(session))
            .map(|tab| &tab.agent)
            .ok_or(Refusal::SessionUnknown)?;
        match agent.terminal.state() {
            State::NotStarted | State::Starting | State::Ended(_) => {
                return Err(Refusal::NotRunning);
            }
            State::Running if !agent.has_reported_its_session => {
                return Err(Refusal::SessionUnknown);
            }
            State::Running => {}
        }
        match agent.status {
            None => Err(Refusal::StatusMissing),
            Some(Status::Blocked) => Err(Refusal::AgentBlocked),
            Some(Status::Idle | Status::Working | Status::Done | Status::Error) => {
                Ok(agent.terminal.number)
            }
        }
    }
}
