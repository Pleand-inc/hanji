use std::time::{Duration, Instant};

use hanji_configuration::keys::Combination;
use hanji_configuration::layout::Plan;
use hanji_configuration::pipe::shape::Area;
use hanji_configuration::pipe::told::{Key, Modifier};
use hanji_configuration::search::Search;
use hanji_configuration::whole_numbers::whole_part_of;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::screen::History;
use hanji_protocol::viewer::FromViewer;

use crate::contents::finding::{FindStep, Finding, Marks, Step};
use crate::contents::text::Span;
use crate::keys::table::{CODE_OF_ENTER, CODE_OF_ESCAPE, CODE_OF_THE_ENTER_OF_THE_KEYPAD};
use crate::session::Session;
use crate::session::pointing::read_of;
use crate::text_field::{PartsOfTheField, Room, TextField};

const LONGEST_WAIT_FOR_ROWS: Duration = Duration::from_secs(5);
const NOT_FOUND_FOR_WANT_OF_ROWS: &str =
    "글을 모두 불러오지 못해서 찾지 못했어요. 다시 시도해 주세요";
const MODIFIERS_BESIDE_SHIFT: [Modifier; 3] =
    [Modifier::Command, Modifier::Control, Modifier::Option];
const COMBINATIONS_OF_THE_FIELD: [(&str, InTheField); 5] = [
    ("cmd+f", InTheField::OpensAnew),
    ("cmd+v", InTheField::Pastes),
    ("cmd+c", InTheField::Copies),
    ("cmd+x", InTheField::Cuts),
    ("cmd+a", InTheField::SelectsAll),
];
const ROOM_OF_THE_FIELD: Room = Room {
    characters: 200,
    bytes: 3_072,
};

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct FindBar {
    terminal: TerminalNumber,
    field: TextField,
    finding: Finding,
    stands_over_the_last_rows: bool,
    waits_until: Option<Instant>,
    has_a_match_to_show: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum InTheField {
    Goes(Step),
    Closes,
    OpensAnew,
    Pastes,
    Copies,
    Cuts,
    SelectsAll,
    Edits,
}

impl InTheField {
    fn of(key: &Key) -> Option<Self> {
        let is_held = |modifier: &Modifier| key.modifiers.hold(*modifier);
        let is_with_shift_at_most = !MODIFIERS_BESIDE_SHIFT.iter().any(is_held);
        let is_with_shift = is_held(&Modifier::Shift);
        match key.code {
            CODE_OF_ENTER | CODE_OF_THE_ENTER_OF_THE_KEYPAD if is_with_shift_at_most => {
                Some(Self::Goes(if is_with_shift {
                    Step::Newer
                } else {
                    Step::Older
                }))
            }
            CODE_OF_ESCAPE if is_with_shift_at_most && !is_with_shift => Some(Self::Closes),
            _ => {
                Self::of_a_combination(key).or_else(|| TextField::uses(key).then_some(Self::Edits))
            }
        }
    }

    fn of_a_combination(key: &Key) -> Option<Self> {
        let pressed = Combination::pressed(key)?;
        COMBINATIONS_OF_THE_FIELD
            .into_iter()
            .find(|(written, _)| Combination::written(written) == Ok(pressed))
            .map(|(_, does)| does)
    }
}

impl FindBar {
    fn over(terminal: TerminalNumber) -> Self {
        Self {
            terminal,
            field: TextField::with_all_selected("", ROOM_OF_THE_FIELD),
            finding: Finding::default(),
            stands_over_the_last_rows: false,
            waits_until: None,
            has_a_match_to_show: false,
        }
    }

    fn look_for_what_the_field_holds(&mut self) {
        if self
            .finding
            .look_for(&self.field.text_with_the_composition())
        {
            self.waits_until = None;
        }
    }

    fn go(&mut self, step: Step) {
        self.look_for_what_the_field_holds();
        self.finding.step(step);
    }

    fn search(&self) -> Search {
        let count = self.finding.count();
        Search {
            text: self.field.text_with_the_composition(),
            count: count.map(|count| count.matches),
            place: count.and_then(|count| count.place),
            has_more: count.is_some_and(|count| count.has_more),
        }
    }

    pub(super) fn count_of_rows(&self) -> usize {
        self.finding.count_of_rows()
    }

    pub(super) fn parts(&self) -> PartsOfTheField {
        self.field.parts()
    }

    pub(super) fn selected_text(&self) -> &str {
        self.field.selected_text()
    }

    pub(super) fn insert(&mut self, text: &str) {
        self.field.insert(text);
    }

    pub(super) fn paste(&mut self, text: &str) {
        self.field
            .insert(text.split(['\n', '\r']).next().unwrap_or_default());
    }

    pub(super) fn compose(&mut self, text: &str) {
        self.field.compose(text);
    }
}

impl Session {
    pub(super) fn open_the_find_bar(&mut self) {
        let is_taken = self.has_a_question()
            || self.opened.is_some()
            || self.elsewhere.has_an_open_panel()
            || self.the_first_start_stands();
        let Some(terminal) = self.focused_terminal().filter(|_| !is_taken) else {
            return;
        };
        self.close_the_field();
        self.close_the_find_bar();
        self.close_the_settings();
        self.end_the_composition();
        self.pointing.drop_what_waits();
        self.pointing.lose_the_releases();
        self.selection = self
            .selection
            .filter(|selected| selected.terminal != terminal);
        self.hold_the_view_of(terminal, true);
        self.find_bar = Some(FindBar::over(terminal));
    }

    fn hold_the_view_of(&mut self, terminal: TerminalNumber, holds: bool) {
        if let Some(known) = self.computer.terminal_mut(terminal) {
            known.contents.hold_the_view_at_new_output(holds);
        }
    }

    pub(super) fn close_the_find_bar(&mut self) {
        if let Some(bar) = self.find_bar.take() {
            self.drop_the_input_of_the_find_bar();
            self.hold_the_view_of(bar.terminal, false);
        }
    }

    pub(super) fn close_the_find_bar_of_another_terminal(&mut self) {
        let focused = self.focused_terminal();
        if self
            .find_bar
            .as_ref()
            .is_some_and(|bar| Some(bar.terminal) != focused)
        {
            self.close_the_find_bar();
        }
    }

    pub(super) fn press_in_the_find_bar(&mut self, key: &Key) -> bool {
        let (Some(bar), Some(does)) = (&mut self.find_bar, InTheField::of(key)) else {
            return false;
        };
        match does {
            InTheField::Goes(step) => bar.go(step),
            InTheField::Closes => self.close_the_find_bar(),
            InTheField::OpensAnew => self.open_the_find_bar(),
            InTheField::Pastes => self.paste(),
            InTheField::Copies => self.copy(),
            InTheField::Cuts => {
                let cut = bar.field.cut();
                if !cut.is_empty() {
                    self.write_the_clipboard(cut);
                }
            }
            InTheField::SelectsAll => bar.field.select_all(),
            InTheField::Edits => bar.field.press(key),
        }
        true
    }

    pub(super) fn search(&self) -> Option<Search> {
        self.find_bar.as_ref().map(FindBar::search)
    }

    pub(super) fn end_of_the_wait_for_what_is_searched(&self) -> Option<Instant> {
        self.find_bar.as_ref()?.waits_until
    }

    pub(super) fn advance_the_finding(&mut self) {
        let Some(bar) = &mut self.find_bar else {
            return;
        };
        bar.look_for_what_the_field_holds();
        let Some(known) = self.computer.terminal(bar.terminal) else {
            return;
        };
        match bar.finding.next_step(&known.contents) {
            FindStep::Rests => {
                bar.waits_until = None;
                return;
            }
            FindStep::Found => {
                bar.waits_until = None;
                bar.has_a_match_to_show = true;
                return;
            }
            FindStep::Reads(wanted) if self.link.takes_input() => {
                let request = self.link.next_request();
                bar.finding.note_that_it_asked(request);
                let read = read_of(wanted, (request, bar.terminal));
                self.link.send(FromViewer::ReadHistory(read));
            }
            FindStep::Reads(_) | FindStep::Waits => {}
        }
        let waits_until = *bar
            .waits_until
            .get_or_insert(self.now + LONGEST_WAIT_FOR_ROWS);
        if waits_until <= self.now {
            bar.waits_until = None;
            bar.finding.give_up();
            self.app
                .notices
                .tell_what_happened(NOT_FOUND_FOR_WANT_OF_ROWS.to_owned(), self.now);
        }
    }

    pub(super) fn hear_what_is_searched(&mut self, history: &History) -> bool {
        let Some(bar) = &mut self.find_bar else {
            return false;
        };
        let is_of_the_search = bar.finding.take(history);
        if is_of_the_search && !bar.finding.waits_for(history.request) {
            bar.waits_until = None;
        }
        is_of_the_search
    }

    pub(super) fn ask_anew_for_what_is_searched(&mut self) {
        let link = &self.link;
        if let Some(bar) = &mut self.find_bar {
            bar.finding
                .keep_what_is_sent_later(|request| link.sends_later(request));
        }
    }

    fn count_of_covered_rows(&self) -> u64 {
        let height = self
            .laid_out
            .plan
            .as_ref()
            .map_or(0.0, Plan::height_of_the_find_bar);
        let rows = self
            .cell()
            .map_or(0.0, |cell| (height / cell.height).ceil());
        u64::from(whole_part_of(rows))
    }

    pub(super) fn show_the_current_match(&mut self) {
        let covered = self.count_of_covered_rows();
        let runtime = &self.configuration.runtime;
        let is_being_built =
            runtime.trees().find_bar.is_none() && (runtime.draws() || runtime.wants_a_frame());
        let Some(bar) = self
            .find_bar
            .as_mut()
            .filter(|bar| bar.has_a_match_to_show && !is_being_built)
        else {
            return;
        };
        bar.has_a_match_to_show = false;
        bar.stands_over_the_last_rows = false;
        let (Some(Span { start, end }), Some(known)) = (
            bar.finding.current(),
            self.computer.terminal_mut(bar.terminal),
        ) else {
            return;
        };
        let contents = &mut known.contents;
        let view = contents.rows_in_view();
        let is_clear = view.start + covered <= start.row && end.row < view.end;
        if !is_clear {
            contents.show_near_the_middle(start.row + (end.row - start.row) / 2);
        }
        bar.stands_over_the_last_rows = start.row < contents.rows_in_view().start + covered;
    }

    pub(super) fn area_of_the_find_bar(&self) -> Option<Area> {
        let bar = self.find_bar.as_ref()?;
        let plan = self.laid_out.plan.as_ref()?;
        plan.trees.find_bar.as_ref()?;
        let whole = self.area_of_the_terminal(bar.terminal)?;
        let height = plan.height_of_the_find_bar().min(whole.height);
        let below = if bar.stands_over_the_last_rows {
            whole.height - height
        } else {
            0.0
        };
        Some(Area {
            y: whole.y + below,
            height,
            ..whole
        })
    }

    pub(super) fn marks_in(&self, terminal: TerminalNumber) -> Marks {
        let bar = self
            .find_bar
            .as_ref()
            .filter(|bar| bar.terminal == terminal);
        bar.zip(self.computer.terminal(terminal))
            .map_or_default(|(bar, known)| bar.finding.marks_in(&known.contents))
    }
}
