use hanji_lisp::{Call, Function, Kind};
use hanji_protocol::numbers::{TabNumber, TerminalNumber};

use crate::command::Running;
use crate::complaint::Complaint;
use crate::definitions::{Defined, function_in, lost, word_in};
use crate::layers::{Layer, Layers};
use crate::names::LayerName;
use crate::operations::{tab_in, terminal_at};
use crate::request::QuestionNumber;
use crate::runtime::Runtime;
use crate::sentences::{NO_PERSON, PERSON_BUSY};
use crate::view::TerminalOfATab;

const MOST_ADDED_FUNCTIONS: usize = 64;
const ARGUMENTS_OF_AN_ADDED_FUNCTION: usize = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Moment {
    TabBlocked,
    TabDone,
    TabError,
}

impl Moment {
    pub const ALL: [Self; 3] = [Self::TabBlocked, Self::TabDone, Self::TabError];

    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::TabBlocked => ":tab-blocked",
            Self::TabDone => ":tab-done",
            Self::TabError => ":tab-error",
        }
    }

    #[must_use]
    pub fn of(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|moment| moment.word() == word)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MomentOfATab {
    pub moment: Moment,
    pub tab: TabNumber,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct AddedFunction {
    pub moment: Moment,
    pub defined: Defined,
}

impl AddedFunction {
    pub(super) fn after(count: usize, call: &Call) -> Result<Self, Complaint> {
        if count == MOST_ADDED_FUNCTIONS {
            return Err(Complaint::new(
                Kind::Value,
                format!("a configuration adds at most {MOST_ADDED_FUNCTIONS} functions to moments"),
            )
            .expecting(format!("at most {MOST_ADDED_FUNCTIONS} functions"))
            .finding("one more"));
        }
        let (word, _) = word_in(call)?;
        Ok(Self {
            moment: Moment::of(word).ok_or_else(|| lost(call))?,
            defined: function_in(call)?,
        })
    }
}

impl Layer {
    pub(super) fn check_the_added_functions(&self) -> Result<(), Complaint> {
        let mut added = self.definitions.added_functions.iter();
        let takes_no_tab = added.find(|added| {
            let function = added.defined.function;
            !self
                .configuration
                .takes(function, ARGUMENTS_OF_AN_ADDED_FUNCTION)
        });
        let Some(added) = takes_no_tab else {
            return Ok(());
        };
        let moment = added.moment.word();
        Err(Complaint::new(
            Kind::Arguments,
            format!("the function of `{moment}` does not take the number of the tab alone"),
        )
        .expecting("a function that takes 1 argument")
        .finding("a function with another count of parameters")
        .at(added.defined.span))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FunctionOfAMoment {
    pub moment: Moment,
    pub layer: LayerName,
    pub function: Function,
}

impl Layers {
    #[must_use]
    pub fn functions_of(&self, moment: Moment) -> Vec<FunctionOfAMoment> {
        let layers = [LayerName::Default, LayerName::User].into_iter();
        let added = layers.flat_map(|layer| {
            let held = self.layer(layer).into_iter();
            held.flat_map(|held| &held.definitions.added_functions)
                .map(move |added| (layer, added))
        });
        added
            .filter(|(_, added)| added.moment == moment)
            .map(|(layer, added)| FunctionOfAMoment {
                moment,
                layer,
                function: added.defined.function,
            })
            .collect()
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct PersonAtTheWindow {
    pub is_busy: bool,
    pub shown_tab_that_waits: Option<TabNumber>,
    pub terminals_with_a_line: Vec<TerminalNumber>,
}

impl Runtime {
    pub fn set_the_person(&mut self, person: PersonAtTheWindow) {
        self.person = person;
    }

    #[must_use]
    pub fn can_take_a_function_of_a_moment(&self) -> bool {
        !self.has_settled_files() && self.commands.have_all_ended()
    }

    pub fn run_a_function_of_a_moment(&mut self, function: FunctionOfAMoment, tab: TabNumber) {
        self.commands.running = Some(Running::of_a_moment(function, tab));
    }

    #[must_use]
    pub fn moment_that_asked(&self, question: QuestionNumber) -> Option<MomentOfATab> {
        let running = self.commands.running.as_ref();
        running
            .filter(|running| running.waits_for(question))?
            .moment
    }

    #[must_use]
    pub fn closes_in_a_moment(&self, tab: TabNumber, which: TerminalOfATab) -> bool {
        let running = self.commands.running.as_ref();
        running.is_some_and(|running| running.moment.is_some() && running.closes(tab, which))
    }

    pub(super) fn is_kept_by_the_person(&self, running: &Running) -> bool {
        let PersonAtTheWindow {
            is_busy,
            shown_tab_that_waits,
            ..
        } = self.person;
        running
            .moment
            .is_some_and(|of| is_busy || shown_tab_that_waits.is_some_and(|shown| shown != of.tab))
    }

    fn takes_the_keyboard_away(&self, call: &Call) -> bool {
        let is_of_the_shown_tab = tab_in(call).is_some_and(|tab| self.view.selected == Some(tab));
        match call.name.as_str() {
            "select-tab" | "focus" | "close-window" | "close-settings" => true,
            "close-tab" => is_of_the_shown_tab,
            "close-drawer" => is_of_the_shown_tab && self.view.focus == TerminalOfATab::Drawer,
            _ => false,
        }
    }

    pub(super) fn what_keeps_a_moment_from(
        &self,
        running: &Running,
        call: &Call,
    ) -> Option<&'static str> {
        running.moment?;
        match call.name.as_str() {
            "send-text" if terminal_at(call, 1) == TerminalOfATab::Agent => Some(NO_PERSON),
            "send-text" => {
                let tab = tab_in(call).and_then(|tab| self.view.tab(tab));
                let drawer = tab.and_then(|held| held.tab.drawer);
                let lines = &self.person.terminals_with_a_line;
                drawer
                    .is_some_and(|drawer| lines.contains(&drawer))
                    .then_some(PERSON_BUSY)
            }
            "paste"
            | "open-find"
            | "open-command-palette"
            | "open-settings"
            | "edit-name"
            | "show-menu"
            | "choose-folder"
            | "choose-font"
            | "edit-configuration"
            | "toggle-quick-terminal" => Some(NO_PERSON),
            _ if self.is_kept_by_the_person(running) && self.takes_the_keyboard_away(call) => {
                Some(PERSON_BUSY)
            }
            _ => None,
        }
    }
}
