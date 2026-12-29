mod keeper;

use std::io;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use hanji_configuration::pipe::shape::Area;
use windows::Foundation::{Rect, TypedEventHandler};
use windows::UI::Text::Core::{
    CoreTextCompositionCompletedEventArgs, CoreTextCompositionStartedEventArgs,
    CoreTextEditContext, CoreTextLayoutRequestedEventArgs, CoreTextRange,
    CoreTextSelectionRequestedEventArgs, CoreTextSelectionUpdatingEventArgs,
    CoreTextServicesManager, CoreTextTextRequestedEventArgs, CoreTextTextUpdatingEventArgs,
};
use windows_core::{HSTRING, Ref, Result};
use winsafe::HWND;

use crate::kept_text::{Part, Typed};
use crate::said::Said;
use keeper::{Change, Question, keep_a_text_for};

pub struct TextServices {
    context: CoreTextEditContext,
    line: Line,
    changes: Receiver<()>,
    stands_at: Option<Area>,
}

#[derive(Clone)]
struct Line {
    to_the_keeper: Sender<Question>,
    to_the_desk: Sender<()>,
}

impl Line {
    fn answer_to<Answer: Send + Sync + 'static>(
        &self,
        question: impl FnOnce(Sender<Answer>) -> Question,
    ) -> Result<Answer> {
        let (answer, answered) = mpsc::channel();
        self.to_the_keeper
            .send(question(answer))
            .map_err(io::Error::other)?;
        Ok(answered.recv().map_err(io::Error::other)?)
    }

    fn tell(&self, change: Change) -> Result<()> {
        self.to_the_keeper
            .send(Question::Change(change))
            .map_err(io::Error::other)?;
        Ok(self.to_the_desk.send(()).map_err(io::Error::other)?)
    }
}

fn part_of(range: CoreTextRange) -> Part {
    let place = |place: i32| usize::try_from(place).unwrap_or_default();
    Part {
        start: place(range.StartCaretPosition),
        end: place(range.EndCaretPosition),
    }
}

fn range_of(part: Part) -> Result<CoreTextRange> {
    Ok(CoreTextRange {
        StartCaretPosition: part.start.try_into()?,
        EndCaretPosition: part.end.try_into()?,
    })
}

impl TextServices {
    pub fn over(window: HWND) -> Result<Self> {
        let (to_the_keeper, questions) = mpsc::channel();
        let (to_the_desk, changes) = mpsc::channel();
        thread::spawn(move || keep_a_text_for(&window, questions));
        let context = CoreTextServicesManager::GetForCurrentView()?.CreateEditContext()?;
        let line = Line {
            to_the_keeper,
            to_the_desk,
        };
        give_the_text(&context, &line)?;
        take_the_text(&context, &line)?;
        take_the_composition(&context, &line)?;
        Ok(Self {
            context,
            line,
            changes,
            stands_at: None,
        })
    }

    pub fn enter(&self) {
        self.context.NotifyFocusEnter().unwrap_or_else(drop);
    }

    pub fn leave(&self) {
        self.context.NotifyFocusLeave().unwrap_or_else(drop);
    }

    pub fn stand_at(&mut self, place: Area) {
        if self.stands_at != Some(place) {
            self.stands_at = Some(place);
            self.line
                .to_the_keeper
                .send(Question::StandAt(place))
                .unwrap_or_else(drop);
            self.context.NotifyLayoutChanged().unwrap_or_else(drop);
        }
    }

    pub fn take_what_was_typed(&self) -> Vec<Said> {
        if self.changes.try_iter().count() == 0 {
            return Vec::new();
        }
        self.line
            .answer_to(Question::TakeWhatWasTyped)
            .unwrap_or_default()
    }

    pub fn forget_what_is_finished(&self) -> Vec<Said> {
        self.said_at_the_end(Question::ForgetWhatIsFinished)
    }

    pub fn end_the_composition(&self) -> Vec<Said> {
        self.said_at_the_end(Question::EndTheComposition)
    }

    fn said_at_the_end(&self, question: impl FnOnce(Sender<Typed>) -> Question) -> Vec<Said> {
        let Ok(typed) = self.line.answer_to(question) else {
            return Vec::new();
        };
        if typed.forgotten > 0 {
            self.say_that_nothing_is_left_of(typed.forgotten)
                .unwrap_or_else(drop);
        }
        typed.said
    }

    fn say_that_nothing_is_left_of(&self, length: usize) -> Result<()> {
        let whole = range_of(Part {
            start: 0,
            end: length,
        })?;
        self.context
            .NotifyTextChanged(whole, 0, CoreTextRange::default())
    }
}

fn give_the_text(context: &CoreTextEditContext, line: &Line) -> Result<()> {
    let of_the_text = line.clone();
    context.TextRequested(&TypedEventHandler::new(
        move |_, arguments: Ref<CoreTextTextRequestedEventArgs>| {
            let request = arguments.ok()?.Request()?;
            let part = part_of(request.Range()?);
            let units = of_the_text.answer_to(|answer| Question::Units(part, answer))?;
            request.SetText(&HSTRING::from_wide(&units))
        },
    ))?;
    let of_the_selection = line.clone();
    context.SelectionRequested(&TypedEventHandler::new(
        move |_, arguments: Ref<CoreTextSelectionRequestedEventArgs>| {
            let selection = of_the_selection.answer_to(Question::Selection)?;
            arguments
                .ok()?
                .Request()?
                .SetSelection(range_of(selection)?)
        },
    ))?;
    let of_the_place = line.clone();
    context.LayoutRequested(&TypedEventHandler::new(
        move |_, arguments: Ref<CoreTextLayoutRequestedEventArgs>| {
            let bounds = arguments.ok()?.Request()?.LayoutBounds()?;
            let place = of_the_place.answer_to(Question::PlaceOnTheScreen)?;
            let place = Rect {
                X: place.x,
                Y: place.y,
                Width: place.width,
                Height: place.height,
            };
            bounds.SetTextBounds(place)?;
            bounds.SetControlBounds(place)
        },
    ))?;
    Ok(())
}

fn take_the_text(context: &CoreTextEditContext, line: &Line) -> Result<()> {
    let of_the_text = line.clone();
    context.TextUpdating(&TypedEventHandler::new(
        move |_, arguments: Ref<CoreTextTextUpdatingEventArgs>| {
            let update = arguments.ok()?;
            let part = part_of(update.Range()?);
            let selection = part_of(update.NewSelection()?);
            of_the_text.tell(Change::Replace(part, update.Text()?.to_vec()))?;
            of_the_text.tell(Change::Select(selection))
        },
    ))?;
    let of_the_selection = line.clone();
    context.SelectionUpdating(&TypedEventHandler::new(
        move |_, arguments: Ref<CoreTextSelectionUpdatingEventArgs>| {
            let selection = part_of(arguments.ok()?.Selection()?);
            of_the_selection.tell(Change::Select(selection))
        },
    ))?;
    Ok(())
}

fn take_the_composition(context: &CoreTextEditContext, line: &Line) -> Result<()> {
    let of_the_start = line.clone();
    context.CompositionStarted(&TypedEventHandler::new(
        move |_, _: Ref<CoreTextCompositionStartedEventArgs>| {
            of_the_start.tell(Change::BeginAComposition)
        },
    ))?;
    let of_the_end = line.clone();
    context.CompositionCompleted(&TypedEventHandler::new(
        move |_, _: Ref<CoreTextCompositionCompletedEventArgs>| {
            of_the_end.tell(Change::CompleteTheComposition)
        },
    ))?;
    Ok(())
}
