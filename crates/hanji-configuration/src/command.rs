use std::collections::VecDeque;
use std::time::{Duration, Instant};

use hanji_lisp::{Data, Evaluation, Kind, Place, Purpose, Reply, Span, Turn};
use hanji_protocol::answer::WouldStop;
use hanji_protocol::numbers::TabNumber;

use crate::complaint::Complaint;
use crate::definitions::Order;
use crate::expression::{Expression, ExpressionBeingRead, ReadExpression};
use crate::layers::Layers;
use crate::moments::{FunctionOfAMoment, MomentOfATab};
use crate::names::LayerName;
use crate::request::{CameFrom, Notice, QuestionNumber, Request, TabRequest};
use crate::sentences::QUICK_TERMINAL;
use crate::view::TerminalOfATab;

const MOST_THAT_WAIT: usize = 64;
const LONGEST_WAIT: Duration = Duration::from_secs(15);

#[derive(Clone, PartialEq, Debug)]
pub struct Waiting {
    pub question: QuestionNumber,
    pub request: Request,
    pub place: Place,
    since: Instant,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Refused {
    pub reason: String,
    pub notice: Option<Notice>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Given {
    pub order: Order,
    pub came_from: CameFrom,
    pub closed_the_palette: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Wanted {
    Command(Given),
    Expression(Expression),
}

#[derive(Debug)]
pub enum RunsIn {
    ALayer(LayerName),
    TheConfigurationOf(Box<ReadExpression>),
}

#[derive(Debug)]
pub struct Running {
    pub name: String,
    pub runs_in: RunsIn,
    pub came_from: CameFrom,
    pub moment: Option<MomentOfATab>,
    pub closed_the_palette: bool,
    pub evaluation: Evaluation,
    pub refused: Vec<Refused>,
    pub reads_the_files_after_it: bool,
    pub has_acted: bool,
    waiting: Option<Waiting>,
    waited: Duration,
}

impl Running {
    #[must_use]
    pub fn of(given: Given, layers: &Layers) -> Option<Self> {
        let Given {
            order,
            came_from,
            closed_the_palette,
        } = given;
        let (layer, defined) = match came_from {
            CameFrom::TheMenuBar => {
                let shipped = &layers.default.definitions;
                (LayerName::Default, shipped.command(&order.command)?)
            }
            CameFrom::AClick | CameFrom::Elsewhere => layers.command(&order.command)?,
        };
        let evaluation = Evaluation::of(defined.function, Purpose::Running, order.arguments);
        Some(Self {
            came_from,
            closed_the_palette,
            ..Self::starting(order.command, (RunsIn::ALayer(layer), evaluation))
        })
    }

    #[must_use]
    pub fn of_an_expression(read: ReadExpression) -> Self {
        let evaluation = Evaluation::of(read.function, Purpose::Running, Vec::new());
        Self::starting(
            read.expression.text.clone(),
            (
                RunsIn::TheConfigurationOf(Box::new(read)),
                evaluation.writing_its_value(),
            ),
        )
    }

    #[must_use]
    pub fn of_a_moment(run: FunctionOfAMoment, tab: TabNumber) -> Self {
        let FunctionOfAMoment {
            moment,
            layer,
            function,
        } = run;
        let number = Data::Integer(i64::try_from(tab.0).unwrap_or(i64::MAX));
        let evaluation = Evaluation::of(function, Purpose::Running, vec![number]);
        let word = moment.word().to_owned();
        Self {
            moment: Some(MomentOfATab { moment, tab }),
            ..Self::starting(word, (RunsIn::ALayer(layer), evaluation))
        }
    }

    fn starting(name: String, (runs_in, evaluation): (RunsIn, Evaluation)) -> Self {
        Self {
            name,
            runs_in,
            came_from: CameFrom::Elsewhere,
            moment: None,
            closed_the_palette: false,
            evaluation,
            refused: Vec::new(),
            reads_the_files_after_it: false,
            has_acted: false,
            waiting: None,
            waited: Duration::ZERO,
        }
    }

    pub fn advance(&mut self, layers: &mut Layers, steps: usize) -> Option<Turn> {
        match &mut self.runs_in {
            RunsIn::ALayer(layer) => layers.advance((*layer, &mut self.evaluation), steps),
            RunsIn::TheConfigurationOf(read) => {
                let configuration = &mut read.layer.configuration;
                Some(self.evaluation.advance(configuration, steps))
            }
        }
    }

    #[must_use]
    pub fn place_of(&self, layers: &Layers, span: Span) -> Place {
        match &self.runs_in {
            RunsIn::ALayer(layer) => {
                let layer = layers.layer(*layer).unwrap_or(&layers.default);
                layer.configuration.place_of(span)
            }
            RunsIn::TheConfigurationOf(read) => read.place_of(span),
        }
    }

    #[must_use]
    pub fn waits(&self) -> bool {
        self.waiting.is_some()
    }

    #[must_use]
    pub fn waits_for(&self, question: QuestionNumber) -> bool {
        let waiting = self.waiting.as_ref();
        waiting.is_some_and(|waiting| waiting.question == question)
    }

    #[must_use]
    pub fn closes(&self, tab: TabNumber, which: TerminalOfATab) -> bool {
        let Some(Waiting {
            request: Request::OfTheHolder(request),
            ..
        }) = &self.waiting
        else {
            return false;
        };
        match request {
            TabRequest::Close { tab: closed, .. } => *closed == tab,
            TabRequest::CloseDrawer(closed) => *closed == tab && which == TerminalOfATab::Drawer,
            TabRequest::Open { .. }
            | TabRequest::Move { .. }
            | TabRequest::Name { .. }
            | TabRequest::OpenDrawer(_) => false,
        }
    }

    pub fn wait_for(
        &mut self,
        (question, request): (QuestionNumber, Request),
        (place, since): (Place, Instant),
    ) {
        self.waiting = Some(Waiting {
            question,
            request,
            place,
            since,
        });
    }

    #[must_use]
    pub fn longest_wait_ends_at(&self) -> Option<Instant> {
        let waiting = self.waiting.as_ref()?;
        Some(waiting.since + LONGEST_WAIT.saturating_sub(self.waited))
    }

    pub fn stop_a_wait_that_is_too_long(&mut self, now: Instant) {
        if self.longest_wait_ends_at().is_none_or(|end| now < end) {
            return;
        }
        self.waiting = None;
        let complaint = Complaint::new(
            Kind::LimitWaiting,
            "the holder did not answer in time, and it may still do what was asked",
        )
        .expecting("answers that take at most 15 seconds together")
        .finding("a longer wait");
        self.evaluation.reply(Reply::Fails(complaint.into()));
    }

    pub fn take_what_was_awaited(
        &mut self,
        question: QuestionNumber,
        now: Instant,
    ) -> Option<Waiting> {
        self.stop_a_wait_that_is_too_long(now);
        let waiting = self
            .waiting
            .take_if(|waiting| waiting.question == question)?;
        self.waited += now.saturating_duration_since(waiting.since);
        Some(waiting)
    }

    pub fn refuse(&mut self, reason: &str, notice: Option<Notice>) -> Reply {
        self.refused.push(Refused {
            reason: reason.to_owned(),
            notice,
        });
        Reply::Refusal(reason.to_owned())
    }

    #[must_use]
    pub fn needed_the_main_window(&self) -> bool {
        !self.has_acted
            || self
                .refused
                .iter()
                .any(|refused| refused.reason == QUICK_TERMINAL)
    }

    #[must_use]
    pub fn notice_of(&self, result: &Data) -> Option<Notice> {
        let Data::Refusal(reason) = result else {
            return None;
        };
        self.refused
            .iter()
            .rfind(|refused| refused.reason == *reason)
            .and_then(|refused| refused.notice.clone())
            .map(|notice| match self.moment {
                Some(of) => notice.of_a_function(of.moment),
                None => notice,
            })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OpenQuestion {
    pub tab: TabNumber,
    pub stops: WouldStop,
}

#[derive(Debug, Default)]
pub struct Commands {
    pub running: Option<Running>,
    pub being_read: Option<Box<ExpressionBeingRead>>,
    questions: VecDeque<OpenQuestion>,
    waiting: VecDeque<Wanted>,
    last_question: u64,
}

impl Commands {
    pub fn add(&mut self, wanted: Wanted) -> bool {
        let is_room_left = self.waiting.len() < MOST_THAT_WAIT;
        if is_room_left {
            self.waiting.push_back(wanted);
        }
        is_room_left
    }

    pub fn take_the_next(&mut self) -> Option<Wanted> {
        self.waiting.pop_front()
    }

    #[must_use]
    pub fn can_go_on(&self) -> bool {
        let has_a_next = self.being_read.is_some() || !self.waiting.is_empty();
        self.running
            .as_ref()
            .map_or(has_a_next, |running| !running.waits())
    }

    #[must_use]
    pub fn have_all_ended(&self) -> bool {
        self.running.is_none() && self.being_read.is_none() && self.waiting.is_empty()
    }

    pub fn next_question(&mut self) -> QuestionNumber {
        self.last_question += 1;
        QuestionNumber(self.last_question)
    }

    #[must_use]
    pub fn question(&self) -> Option<OpenQuestion> {
        self.questions.front().copied()
    }

    pub fn ask(&mut self, question: OpenQuestion) {
        self.questions.retain(|asked| asked.tab != question.tab);
        self.questions.push_back(question);
    }

    pub fn close_the_question(&mut self) -> Option<OpenQuestion> {
        self.questions.pop_front()
    }

    pub fn keep_the_questions_about(&mut self, is_there: impl Fn(TabNumber) -> bool) {
        self.questions.retain(|question| is_there(question.tab));
    }

    pub fn end_all(&mut self) -> Vec<String> {
        self.questions.clear();
        let running = self.running.take().map(|running| running.name);
        let being_read = self.being_read.take().map(|read| read.expression.text);
        let waiting = self.waiting.drain(..).map(|wanted| match wanted {
            Wanted::Command(given) => given.order.command,
            Wanted::Expression(expression) => expression.text,
        });
        running
            .into_iter()
            .chain(being_read)
            .chain(waiting)
            .collect()
    }
}
