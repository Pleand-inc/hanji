use std::collections::VecDeque;
use std::mem;
use std::time::Instant;

use hanji_lisp::{Data, Failure, Language, Turn};
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::TabNumber;

use crate::candidate::{Candidate, CandidateStep, Settled};
use crate::command::{Commands, Given, OpenQuestion, Running, RunsIn, Wanted};
use crate::command_palette::{AnswerInThePalette, PaletteOfTheWindow};
use crate::definitions::Order;
use crate::drawing::{Beside, Broken, Drawing, Fault};
use crate::expression::{
    EndedExpression, Expression, ExpressionBeingRead, NotRun, ReadExpression, StepOfReading,
};
use crate::keys::Combination;
use crate::layers::Layers;
use crate::lines::left_out::{MOST_LISTED, told_of_those_not_listed};
use crate::loading::{ReadFiles, Said};
use crate::moments::{MomentOfATab, PersonAtTheWindow};
use crate::names::LayerName;
use crate::pipe::told::Key;
use crate::request::{
    Act, CameFrom, Effect, LastingNotice, NotKept, Notice, Origin, QuestionNumber, TabRequest,
};
use crate::search::Search;
use crate::sentences::{self, Failed};
use crate::settings::{FONT_SIZE, OptionsAreSet, Settings};
use crate::shipped::Shipped;
use crate::tree::Trees;
use crate::view::View;

const STEPS_OF_A_SLICE: usize = 10_000;

#[derive(Debug)]
pub enum Start {
    WithTheDefault,
    With {
        user: Option<ReadFiles>,
        copy: Option<ReadFiles>,
    },
}

#[derive(Debug)]
struct Attempt {
    origin: Origin,
    read: Option<ReadFiles>,
    is_of_the_start: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Turns {
    CommandsFirst,
    FilesFirst,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Notifications {
    AreAllowed,
    AreRefused,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Saved {
    an_option: bool,
    a_size: bool,
}

#[derive(Debug, Default)]
struct FailureAtTheStart {
    has_happened: bool,
    untold: Option<Failure>,
}

#[derive(Debug)]
pub struct Runtime {
    pub(super) layers: Layers,
    pub(super) trees: Trees,
    pub(super) view: View,
    search: Option<Search>,
    settings: Option<Notifications>,
    folders_to_start_in: Option<Vec<String>>,
    pub(super) palette: PaletteOfTheWindow,
    pub(super) person: PersonAtTheWindow,
    saved: Saved,
    pub(super) commands: Commands,
    pub(super) effects: Vec<Effect>,
    language: Language,
    shipped: Shipped,
    files_in_force: Vec<(String, Vec<u8>)>,
    broken: Broken,
    drawing: Option<Drawing>,
    attempts: VecDeque<Attempt>,
    candidate: Option<(Box<Candidate>, bool)>,
    settled: Option<Settled>,
    failure_at_the_start: FailureAtTheStart,
    is_the_default_chosen: bool,
    are_the_parts_out_of_date: bool,
    turns: Turns,
    is_inside_an_evaluation: bool,
}

fn sentence_on_what_is_in_force(origin: Origin, files: &[(String, Vec<u8>)]) -> String {
    let configuration = match origin {
        Origin::User => "the configuration of the user",
        Origin::Copy => "the copy of the last configuration that worked",
        Origin::Default => return "the default configuration is in force".to_owned(),
    };
    let files: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    format!(
        "{configuration} is in force, read from {}",
        files.join(", ")
    )
}

impl Runtime {
    #[must_use]
    pub fn of((language, shipped): (Language, Shipped), view: View, start: Start) -> Self {
        let layers = Layers {
            claude: shipped.claude.clone(),
            ..Layers::default()
        };
        let of_the_start = |origin: Origin, read: Option<ReadFiles>| Attempt {
            origin,
            read,
            is_of_the_start: true,
        };
        let default = of_the_start(Origin::Default, None);
        let (attempts, is_the_default_chosen) = match start {
            Start::WithTheDefault => ([default].into(), true),
            Start::With { user: None, .. } => ([default].into(), false),
            Start::With {
                user: Some(user),
                copy,
            } => {
                let user = of_the_start(Origin::User, Some(user));
                let copy = copy.map(|copy| of_the_start(Origin::Copy, Some(copy)));
                (
                    [user].into_iter().chain(copy).chain([default]).collect(),
                    false,
                )
            }
        };
        Self {
            layers,
            trees: Trees::default(),
            view,
            search: None,
            settings: None,
            folders_to_start_in: None,
            palette: PaletteOfTheWindow::default(),
            person: PersonAtTheWindow::default(),
            saved: Saved::default(),
            commands: Commands::default(),
            effects: Vec::new(),
            language,
            shipped,
            files_in_force: Vec::new(),
            broken: Broken::default(),
            drawing: None,
            attempts,
            candidate: None,
            settled: None,
            failure_at_the_start: FailureAtTheStart::default(),
            is_the_default_chosen,
            are_the_parts_out_of_date: false,
            turns: Turns::CommandsFirst,
            is_inside_an_evaluation: false,
        }
    }

    #[must_use]
    pub fn did_the_files_fail_at_the_start(&self) -> bool {
        self.failure_at_the_start.has_happened
    }

    #[must_use]
    pub fn language(&self) -> &Language {
        &self.language
    }

    #[must_use]
    pub fn layers(&self) -> &Layers {
        &self.layers
    }

    #[must_use]
    pub fn trees(&self) -> &Trees {
        &self.trees
    }

    #[must_use]
    pub fn view(&self) -> &View {
        &self.view
    }

    #[must_use]
    pub fn is_the_default_chosen(&self) -> bool {
        self.is_the_default_chosen
    }

    #[must_use]
    pub fn question(&self) -> Option<OpenQuestion> {
        self.commands.question()
    }

    pub fn effects(&mut self) -> Vec<Effect> {
        mem::take(&mut self.effects)
    }

    pub fn set_the_view(&mut self, view: View) {
        self.are_the_parts_out_of_date |= view.data() != self.view.data();
        self.commands
            .keep_the_questions_about(|tab| view.tab(tab).is_some());
        self.view = view;
    }

    pub fn set_the_search(&mut self, search: Option<Search>) {
        if search.is_none() {
            self.trees.find_bar = None;
        }
        self.are_the_parts_out_of_date |= search.is_some() && search != self.search;
        self.search = search;
    }

    pub fn set_the_settings(&mut self, settings: Option<Notifications>) {
        if settings.is_none() {
            self.trees.settings = None;
        }
        self.are_the_parts_out_of_date |= settings.is_some() && settings != self.settings;
        self.settings = settings;
    }

    pub fn set_the_folders_to_start_in(&mut self, folders: Option<Vec<String>>) {
        if folders.is_none() {
            self.trees.first_start = None;
        }
        self.are_the_parts_out_of_date |= folders.is_some() && folders != self.folders_to_start_in;
        self.folders_to_start_in = folders;
    }

    pub fn set_the_command_palette(&mut self, palette: PaletteOfTheWindow) {
        if palette.open().is_none() {
            self.trees.command_palette = None;
        }
        self.are_the_parts_out_of_date |=
            palette.open().is_some() && palette.open() != self.palette.open();
        self.palette = palette;
    }

    fn settings(&self) -> Option<Settings> {
        let notifications = self.settings?;
        Some(Settings {
            options_are_set: if self.is_the_default_chosen {
                OptionsAreSet::ByTheDefaultConfiguration
            } else {
                OptionsAreSet::AsTheFilesSay
            },
            size_of_the_text: Some(self.view.font_size),
            refuses_the_notifications: notifications == Notifications::AreRefused,
        })
    }

    pub(super) fn an_option_was_saved(&mut self, option: &str) {
        self.saved.an_option = true;
        self.saved.a_size |= option == FONT_SIZE;
        self.effects.push(Effect::ReadTheConfigurationAgain);
    }

    fn has_a_saved_option_to_try(&self) -> bool {
        self.saved.an_option && self.commands.running.is_none()
    }

    pub fn window_changed_the_computer(&mut self, view: View) {
        for command in self.commands.end_all() {
            let sentence = sentences::stopped_by_another_computer(&command);
            self.log(format!(
                "the window changed to another computer, and the command {command} ended"
            ));
            self.tell(Notice::Happened(sentence));
        }
        self.set_the_view(view);
    }

    pub fn take_the_files(&mut self, user: Option<ReadFiles>) {
        if self.is_the_default_chosen {
            return;
        }
        let origin = if user.is_some() {
            Origin::User
        } else {
            Origin::Default
        };
        self.try_only((origin, user));
    }

    fn try_only(&mut self, (origin, read): (Origin, Option<ReadFiles>)) {
        self.attempts.retain(|attempt| attempt.is_of_the_start);
        if self
            .candidate
            .as_ref()
            .is_some_and(|(_, is_of_the_start)| !is_of_the_start)
        {
            self.candidate = None;
        }
        if self.commands.running.is_some() {
            self.settled = None;
        }
        self.attempts.push_back(Attempt {
            origin,
            read,
            is_of_the_start: false,
        });
    }

    pub fn choose_the_default(&mut self, is_chosen: bool) {
        if is_chosen == self.is_the_default_chosen {
            return;
        }
        self.is_the_default_chosen = is_chosen;
        self.are_the_parts_out_of_date |= self.settings.is_some();
        if is_chosen {
            self.attempts.clear();
            self.candidate = None;
            self.settled = None;
            self.failure_at_the_start.untold = None;
            self.try_only((Origin::Default, None));
        } else {
            self.effects.push(Effect::ReadTheConfigurationAgain);
        }
    }

    #[must_use]
    pub fn order_of(&self, key: &Key) -> Option<Order> {
        self.layers.order_of(Combination::pressed(key)?).cloned()
    }

    #[must_use]
    pub fn is_from_every_app(&self, key: &Key) -> bool {
        Combination::pressed(key)
            .and_then(|key| self.layers.binding(key)?.from_every_app())
            .is_some()
    }

    #[must_use]
    pub fn binds(&self, key: &Key) -> bool {
        Combination::pressed(key).is_some_and(|key| self.layers.order_of(key).is_some())
    }

    pub fn run(&mut self, order: Order) {
        self.run_what_came_from(CameFrom::Elsewhere, order);
    }

    pub fn run_a_click(&mut self, order: Order) {
        self.run_what_came_from(CameFrom::AClick, order);
    }

    pub fn run_for_the_menu_bar(&mut self, order: Order) {
        self.run_what_came_from(CameFrom::TheMenuBar, order);
    }

    fn run_what_came_from(&mut self, came_from: CameFrom, order: Order) {
        let closed_the_palette = self.palette.open().is_some();
        self.want(Wanted::Command(Given {
            order,
            came_from,
            closed_the_palette,
        }));
    }

    pub fn run_an_expression(&mut self, expression: Expression) -> bool {
        self.want(Wanted::Expression(expression))
    }

    fn want(&mut self, wanted: Wanted) -> bool {
        let is_room_left = self.commands.add(wanted);
        if !is_room_left {
            self.tell(Notice::Happened(sentences::TOO_MANY_WAIT.to_owned()));
        }
        is_room_left
    }

    pub fn a_frame_is_due(&mut self) {
        if self.are_the_parts_out_of_date && self.drawing.is_none() {
            self.are_the_parts_out_of_date = false;
            let beside = Beside {
                search: self.search.clone(),
                settings: self.settings(),
                folders_to_start_in: self.folders_to_start_in.clone(),
                command_palette: self.palette.open().cloned(),
            };
            let shown = (self.view.clone(), beside);
            self.drawing = Some(Drawing::for_a_frame(shown, self.broken.clone()));
        }
    }

    #[must_use]
    pub fn wants_a_frame(&self) -> bool {
        self.are_the_parts_out_of_date
    }

    #[must_use]
    pub fn draws(&self) -> bool {
        self.drawing.is_some()
    }

    fn has_files_to_try(&self) -> bool {
        self.candidate.is_some() || !self.attempts.is_empty()
    }

    pub(super) fn has_settled_files(&self) -> bool {
        self.settled.is_some()
    }

    fn can_change_the_configuration(&self) -> bool {
        self.has_settled_files() && self.commands.running.is_none()
    }

    #[must_use]
    pub fn has_work(&self) -> bool {
        self.draws()
            || self.can_change_the_configuration()
            || self.has_files_to_try()
            || self.commands.can_go_on()
    }

    #[must_use]
    pub fn is_inside_an_evaluation(&self) -> bool {
        self.is_inside_an_evaluation
    }

    #[must_use]
    pub fn next_change(&self) -> Option<Instant> {
        self.commands.running.as_ref()?.longest_wait_ends_at()
    }

    pub fn advance(&mut self, now: Instant) {
        self.is_inside_an_evaluation = false;
        if let Some(running) = &mut self.commands.running {
            running.stop_a_wait_that_is_too_long(now);
        }
        if self.commands.running.is_none()
            && let Some(settled) = self.settled.take()
        {
            self.come_into_force(settled);
        } else if self.draws() {
            self.advance_the_drawing();
        } else if self.has_files_to_try()
            && (self.turns == Turns::FilesFirst
                || !self.commands.can_go_on()
                || self.has_a_saved_option_to_try())
        {
            self.turns = Turns::CommandsFirst;
            self.advance_the_files();
        } else {
            self.turns = Turns::FilesFirst;
            self.advance_a_command(now);
        }
    }

    pub(super) fn log(&mut self, text: String) {
        self.effects.push(Effect::Log(text));
    }

    fn tell(&mut self, notice: Notice) {
        self.effects.push(Effect::Tell(notice));
    }

    pub(super) fn log_what_was_said(&mut self, said: Vec<Said>) {
        for Said { text, place } in said {
            self.log(format!("{place}: log-message: {text}"));
        }
    }

    fn advance_the_drawing(&mut self) {
        let Some(mut drawing) = self.drawing.take() else {
            return;
        };
        let mut said = Vec::new();
        let is_done = drawing.advance((&mut self.layers, STEPS_OF_A_SLICE), &mut said);
        self.log_what_was_said(said);
        if !is_done {
            self.is_inside_an_evaluation = drawing.is_inside_a_part();
            self.drawing = Some(drawing);
            return;
        }
        self.show(drawing.trees);
        self.broken = drawing.broken;
        self.tell_of_the_parts(drawing.faults);
    }

    fn show(&mut self, trees: Trees) {
        self.trees = Trees {
            find_bar: trees.find_bar.filter(|_| self.search.is_some()),
            settings: trees.settings.filter(|_| self.settings.is_some()),
            first_start: trees
                .first_start
                .filter(|_| self.folders_to_start_in.is_some()),
            command_palette: trees
                .command_palette
                .filter(|_| self.palette.open().is_some()),
            ..trees
        };
    }

    fn tell_of_the_parts(&mut self, faults: Vec<Fault>) {
        for Fault { layer, failure } in faults {
            let failed = match layer {
                LayerName::User => Failed::PartOfTheUser,
                LayerName::Default => Failed::PartOfTheDefault,
            };
            self.log(failure.to_string());
            let text = failed.because_of(&failure);
            self.tell(Notice::Lasts(LastingNotice::PartFailed, text));
        }
    }

    fn advance_the_files(&mut self) {
        let (candidate, is_of_the_start) = if let Some(candidate) = self.candidate.take() {
            candidate
        } else {
            let Some(attempt) = self.attempts.pop_front() else {
                return;
            };
            let is_of_the_start = attempt.is_of_the_start;
            let source = (attempt.origin, attempt.read);
            match Candidate::of(source, &self.language, &self.shipped) {
                Ok(candidate) => (Box::new(candidate), is_of_the_start),
                Err(failures) => {
                    self.note_what_failed(failures, is_of_the_start);
                    return;
                }
            }
        };
        let mut said = Vec::new();
        let around = (STEPS_OF_A_SLICE, &self.view, &self.layers.values);
        let step = candidate.advance(around, &mut said);
        self.log_what_was_said(said);
        match step {
            CandidateStep::GoesOn(candidate) => {
                self.is_inside_an_evaluation = candidate.is_inside_an_evaluation();
                self.candidate = Some((candidate, is_of_the_start));
            }
            CandidateStep::Settled(settled) => {
                self.attempts.retain(|attempt| !attempt.is_of_the_start);
                self.settled = Some(settled);
            }
            CandidateStep::Failed(failures) => self.note_what_failed(failures, is_of_the_start),
        }
    }

    fn note_what_failed(&mut self, failures: Vec<Failure>, is_of_the_start: bool) {
        for failure in &failures {
            self.log(failure.to_string());
        }
        self.saved.an_option = false;
        let first = failures.into_iter().next();
        if !is_of_the_start {
            if let Some(failure) = first {
                self.tell_of_the_configuration(Failed::AtAReload, &failure);
            }
            return;
        }
        let untold = self.failure_at_the_start.untold.take().or(first);
        self.failure_at_the_start = FailureAtTheStart {
            has_happened: true,
            untold,
        };
        let is_another_to_try = self.attempts.iter().any(|attempt| attempt.is_of_the_start);
        if !is_another_to_try && let Some(failure) = self.failure_at_the_start.untold.take() {
            self.tell_of_the_configuration(Failed::AtTheStartWithTheDefault, &failure);
        }
    }

    fn tell_of_the_configuration(&mut self, failed: Failed, failure: &Failure) {
        let text = failed.because_of(failure);
        self.tell(Notice::Lasts(LastingNotice::ConfigurationFailed, text));
    }

    fn tell_of_the_lines_left_out(&mut self) {
        let lines = &self.layers.lines;
        let count = lines.left_out().count();
        let Some(first) = lines.left_out().next() else {
            return;
        };
        let text = sentences::of_the_lines_left_out(count, first);
        let listed = lines.left_out().take(MOST_LISTED);
        let listed: Vec<String> = listed
            .map(|left_out| left_out.failure.to_string())
            .chain(told_of_those_not_listed(count))
            .collect();
        self.tell(Notice::Lasts(LastingNotice::LinesLeftOut, text));
        for line in listed {
            self.log(line);
        }
    }

    fn come_into_force(&mut self, settled: Settled) {
        let Settled {
            origin,
            held,
            mut layers,
            drawing,
        } = settled;
        let values_of_the_trial = layers.values.clone();
        layers.values.keep_what_was_set_in(&self.layers.values);
        self.are_the_parts_out_of_date = layers.values != values_of_the_trial
            || drawing.view.data() != self.view.data()
            || self.search.is_some() && self.search != drawing.beside.search
            || self.folders_to_start_in.is_some()
                && self.folders_to_start_in != drawing.beside.folders_to_start_in
            || self.palette.open().is_some()
                && self.palette.open() != drawing.beside.command_palette.as_ref()
            || self.settings.is_some();
        self.layers = *layers;
        self.files_in_force.clone_from(&held);
        self.show(drawing.trees);
        self.broken = drawing.broken;
        self.drawing = None;
        self.tell(Notice::Ended(LastingNotice::ConfigurationFailed));
        self.tell(Notice::Ended(LastingNotice::PartFailed));
        self.tell(Notice::Ended(LastingNotice::LinesLeftOut));
        self.log(sentence_on_what_is_in_force(origin, &held));
        self.tell_of_the_lines_left_out();
        if let Some(failure) = self.failure_at_the_start.untold.take() {
            let failed = match origin {
                Origin::User | Origin::Copy => Failed::AtTheStartWithTheCopy,
                Origin::Default => Failed::AtTheStartWithTheDefault,
            };
            self.tell_of_the_configuration(failed, &failure);
        }
        self.tell_of_the_parts(drawing.faults);
        self.effects.push(Effect::CameIntoForce {
            origin,
            files: held,
        });
        self.saved.an_option = false;
        if origin == Origin::User && self.saved.a_size {
            self.saved.a_size = false;
            self.effects.push(Effect::Do(Act::GoBackToTheDescribedSize));
        }
    }

    fn running_or_next(&mut self) -> Option<Running> {
        if self.commands.running.is_some() {
            return self.commands.running.take();
        }
        if let Some(being_read) = self.commands.being_read.take() {
            let step = being_read.advance(STEPS_OF_A_SLICE, &self.language);
            return self.go_on_with_the_reading(step);
        }
        match self.commands.take_the_next()? {
            Wanted::Command(given) => self.running_command(given),
            Wanted::Expression(expression) => {
                let around = (&self.language, &self.shipped.claude);
                let step = ExpressionBeingRead::of(expression, &self.files_in_force, around);
                self.go_on_with_the_reading(step)
            }
        }
    }

    fn go_on_with_the_reading(&mut self, step: StepOfReading) -> Option<Running> {
        match step {
            StepOfReading::GoesOn(being_read) => {
                self.is_inside_an_evaluation = being_read.has_begun();
                self.commands.being_read = Some(being_read);
                None
            }
            StepOfReading::Read(read) => Some(Running::of_an_expression(*read)),
            StepOfReading::Ended(expression, not_run) => {
                self.answer_with_an_error(&expression, &not_run);
                None
            }
        }
    }

    fn running_command(&mut self, given: Given) -> Option<Running> {
        let command = given.order.command.clone();
        let running = Running::of(given, &self.layers);
        if running.is_none() {
            self.log(format!(
                "the command {command} waited and is gone after a reload"
            ));
            self.tell(Notice::Happened(sentences::GONE_AFTER_A_RELOAD.to_owned()));
        }
        running
    }

    fn advance_a_command(&mut self, now: Instant) {
        let Some(mut running) = self.running_or_next() else {
            return;
        };
        let end = running.evaluation.spent().steps + STEPS_OF_A_SLICE;
        while !running.waits() {
            let left = end.saturating_sub(running.evaluation.spent().steps);
            if left == 0 {
                break;
            }
            match running.advance(&mut self.layers, left) {
                None => return,
                Some(Turn::Paused) => break,
                Some(Turn::Asked(call)) => self.operate(&mut running, (&call, now)),
                Some(Turn::Ended(result)) => {
                    self.end_what_ran(&running, result);
                    return;
                }
            }
        }
        self.is_inside_an_evaluation = !running.waits();
        self.commands.running = Some(running);
    }

    fn end_what_ran(&mut self, running: &Running, result: Result<Data, Failure>) {
        match &running.runs_in {
            RunsIn::ALayer(_) => self.end_a_command(running, result),
            RunsIn::TheConfigurationOf(read) => self.end_an_expression(read, (running, result)),
        }
        if running.reads_the_files_after_it && !self.is_the_default_chosen {
            self.effects.push(Effect::ReadTheConfigurationAgain);
            self.effects.push(Effect::LetTheOtherWindowReadIt);
        }
    }

    fn end_an_expression(
        &mut self,
        read: &ReadExpression,
        (running, result): (&Running, Result<Data, Failure>),
    ) {
        match result {
            Ok(data) => {
                let notice = running.notice_of(&data);
                let answer = AnswerInThePalette::of_the_result(&data, notice.as_ref());
                self.answer(&read.expression, (answer, notice));
            }
            Err(failure) => {
                let not_run = NotRun::of(failure, (&read.form, &self.language));
                self.answer_with_an_error(&read.expression, &not_run);
            }
        }
    }

    fn answer_with_an_error(&mut self, expression: &Expression, not_run: &NotRun) {
        let failure = not_run.failure();
        self.log(failure.to_string());
        let notice = Notice::Happened(Failed::Command.because_of(failure));
        self.answer(expression, (not_run.answer(), Some(notice)));
    }

    fn answer(
        &mut self,
        expression: &Expression,
        (answer, notice_elsewhere): (AnswerInThePalette, Option<Notice>),
    ) {
        let ended = EndedExpression {
            number: expression.number,
            answer,
            notice_elsewhere,
        };
        self.effects
            .push(Effect::TheExpressionEnded(Box::new(ended)));
    }

    fn end_a_command(&mut self, running: &Running, result: Result<Data, Failure>) {
        match result {
            Ok(data) => {
                let was_for_the_main_window =
                    self.view.is_the_quick_terminal && running.needed_the_main_window();
                let notice = if was_for_the_main_window {
                    let text = sentences::NOT_IN_THE_QUICK_TERMINAL.to_owned();
                    Some(Notice::Happened(text))
                } else {
                    running.notice_of(&data)
                };
                if let Some(notice) = notice {
                    self.tell(notice);
                }
            }
            Err(failure) => {
                let (line, text) = running.moment.map_or_else(
                    || (failure.to_string(), Failed::Command.because_of(&failure)),
                    |MomentOfATab { moment, .. }| {
                        let line = format!("{}: {failure}", moment.word());
                        (line, sentences::on_a_failed_function(moment, &failure))
                    },
                );
                self.log(line);
                self.tell(Notice::Happened(text));
            }
        }
    }

    pub fn take_the_answer(
        &mut self,
        (question, outcome): (QuestionNumber, Outcome),
        now: Instant,
    ) {
        let Some(mut running) = self.commands.running.take() else {
            return;
        };
        if let Some(waiting) = running.take_what_was_awaited(question, now) {
            self.reply_with_the_outcome(&mut running, (waiting, outcome));
        }
        self.commands.running = Some(running);
    }

    pub fn take_the_answer_of_the_folder(
        &mut self,
        (question, done): (QuestionNumber, Result<(), NotKept>),
        now: Instant,
    ) {
        let Some(mut running) = self.commands.running.take() else {
            return;
        };
        if let Some(waiting) = running.take_what_was_awaited(question, now) {
            self.go_on_with_the_folder(&mut running, ((waiting, done), now));
        }
        self.commands.running = Some(running);
    }

    pub fn no_answer_comes_to(&mut self, question: QuestionNumber, now: Instant) {
        let Some(mut running) = self.commands.running.take() else {
            return;
        };
        if let Some(waiting) = running.take_what_was_awaited(question, now) {
            self.reply_that_no_answer_comes(&mut running, &waiting);
        }
        self.commands.running = Some(running);
    }

    pub fn answer_the_question(&mut self, is_confirmed: bool) {
        let Some(OpenQuestion { tab, .. }) = self.commands.close_the_question() else {
            return;
        };
        if is_confirmed {
            let question = self.commands.next_question();
            self.effects.push(Effect::Ask {
                question,
                request: TabRequest::Close {
                    tab,
                    is_confirmed: true,
                },
            });
        }
    }

    pub(super) fn select_the_tab(&mut self, tab: TabNumber) {
        if self.view.selected != Some(tab) {
            self.view.selected = Some(tab);
            self.are_the_parts_out_of_date = true;
        }
    }

    pub(super) fn act_for(&mut self, running: &Running, act: Act) {
        self.effects.push(match running.moment {
            Some(_) => Effect::DoInAMoment(act),
            None => Effect::Do(act),
        });
    }

    pub(super) fn note_a_change(&mut self) {
        self.are_the_parts_out_of_date = true;
    }

    pub(super) fn ask_before_closing(&mut self, tab: TabNumber, refusal: &Refusal) {
        if let Refusal::NeedsConfirmation(stops) = refusal {
            self.commands.ask(OpenQuestion { tab, stops: *stops });
        }
    }
}
