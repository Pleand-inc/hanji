use std::mem;

use hanji_engine::terminal::{ScreenInUse, Size, Terminal};

use crate::allowed::{
    Given, Leaving, MainScreenUnderTheAlternate, SAVING_OF_THE_CURSOR, SavedOnTheMainScreen,
    drop_the_looks_of_empty_cells_of_no_line, gap_that_a_deletion_moved,
    gaps_at_a_change_of_the_size, gaps_whose_row_ended, gets_wider_after_a_change_of_the_look,
    given_by, holds_an_empty_row_of_the_alternate_screen, joined_by_the_reference,
    joins_a_character_of_16_points, keep_a_restored_cursor_between_the_margins,
    keep_the_cell_of_the_cursor_left_behind, keep_the_first_place_of_a_saved_cursor,
    keep_the_saved_place_of_the_engine, keep_the_tab_stops, loses_the_look_of_a_gap_in_an_erasure,
    repeat_of_the_character_of_the_program, restores_the_place_of_an_earlier_use,
    row_that_goes_on_after_an_erasure, rows_that_end_with_a_background,
    rows_without_their_continuation,
};
use crate::engine_side::{
    CursorInItsLine, copy_of, has_a_saved_cursor, last_row_in_use_when_cut_to,
    letter_in_the_set_in_force, place_of_the_saved_cursor, screen_of, values_of_the_look_in_use,
};
use crate::failure::Failure;
use crate::history_watch::HistoryWatch;
use crate::moment::{Happening, Moment, Standing};
use crate::pieces::{Piece, Stream};
use crate::reference_side::Reference;
use crate::report::{Allowed, Outcome, Report, Row, TABLE};
use crate::sizes::{
    differs_in_looks_alone, differs_in_rows_with_a_background,
    has_another_count_of_empty_rows_in_the_history, has_further_empty_lines_in_the_history,
    holds_other_lines, keep_the_column_of_a_cursor_whose_row_left,
    keep_the_cursor_on_its_wide_character, keeps_an_empty_row_that_the_engine_lets_go,
    lets_the_empty_rows_of_the_engine_leave, place_the_rows_as_the_engine_does,
    shows_a_gap_whose_look_the_engine_alone_has,
    shows_a_row_with_a_gap_whose_look_the_engine_alone_has, shows_other_rows,
    treat_the_prompt_as_the_engine_does,
};
use crate::steps::{Divider, Step};
use crate::taking_back::take_back_the_empty_cells_that_belong_to_no_line;

pub const BYTES_OF_A_PART: usize = 4_096;

pub fn compare(stream: &Stream, bytes_of_a_part: usize) -> Result<Report, Failure> {
    compare_with(stream, bytes_of_a_part, &TABLE)
}

pub fn compare_with(
    stream: &Stream,
    bytes_of_a_part: usize,
    table: &[Row],
) -> Result<Report, Failure> {
    let mut comparison = Comparison::new(stream, bytes_of_a_part, table)?;
    for piece in &stream.pieces {
        match piece {
            Piece::Output(output) => comparison.take_output(output)?,
            Piece::Size(size) => comparison.take_a_size(*size)?,
        }
    }
    comparison.end()
}

struct Comparison {
    engine: Terminal,
    reference: Reference,
    divider: Divider,
    moment: Moment,
    table: Vec<Row>,
    bytes_of_a_part: usize,
    end_of_the_part: usize,
    is_between_steps: bool,
    sizes_that_wait: Vec<Size>,
    aligns_the_rows: bool,
    rows_were_placed: bool,
    row_that_lets_the_lines_differ: Option<Row>,
    main_screen_under_the_alternate: MainScreenUnderTheAlternate,
    watch: HistoryWatch,
    report: Report,
}

impl Comparison {
    fn new(stream: &Stream, bytes_of_a_part: usize, table: &[Row]) -> Result<Self, Failure> {
        let engine = Terminal::new(stream.size).map_err(Failure::Engine)?;
        Ok(Self {
            reference: Reference::new(stream.size)?,
            divider: Divider::default(),
            moment: Moment::at_the_start_of(&engine)?,
            engine,
            table: table.to_vec(),
            bytes_of_a_part,
            end_of_the_part: bytes_of_a_part,
            is_between_steps: true,
            sizes_that_wait: Vec::new(),
            aligns_the_rows: stream.changes_the_size()
                && table.contains(&Row::RowWithoutItsContinuation),
            rows_were_placed: false,
            row_that_lets_the_lines_differ: None,
            main_screen_under_the_alternate: MainScreenUnderTheAlternate::default(),
            watch: HistoryWatch::default(),
            report: Report::default(),
        })
    }

    fn take_output(&mut self, output: &[u8]) -> Result<(), Failure> {
        for part in output.chunks(BYTES_OF_A_PART) {
            for step in self.divider.steps_in(part) {
                self.take_a_step(step)?;
            }
        }
        Ok(())
    }

    fn take_a_step(&mut self, step: Step) -> Result<(), Failure> {
        if self.report.outcome != Outcome::Same {
            return Ok(());
        }
        let end = step.offset + step.bytes.len();
        if end > self.end_of_the_part && self.is_between_steps {
            self.compare_the_screens()?;
            if self.report.outcome != Outcome::Same {
                return Ok(());
            }
            while self.end_of_the_part < end {
                self.end_of_the_part += self.bytes_of_a_part.max(1);
            }
        }
        self.is_between_steps = step.ends_in_text;
        let on_the_alternate_screen = self.engine_that_the_step_can_switch_back(&step)?;
        self.engine.take(&step.bytes);
        if let Some(engine) = on_the_alternate_screen
            && self.engine.screen_in_use() == ScreenInUse::Main
        {
            self.switch_back_before_the_end_of_the_command(engine, step.offset)?;
        }
        if self.report.outcome == Outcome::Same {
            self.give_to_the_reference(Happening::Step(step))?;
        }
        self.report.bytes = end;
        if self.is_between_steps {
            for size in mem::take(&mut self.sizes_that_wait) {
                self.change_the_size(size)?;
            }
        }
        Ok(())
    }

    fn engine_that_the_step_can_switch_back(
        &self,
        step: &Step,
    ) -> Result<Option<Terminal>, Failure> {
        let can_switch_back = self.table.contains(&Row::EndOfACommand)
            && self.engine.screen_in_use() == ScreenInUse::Alternate
            && self.moment.trail.has_a_command_that_ends_in(step);
        can_switch_back.then(|| copy_of(&self.engine)).transpose()
    }

    fn switch_back_before_the_end_of_the_command(
        &mut self,
        on_the_alternate_screen: Terminal,
        offset: usize,
    ) -> Result<(), Failure> {
        let switch = self.moment.trail.switch_back_to_the_main_screen();
        let after_it = mem::replace(&mut self.engine, on_the_alternate_screen);
        self.engine.take(switch);
        for step in Divider::default().steps_in(switch) {
            self.give_to_the_reference(Happening::Step(Step { offset, ..step }))?;
        }
        self.engine = after_it;
        Ok(())
    }

    fn take_a_size(&mut self, size: Size) -> Result<(), Failure> {
        if self.is_between_steps && self.divider.bytes_that_wait() == 0 {
            self.change_the_size(size)
        } else {
            self.sizes_that_wait.push(size);
            Ok(())
        }
    }

    fn change_the_size(&mut self, size: Size) -> Result<(), Failure> {
        if self.report.outcome != Outcome::Same {
            return Ok(());
        }
        self.compare_the_screens()?;
        if self.report.outcome != Outcome::Same || size == self.engine.size() {
            return Ok(());
        }
        let parted = self
            .watch
            .row_that_parts_the_lines()
            .filter(|row| self.table.contains(row));
        if let Some(row) = parted
            && size.columns != self.engine.size().columns
        {
            self.leave_at(row);
            return Ok(());
        }
        let can_be_parted = self.watch.row_that_can_part_the_lines();
        let shows_the_main_screen = self.engine.screen_in_use() == ScreenInUse::Main;
        if shows_the_main_screen {
            self.row_that_lets_the_lines_differ =
                self.row_of_the_lines_that_differ_in(&self.engine)?;
        }
        let can_show_what_the_reference_has_otherwise = [
            self.moment.saved_on_the_main_screen.row(),
            self.row_that_lets_the_lines_differ
                .filter(|_| shows_the_main_screen),
        ];
        self.main_screen_under_the_alternate.change_the_size(size)?;
        self.moment.last_row_in_use_before_the_size =
            last_row_in_use_when_cut_to(&self.engine, size.columns);
        self.moment.rows_of_the_history_before_the_size =
            self.engine.count_of_rows_of_the_history();
        self.moment.cursor_before_the_size = Some(CursorInItsLine::of(&self.engine));
        self.moment.saved_cursor_before_the_size = place_of_the_saved_cursor(&mut self.engine)?;
        self.engine.change_the_size(size).map_err(Failure::Engine)?;
        self.give_to_the_reference(Happening::Size(size))?;
        self.look_for_a_saved_cursor_in_a_line_that_was_joined(can_be_parted)?;
        self.compare_the_screens()?;
        if !matches!(self.report.outcome, Outcome::Differs { .. }) {
            return Ok(());
        }
        let differs_in_looks_alone =
            differs_in_looks_alone(&self.engine, &self.reference, &self.moment)?;
        let a_line_was_parted = self.has_parted_a_line_at_the_last_byte();
        let row = can_be_parted
            .filter(|_| a_line_was_parted || !differs_in_looks_alone)
            .into_iter()
            .chain(
                can_show_what_the_reference_has_otherwise
                    .into_iter()
                    .flatten(),
            )
            .find(|row| self.table.contains(row));
        if let Some(row) = row {
            self.leave_at(row);
        }
        Ok(())
    }

    fn row_of_the_lines_that_differ_in(
        &self,
        main_screen: &Terminal,
    ) -> Result<Option<Row>, Failure> {
        let Some(row) = self.row_that_lets_the_lines_differ else {
            return Ok(None);
        };
        Ok(holds_other_lines(main_screen, &self.reference)?.then_some(row))
    }

    fn leave_at(&mut self, row: Row) {
        self.report.outcome = Outcome::LeftAtARowOfTheTable {
            row,
            offset: self.report.bytes,
        };
    }

    fn give_to_the_reference(&mut self, happening: Happening) -> Result<(), Failure> {
        self.moment.happening = happening;
        self.moment.before = self.moment.after;
        self.moment.after = Standing::of(&self.engine);
        self.moment.joined_by_the_reference = if self.moment.shows_a_character() {
            joined_by_the_reference(&self.reference, &self.moment)?
        } else {
            None
        };
        self.moment.joins_a_character_of_16_points = joins_a_character_of_16_points(&self.moment)?;
        self.moment.gets_wider_after_a_change_of_the_look =
            gets_wider_after_a_change_of_the_look(&self.moment)?;
        self.moment.last_letter_in_the_set_in_force = match self.moment.letter_that_is_repeated() {
            Some(letter) => letter_in_the_set_in_force(&self.engine, letter)?,
            None => None,
        };
        self.moment.the_reference_hides_a_wrap =
            !self.moment.shows_a_character() && self.reference.hides_a_wrap()?;
        if self.is_between_steps {
            self.moment.look_in_use = values_of_the_look_in_use(&mut self.engine);
        }
        let row = Row::PromptAtAChangeOfTheSize;
        if self.table.contains(&row)
            && treat_the_prompt_as_the_engine_does(&mut self.reference, &mut self.moment)?
        {
            self.note(row);
        }
        self.look_at_the_main_screen_that_is_left()?;
        if self.moment.step().is_none() {
            let a_look_was_given = self.has_noted(Row::LookOfAGapWhoseRowEnds);
            take_back_the_empty_cells_that_belong_to_no_line(
                &mut self.reference,
                &mut self.moment,
                a_look_was_given,
            )?;
        }
        let given = self.changes_by_the_table();
        self.reference.take(given.before.as_bytes());
        match (&self.moment.happening, &given.instead) {
            (_, Some(bytes)) => self.reference.take(bytes),
            (Happening::Step(step), None) => self.reference.take(&step.bytes),
            (Happening::Size(size), None) => self.reference.change_the_size(*size)?,
        }
        self.reference.take(given.after.as_bytes());
        self.follow_a_restored_cursor()?;
        self.follow_the_engine_after_a_size()?;
        if self.is_between_steps && self.report.outcome == Outcome::Same {
            self.follow_the_ends_of_the_rows()?;
        }
        self.moment
            .leave_a_trail_of(&self.engine, &self.reference)?;
        if self.is_between_steps {
            self.align_the_rows()?;
        }
        Ok(())
    }

    fn look_at_the_main_screen_that_is_left(&mut self) -> Result<(), Failure> {
        if !self.aligns_the_rows || !self.moment.enters_the_alternate_screen() {
            return Ok(());
        }
        let left = MainScreenUnderTheAlternate::at_the_switch_from_it(&self.engine)?;
        self.row_that_lets_the_lines_differ = match left.main_screen() {
            Some(main_screen) => self.row_of_the_lines_that_differ_in(main_screen)?,
            None => None,
        };
        self.main_screen_under_the_alternate = left;
        Ok(())
    }

    fn changes_by_the_table(&mut self) -> Given {
        let mut all = Given::default();
        for row in &self.table {
            let Some(given) = given_by(*row, &mut self.moment) else {
                continue;
            };
            all.before.push_str(&given.before);
            all.after.push_str(&given.after);
            all.instead = given.instead.or(all.instead);
            self.report.allowed.push(Allowed {
                row: *row,
                offset: offset_of(&self.moment, &self.report),
            });
        }
        if let Some(repeat) = repeat_of_the_character_of_the_program(&mut self.moment) {
            all.instead = repeat.instead;
        }
        all
    }

    fn follow_the_ends_of_the_rows(&mut self) -> Result<(), Failure> {
        let row = Row::ErasureInsideARowThatGoesOn;
        if self.table.contains(&row)
            && (self.aligns_the_rows
                || loses_the_look_of_a_gap_in_an_erasure(
                    &self.engine,
                    &self.reference,
                    &self.moment,
                )?)
            && let Some(text) = row_that_goes_on_after_an_erasure(
                &mut self.engine,
                &self.reference,
                &mut self.moment,
            )?
        {
            self.reference.take(text.as_bytes());
            self.note(row);
        }
        let row = Row::LookOfAGapWhoseRowEnds;
        if self.table.contains(&row) {
            for look_again in [gaps_whose_row_ended, gap_that_a_deletion_moved] {
                if let Some(text) = look_again(&mut self.engine, &self.reference, &mut self.moment)?
                {
                    self.reference.take(text.as_bytes());
                    self.note(row);
                }
            }
        }
        Ok(())
    }

    fn follow_the_empty_cells_after_a_size(&mut self) -> Result<(), Failure> {
        let row = Row::LookOfAnEmptyCellOfNoLine;
        if self.table.contains(&row)
            && drop_the_looks_of_empty_cells_of_no_line(
                &mut self.engine,
                &mut self.reference,
                &mut self.moment,
            )?
        {
            self.note(row);
        }
        Ok(())
    }

    fn follow_the_gaps_after_a_size(&mut self) -> Result<(), Failure> {
        let row = Row::LookOfAGapAtAChangeOfTheSize;
        if self.table.contains(&row)
            && let Some(text) =
                gaps_at_a_change_of_the_size(&mut self.engine, &self.reference, &mut self.moment)?
        {
            self.reference.take(text.as_bytes());
            self.note(row);
        }
        Ok(())
    }

    fn follow_a_cursor_behind_the_text(&mut self) -> Result<(), Failure> {
        let row = Row::CursorLeftBehindTheText;
        if self.table.contains(&row)
            && keep_the_cell_of_the_cursor_left_behind(
                &mut self.engine,
                &mut self.reference,
                &mut self.moment,
            )?
        {
            self.note(row);
        }
        Ok(())
    }

    fn follow_the_engine_after_a_size(&mut self) -> Result<(), Failure> {
        if !self.moment.shows_a_screen_after_a_size() {
            return Ok(());
        }
        let (leaving, row_from_before_the_switch) = if self.moment.leaves_the_alternate_screen() {
            self.moment.cursor_before_the_size =
                self.main_screen_under_the_alternate.cursor_at_the_switch();
            (
                self.main_screen_under_the_alternate.leave(&self.moment),
                self.row_that_lets_the_lines_differ,
            )
        } else {
            (None, None)
        };
        if let Some(Leaving::AtOnce(row)) = leaving {
            self.leave_where_it_shows_another_screen(row)?;
        }
        if self.report.outcome == Outcome::Same {
            self.follow_what_a_size_moved()?;
        }
        if let Some(Leaving::AfterItWasFollowed(row)) = leaving {
            self.leave_where_it_shows_another_screen(row)?;
        }
        if let Some(row) = row_from_before_the_switch {
            self.leave_where_it_shows_another_screen(row)?;
        }
        if self.moment.leaves_the_alternate_screen() {
            self.leave_where_the_reference_joined_other_lines()?;
            self.leave_at_a_cursor_that_was_saved_elsewhere()?;
            if self.moment.restores_the_cursor() && has_a_saved_cursor(&mut self.engine) {
                if self.rows_were_placed && self.report.outcome == Outcome::Same {
                    self.leave_at_a_cursor_from_before_the_rows_were_placed()?;
                }
                self.reference.take(SAVING_OF_THE_CURSOR);
            }
        }
        if let Some(leaving) = leaving {
            self.let_the_lines_differ_at(leaving.row());
        }
        Ok(())
    }

    fn let_the_lines_differ_at(&mut self, row: Row) {
        if self.table.contains(&row) {
            self.row_that_lets_the_lines_differ.get_or_insert(row);
        }
    }

    fn leave_where_it_shows_another_screen(&mut self, row: Row) -> Result<(), Failure> {
        if self.report.outcome == Outcome::Same
            && self.table.contains(&row)
            && (self.engine.cursor() != self.reference.cursor()?
                || shows_other_rows(&self.engine, &self.reference, &self.moment)?)
        {
            self.leave_at(row);
        }
        Ok(())
    }

    fn leave_where_the_reference_joined_other_lines(&mut self) -> Result<(), Failure> {
        let row = self
            .watch
            .row_that_can_part_the_lines()
            .filter(|row| self.table.contains(row));
        if let Some(row) = row
            && self.report.outcome == Outcome::Same
            && shows_other_rows(&self.engine, &self.reference, &self.moment)?
            && !differs_in_looks_alone(&self.engine, &self.reference, &self.moment)?
        {
            self.leave_at(row);
        }
        Ok(())
    }

    fn leave_at_a_cursor_that_was_saved_elsewhere(&mut self) -> Result<(), Failure> {
        let row = self
            .moment
            .saved_on_the_main_screen
            .row()
            .filter(|row| self.table.contains(row));
        if let Some(row) = row
            && self.report.outcome == Outcome::Same
            && self.moment.restores_the_cursor()
            && self.engine.cursor() != self.reference.cursor()?
        {
            self.leave_at(row);
        }
        Ok(())
    }

    fn follow_what_a_size_moved(&mut self) -> Result<(), Failure> {
        let row = Row::CursorOnAWideCharacterThatIsWrapped;
        if self.table.contains(&row)
            && keep_the_cursor_on_its_wide_character(
                &self.engine,
                &mut self.reference,
                &self.moment,
            )?
        {
            self.note(row);
        }
        self.follow_a_cursor_behind_the_text()?;
        self.follow_the_empty_cells_after_a_size()?;
        self.follow_the_rows_of_the_engine()?;
        self.leave_where_a_gap_came_back_without_its_look(
            shows_a_gap_whose_look_the_engine_alone_has,
        )?;
        if self.report.outcome != Outcome::Same {
            return Ok(());
        }
        self.look_for_a_saved_cursor_that_holds_a_row()?;
        self.leave_where_the_reference_lets_the_empty_rows_leave()?;
        self.look_for_empty_rows_that_one_alone_let_go()?;
        let row = Row::ColumnOfACursorWhoseRowLeft;
        if self.table.contains(&row)
            && keep_the_column_of_a_cursor_whose_row_left(
                &self.engine,
                &mut self.reference,
                &self.moment,
            )?
        {
            self.note(row);
        }
        let row = Row::SavedCursorBelowTheText;
        if self.table.contains(&row)
            && holds_an_empty_row_of_the_alternate_screen(
                &self.engine,
                &self.reference,
                &self.moment,
            )?
        {
            self.note(row);
            self.leave_at(row);
        }
        let row = Row::TabStopsAfterAChangeOfTheColumns;
        if self.table.contains(&row) && keep_the_tab_stops(&mut self.reference, &mut self.moment)? {
            self.note(row);
        }
        Ok(())
    }

    fn follow_the_rows_of_the_engine(&mut self) -> Result<(), Failure> {
        let row = Row::RowsAfterAChangeOfTheSize;
        if !self.table.contains(&row) {
            return self.follow_the_gaps_after_a_size();
        }
        let are_placed =
            place_the_rows_as_the_engine_does(&self.engine, &mut self.reference, &mut self.moment)?;
        if are_placed {
            self.note(row);
            self.rows_were_placed = true;
            self.let_the_lines_differ_at(row);
            self.follow_the_empty_cells_after_a_size()?;
        }
        self.follow_the_gaps_after_a_size()?;
        let are_others = are_placed
            && shows_other_rows(&self.engine, &self.reference, &self.moment)?
            || differs_in_rows_with_a_background(&self.engine, &self.reference, &self.moment)?;
        if are_others {
            self.leave_at(row);
        }
        Ok(())
    }

    fn leave_where_a_gap_came_back_without_its_look(
        &mut self,
        shows_such_a_gap: fn(&Terminal, &Reference, &Moment) -> Result<bool, Failure>,
    ) -> Result<(), Failure> {
        let row = self
            .watch
            .row_of_what_comes_back()
            .filter(|row| self.table.contains(row));
        if let Some(row) = row
            && self.report.outcome == Outcome::Same
            && shows_such_a_gap(&self.engine, &self.reference, &self.moment)?
        {
            self.leave_at(row);
        }
        Ok(())
    }

    fn follow_a_restored_cursor(&mut self) -> Result<(), Failure> {
        if !self.moment.restores_the_cursor() {
            return Ok(());
        }
        let row = Row::CursorRestoredOutsideTheMargins;
        if self.table.contains(&row)
            && keep_a_restored_cursor_between_the_margins(
                &mut self.engine,
                &mut self.reference,
                &self.moment,
            )?
        {
            self.note(row);
        }
        let restores_that_of_the_main_screen = self.moment.after.screen == ScreenInUse::Main
            && !self.moment.shows_a_screen_after_a_size();
        if restores_that_of_the_main_screen {
            self.follow_a_cursor_that_was_saved_elsewhere()?;
        }
        let row = Row::SavedCursorOfTheAlternateScreen;
        if self.table.contains(&row)
            && keep_the_first_place_of_a_saved_cursor(
                &mut self.engine,
                &mut self.reference,
                &mut self.moment,
            )?
        {
            self.note(row);
        }
        let row = Row::EarlierContentOfTheAlternateScreen;
        if self.table.contains(&row)
            && restores_the_place_of_an_earlier_use(&self.engine, &self.reference, &self.moment)?
        {
            self.leave_at(row);
        }
        let was_saved_before_the_rows_were_placed = self.rows_were_placed
            || restores_that_of_the_main_screen
                && self.moment.saved_on_the_main_screen
                    == SavedOnTheMainScreen::OnAScreenThatChangedItsSizeAgainWhileItWasLeft;
        if was_saved_before_the_rows_were_placed {
            self.leave_at_a_cursor_from_before_the_rows_were_placed()?;
        }
        Ok(())
    }

    fn leave_at_a_cursor_from_before_the_rows_were_placed(&mut self) -> Result<(), Failure> {
        let row = Row::RowsAfterAChangeOfTheSize;
        if self.table.contains(&row) && self.engine.cursor() != self.reference.cursor()? {
            self.leave_at(row);
        }
        Ok(())
    }

    fn look_for_a_saved_cursor_in_a_line_that_was_joined(
        &mut self,
        can_be_parted: Option<Row>,
    ) -> Result<(), Failure> {
        let Some(row) = can_be_parted.filter(|row| self.table.contains(row)) else {
            return Ok(());
        };
        let was_joined = self.has_parted_a_line_at_the_last_byte()
            || self.engine.count_of_rows_of_the_history()
                != self.reference.count_of_rows_of_the_history()?;
        if was_joined {
            self.moment.saved_on_the_main_screen = self
                .moment
                .saved_on_the_main_screen
                .after_a_line_was_joined(row, &self.moment);
        }
        Ok(())
    }

    fn has_parted_a_line_at_the_last_byte(&self) -> bool {
        self.report.allowed.last().is_some_and(|allowed| {
            allowed.row == Row::RowWithoutItsContinuation && allowed.offset == self.report.bytes
        })
    }

    fn follow_a_cursor_that_was_saved_elsewhere(&mut self) -> Result<(), Failure> {
        let Some(row) = self
            .moment
            .saved_on_the_main_screen
            .row()
            .filter(|row| self.table.contains(row))
        else {
            return Ok(());
        };
        if keep_the_saved_place_of_the_engine(
            &mut self.engine,
            &mut self.reference,
            &mut self.moment,
        )? {
            self.note(row);
        } else if self.moment.saved_on_the_main_screen
            == SavedOnTheMainScreen::AtAPlaceThatIsNotFollowed(row)
            && self.engine.cursor() != self.reference.cursor()?
        {
            self.leave_at(row);
        }
        Ok(())
    }

    fn look_for_a_saved_cursor_that_holds_a_row(&mut self) -> Result<(), Failure> {
        let row = Row::SavedCursorBelowTheText;
        if !self.table.contains(&row) || !has_a_saved_cursor(&mut self.engine) {
            return Ok(());
        }
        if keeps_an_empty_row_that_the_engine_lets_go(&self.engine, &self.reference, &self.moment)?
        {
            self.note(row);
            self.leave_at(row);
        } else if has_further_empty_lines_in_the_history(&self.engine, &self.reference)? {
            self.let_the_lines_differ_at(row);
        }
        Ok(())
    }

    fn leave_where_the_reference_lets_the_empty_rows_leave(&mut self) -> Result<(), Failure> {
        let row = Row::RowsAfterAChangeOfTheSize;
        if self.table.contains(&row)
            && self.report.outcome == Outcome::Same
            && lets_the_empty_rows_of_the_engine_leave(&self.engine, &self.reference, &self.moment)?
        {
            self.leave_at(row);
        }
        Ok(())
    }

    fn look_for_empty_rows_that_one_alone_let_go(&mut self) -> Result<(), Failure> {
        let row = Row::RowsAfterAChangeOfTheSize;
        if self.table.contains(&row)
            && has_another_count_of_empty_rows_in_the_history(
                &self.engine,
                &self.reference,
                &self.moment,
            )?
        {
            self.rows_were_placed = true;
            self.let_the_lines_differ_at(row);
        }
        Ok(())
    }

    fn note(&mut self, row: Row) {
        self.report.allowed.push(Allowed {
            row,
            offset: offset_of(&self.moment, &self.report),
        });
    }

    fn has_noted(&self, row: Row) -> bool {
        self.report.allowed.iter().any(|allowed| allowed.row == row)
    }

    fn align_the_rows(&mut self) -> Result<(), Failure> {
        if !self.aligns_the_rows {
            return Ok(());
        }
        if let Some(text) =
            rows_without_their_continuation(&mut self.engine, &self.reference, &mut self.moment)?
        {
            self.reference.take(text.as_bytes());
            self.note(Row::RowWithoutItsContinuation);
        }
        if self.table.contains(&Row::BackgroundOfAnEmptyCell)
            && let Some(text) = rows_that_end_with_a_background(
                &mut self.engine,
                &self.reference,
                &mut self.moment,
            )?
        {
            self.reference.take(text.as_bytes());
            self.note(Row::BackgroundOfAnEmptyCell);
        }
        if self.moment.shows_a_screen_after_a_size() {
            self.leave_where_a_gap_came_back_without_its_look(
                shows_a_row_with_a_gap_whose_look_the_engine_alone_has,
            )?;
        }
        self.watch.follow(&self.engine, &self.reference)
    }

    fn compare_the_screens(&mut self) -> Result<(), Failure> {
        if self.report.outcome != Outcome::Same {
            return Ok(());
        }
        let offset = self.report.bytes;
        if self.reference.failed_at_a_sequence()? {
            self.report.outcome = Outcome::NoReference { offset };
            return Ok(());
        }
        self.report.places += 1;
        let here = screen_of(&mut self.engine);
        let mut there = self.reference.screen()?;
        self.moment.stand_ins.show_what_they_stand_for(&mut there);
        if let Some(difference) = here.first_difference(&there) {
            self.report.outcome = Outcome::Differs { offset, difference };
        }
        Ok(())
    }

    fn end(mut self) -> Result<Report, Failure> {
        if self.is_between_steps {
            self.compare_the_screens()?;
        }
        Ok(self.report)
    }
}

fn offset_of(moment: &Moment, report: &Report) -> usize {
    moment.step().map_or(report.bytes, |step| step.offset)
}
