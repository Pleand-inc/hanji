use hanji_engine::terminal::Terminal;
use hanji_engine_reference::conditions::{
    BrokenCondition, MOST_BYTES_OF_A_COPIED_TEXT, MOST_BYTES_OF_THE_REPLIES,
    broken_condition_of_the_replies,
};

#[derive(PartialEq, Eq, Debug)]
pub struct Taken {
    replies: Vec<u8>,
    copied_text: Option<String>,
    bell: bool,
}

impl Taken {
    pub fn from(terminal: &mut Terminal) -> Self {
        Self {
            replies: terminal.take_the_replies(),
            copied_text: terminal.take_the_copied_text(),
            bell: terminal.take_the_bell(),
        }
    }

    pub fn passed_limit(&self) -> Option<BrokenCondition> {
        if self.replies.len() > MOST_BYTES_OF_THE_REPLIES {
            return Some(BrokenCondition::LimitPassed("the replies"));
        }
        self.copied_text
            .as_ref()
            .filter(|text| text.len() > MOST_BYTES_OF_A_COPIED_TEXT)
            .map(|_| BrokenCondition::LimitPassed("the copied text"))
    }

    pub fn broken_condition(&self) -> Option<BrokenCondition> {
        self.passed_limit()
            .or_else(|| broken_condition_of_the_replies(&self.replies))
    }

    pub fn first_part_that_differs(&self, other: &Self) -> Option<&'static str> {
        if self.replies != other.replies {
            return Some("the replies");
        }
        if self.copied_text != other.copied_text {
            return Some("the copied text");
        }
        (self.bell != other.bell).then_some("the bell")
    }
}
