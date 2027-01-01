use hanji_configuration::pipe::shape::Area;
use hanji_configuration::pipe::told::{Key, Modifier};
use hanji_configuration::sentences::question_before_closing;
use hanji_configuration::view::TerminalOfATab;

use crate::accessibility::{ActOfAPress, AskedAbout};
use crate::block::{Block, BlockButton, KeyOfAButton, PlacedBlock};
use crate::computer::InPlaceOfAProgram;
use crate::keys::table::{CODE_OF_ENTER, CODE_OF_ESCAPE, CODE_OF_THE_ENTER_OF_THE_KEYPAD};
use crate::others::texts::INPUT_WAS_DROPPED;
use crate::pasting::question_about;
use crate::session::Session;

const NUMBER_OF_THE_QUESTION: u32 = 6;
const NUMBER_OF_THE_CONFIRMATION: u32 = 7;
const NUMBER_OF_THE_CANCELLATION: u32 = 8;
const NUMBER_OF_THE_TEXT_WITHOUT_A_TAB: u32 = 9;
pub(super) const NUMBER_OF_THE_BUTTON_FOR_A_NEW_TAB: u32 = 10;
const NUMBER_OF_THE_TEXT_OF_THE_AGENT: u32 = 11;
const NUMBER_OF_THE_TEXT_OF_THE_DRAWER: u32 = 12;

const PASTE: &str = "붙여넣기";
const CLOSE: &str = "닫기";
const CANCEL: &str = "취소";
const GO_ON_TYPING: &str = "계속 입력";
const NO_TAB: &str = "열린 탭이 없어요";
const NEW_TAB: &str = "새 탭";

fn question(text: String, confirmation: &'static str) -> Block {
    Block {
        number_of_the_text: NUMBER_OF_THE_QUESTION,
        text,
        buttons: vec![
            BlockButton {
                number: NUMBER_OF_THE_CONFIRMATION,
                title: confirmation,
                key: Some(KeyOfAButton::CommandWithReturn),
                is_the_first_choice: true,
            },
            BlockButton {
                number: NUMBER_OF_THE_CANCELLATION,
                title: CANCEL,
                key: Some(KeyOfAButton::Escape),
                is_the_first_choice: false,
            },
        ],
        covers_what_is_below: true,
    }
}

fn question_about_dropped_input() -> Block {
    Block {
        number_of_the_text: NUMBER_OF_THE_QUESTION,
        text: INPUT_WAS_DROPPED.to_owned(),
        buttons: vec![BlockButton {
            number: NUMBER_OF_THE_CONFIRMATION,
            title: GO_ON_TYPING,
            key: Some(KeyOfAButton::Escape),
            is_the_first_choice: true,
        }],
        covers_what_is_below: true,
    }
}

fn number_of_the_text_of(which: TerminalOfATab) -> u32 {
    match which {
        TerminalOfATab::Agent => NUMBER_OF_THE_TEXT_OF_THE_AGENT,
        TerminalOfATab::Drawer => NUMBER_OF_THE_TEXT_OF_THE_DRAWER,
    }
}

impl Session {
    pub(super) fn asked_about(&self) -> Option<AskedAbout> {
        if self.elsewhere.input.is_asked_about {
            return Some(AskedAbout::DroppedInput);
        }
        if let Some(held) = &self.typing.paste_in_question {
            return Some(AskedAbout::Paste(held.question));
        }
        let closing = self.configuration.runtime.question()?;
        Some(AskedAbout::Closing(closing))
    }

    pub(super) fn has_a_question(&self) -> bool {
        self.asked_about().is_some()
    }

    pub(super) fn acts_of_the_question(&self) -> Vec<(u32, ActOfAPress)> {
        let answers = [
            (NUMBER_OF_THE_CONFIRMATION, true),
            (NUMBER_OF_THE_CANCELLATION, false),
        ];
        let acts_about = |asked| {
            answers
                .map(|(number, is_confirmed)| (number, ActOfAPress::Answers(asked, is_confirmed)))
        };
        self.asked_about()
            .into_iter()
            .flat_map(acts_about)
            .collect()
    }

    pub(super) fn close_every_question(&mut self) {
        self.elsewhere.input.is_asked_about = false;
        self.typing.close_the_question_of_a_paste();
        while self.configuration.runtime.question().is_some() {
            self.configuration.runtime.answer_the_question(false);
        }
    }

    pub(super) fn answer_the_question(&mut self, is_confirmed: bool) {
        match self.asked_about() {
            Some(AskedAbout::DroppedInput) => self.elsewhere.input.is_asked_about = false,
            Some(AskedAbout::Paste(_)) => self.answer_the_question_of_a_paste(is_confirmed),
            Some(AskedAbout::Closing(_)) => {
                self.configuration.runtime.answer_the_question(is_confirmed);
            }
            None => {}
        }
    }

    pub(super) fn press_in_the_question(&mut self, key: &Key) {
        let held = |modifier| key.modifiers.hold(modifier);
        let is_with_another =
            held(Modifier::Shift) || held(Modifier::Control) || held(Modifier::Option);
        let is_with_command = held(Modifier::Command);
        match key.code {
            CODE_OF_ESCAPE if !is_with_another && !is_with_command => {
                self.answer_the_question(false);
            }
            CODE_OF_ENTER | CODE_OF_THE_ENTER_OF_THE_KEYPAD
                if !is_with_another && is_with_command =>
            {
                self.answer_the_question(true);
            }
            _ => {}
        }
    }

    pub(super) fn press_the_button(&mut self, number: u32) {
        match number {
            NUMBER_OF_THE_CONFIRMATION => self.answer_the_question(true),
            NUMBER_OF_THE_CANCELLATION => self.answer_the_question(false),
            NUMBER_OF_THE_BUTTON_FOR_A_NEW_TAB
                if !self.has_a_question()
                    && !self.elsewhere.has_an_open_panel()
                    && !self.the_first_start_stands() =>
            {
                self.open_a_tab(None, false);
            }
            _ => {}
        }
    }

    fn open_question(&self) -> Option<Block> {
        if self.elsewhere.input.is_asked_about {
            return Some(question_about_dropped_input());
        }
        if let Some(held) = &self.typing.paste_in_question {
            return Some(question(question_about(&held.paste), PASTE));
        }
        let asked = self.configuration.runtime.question()?;
        Some(question(
            question_before_closing(asked.stops).to_owned(),
            CLOSE,
        ))
    }

    pub(super) fn placed_question(&self) -> Option<PlacedBlock> {
        let window = Area::at_the_origin(self.app.window()?.size);
        let line = self.app.fonts.height_of_a_line_of_macos(1.0)?;
        Some(self.open_question()?.within(window, line))
    }

    pub(super) fn placed_blocks_of_the_terminals(&self) -> Vec<PlacedBlock> {
        let Some(line) = self.app.fonts.height_of_a_line_of_macos(1.0) else {
            return Vec::new();
        };
        if self.are_the_terminals_covered() {
            return Vec::new();
        }
        if self.shown.is_none() && !self.is_the_quick_terminal() {
            let place = self.app.place_of_the_terminals;
            let shown = place.filter(|_| self.computer.has_told_its_tabs());
            let without_a_tab = Block {
                number_of_the_text: NUMBER_OF_THE_TEXT_WITHOUT_A_TAB,
                text: self
                    .why_no_tab_was_opened
                    .clone()
                    .unwrap_or_else(|| NO_TAB.to_owned()),
                buttons: vec![BlockButton {
                    number: NUMBER_OF_THE_BUTTON_FOR_A_NEW_TAB,
                    title: NEW_TAB,
                    key: None,
                    is_the_first_choice: true,
                }],
                covers_what_is_below: false,
            };
            return shown
                .map(|area| without_a_tab.within(area, line))
                .into_iter()
                .collect();
        }
        let block_of = |(which, terminal, area): (TerminalOfATab, _, Area)| {
            let known = self.computer.terminal(terminal)?;
            let in_its_place = if !self.is_the_quick_terminal() {
                known.in_place_of_the_program(which)
            } else if self.quick_shell_failed_at_its_start() {
                known.in_place_of_the_program(TerminalOfATab::Drawer)
            } else {
                InPlaceOfAProgram::Nothing
            };
            let block_with = |text: String| Block {
                number_of_the_text: number_of_the_text_of(which),
                text,
                buttons: Vec::new(),
                covers_what_is_below: true,
            };
            match in_its_place {
                InPlaceOfAProgram::Nothing => None,
                InPlaceOfAProgram::InsteadOfItsScreen(text) => {
                    Some(block_with(text).within(area, line))
                }
                InPlaceOfAProgram::BelowItsLastScreen(text) => {
                    Some(block_with(text.to_owned()).at_the_end_of(area, line))
                }
            }
        };
        self.terminals_in_the_window()
            .into_iter()
            .filter_map(block_of)
            .collect()
    }
}
