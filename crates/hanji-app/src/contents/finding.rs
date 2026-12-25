use hanji_protocol::numbers::RequestNumber;
use hanji_protocol::screen::History;

use crate::contents::search::{Matches, Search};
use crate::contents::sought::Sought;
use crate::contents::text::Span;
use crate::contents::{Contents, NumberedRows, WantedRows};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Older,
    Newer,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FindStep {
    Rests,
    Reads(WantedRows),
    Waits,
    Found,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Count {
    pub matches: usize,
    pub place: Option<usize>,
    pub has_more: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Marks {
    pub in_view: Vec<Span>,
    pub current: Option<Span>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Place {
    rows: NumberedRows,
    span: Span,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Goal {
    TheNewest,
    From(Option<Place>, Step),
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Look {
    goal: Goal,
    further: Vec<Step>,
    search: Option<Search>,
}

impl Look {
    fn towards(goal: Goal) -> Self {
        Self {
            goal,
            further: Vec::new(),
            search: None,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Found {
    matches: Matches,
    current: usize,
}

impl Found {
    fn of(matches: Matches, look: &Look) -> Self {
        let current = match look.goal {
            Goal::TheNewest => 0,
            Goal::From(place, step) => place.map_or(0, |place| matches.after(place, step)),
        };
        let current = look
            .further
            .iter()
            .fold(current, |current, step| matches.beside(current, *step));
        Self { matches, current }
    }

    fn span(&self) -> Option<Span> {
        self.matches.newest_first.get(self.current).copied()
    }
}

impl Matches {
    fn beside(&self, place: usize, step: Step) -> usize {
        let last = self.newest_first.len().saturating_sub(1);
        match step {
            Step::Older if place >= last => 0,
            Step::Older => place + 1,
            Step::Newer => place.checked_sub(1).unwrap_or(last),
        }
    }

    fn after(&self, place: Place, step: Step) -> usize {
        if place.rows != self.rows {
            return 0;
        }
        let span = place.span;
        let held = self.newest_first.iter().position(|found| *found == span);
        let is_older_than_the_counted = self.has_more
            && self
                .newest_first
                .last()
                .is_some_and(|oldest| span.end <= oldest.start);
        match (held, step) {
            (Some(held), step) => self.beside(held, step),
            (None, Step::Newer) if is_older_than_the_counted => {
                self.newest_first.len().saturating_sub(1)
            }
            (None, Step::Older | Step::Newer) => 0,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Finding {
    text: String,
    sought: Option<Sought>,
    look: Option<Look>,
    found: Option<Found>,
    left_at: Option<Place>,
}

impl Finding {
    pub fn look_for(&mut self, text: &str) -> bool {
        if text == self.text {
            return false;
        }
        let sought = Sought::of(text);
        *self = Self {
            text: text.to_owned(),
            look: sought.as_ref().map(|_| Look::towards(Goal::TheNewest)),
            sought,
            ..Self::default()
        };
        true
    }

    pub fn step(&mut self, step: Step) {
        if self.sought.is_none() {
            return;
        }
        match &mut self.look {
            Some(look) => look.further.push(step),
            None => self.look = Some(Look::towards(Goal::From(self.place(), step))),
        }
    }

    fn place(&self) -> Option<Place> {
        let Some(found) = &self.found else {
            return self.left_at;
        };
        Some(Place {
            rows: found.matches.rows,
            span: found.span()?,
        })
    }

    pub fn next_step(&mut self, contents: &Contents) -> FindStep {
        let (Some(sought), Some(look)) = (&self.sought, &mut self.look) else {
            return FindStep::Rests;
        };
        let is_still_counted = self.found.as_ref().is_some_and(|found| {
            contents.since() == Some(found.matches.as_of)
                && contents.numbered_as() == Some(found.matches.rows)
        });
        if is_still_counted {
            let matches = self.found.take().map(|found| found.matches);
            self.found = matches.map(|matches| Found::of(matches, look));
            self.look = None;
            return FindStep::Found;
        }
        let search = look.search.take_if(|search| search.is_of(contents));
        let Some(search) = search.or_else(|| Search::begin(sought.clone(), contents)) else {
            return FindStep::Waits;
        };
        if search.is_over() {
            self.found = Some(Found::of(search.into_matches(), look));
            self.look = None;
            return FindStep::Found;
        }
        let wanted = search.wanted_rows();
        look.search = Some(search);
        wanted.map_or(FindStep::Waits, FindStep::Reads)
    }

    fn search(&self) -> Option<&Search> {
        self.look.as_ref()?.search.as_ref()
    }

    fn search_mut(&mut self) -> Option<&mut Search> {
        self.look.as_mut()?.search.as_mut()
    }

    #[must_use]
    pub fn waits_for(&self, request: RequestNumber) -> bool {
        self.search()
            .is_some_and(|search| search.waits_for(request))
    }

    #[must_use]
    pub fn count_of_rows(&self) -> usize {
        self.search().map_or(0, Search::count_of_rows)
    }

    pub fn note_that_it_asked(&mut self, request: RequestNumber) {
        if let Some(search) = self.search_mut() {
            search.note_that_it_asked(request);
        }
    }

    pub fn take(&mut self, history: &History) -> bool {
        let is_its_own = self.waits_for(history.request);
        if is_its_own && let Some(search) = self.search_mut() {
            search.take(history);
        }
        is_its_own
    }

    pub fn keep_what_is_sent_later(&mut self, is_sent_later: impl Fn(RequestNumber) -> bool) {
        if let Some(search) = self.search_mut() {
            search.keep_what_is_sent_later(is_sent_later);
        }
    }

    pub fn give_up(&mut self) {
        self.left_at = self.look.take().and_then(|look| match look.goal {
            Goal::TheNewest => None,
            Goal::From(place, _) => place,
        });
        self.found = None;
    }

    #[must_use]
    pub fn count(&self) -> Option<Count> {
        let found = self.found.as_ref()?;
        Some(Count {
            matches: found.matches.newest_first.len(),
            place: found.span().map(|_| found.current + 1),
            has_more: found.matches.has_more,
        })
    }

    #[must_use]
    pub fn current(&self) -> Option<Span> {
        self.found.as_ref()?.span()
    }

    #[must_use]
    pub fn marks_in(&self, contents: &Contents) -> Marks {
        let (Some(sought), Some(found)) = (&self.sought, &self.found) else {
            return Marks::default();
        };
        if contents.numbered_as() != Some(found.matches.rows) {
            return Marks::default();
        }
        let rows = contents.rows_in_view();
        let newest_first = &found.matches.newest_first;
        let below = newest_first.partition_point(|span| span.start.row >= rows.end);
        let in_view: Vec<Span> = newest_first
            .iter()
            .skip(below)
            .take_while(|span| span.end.row >= rows.start)
            .filter(|span| sought.stands_at(**span, contents))
            .copied()
            .collect();
        Marks {
            current: found.span().filter(|span| in_view.contains(span)),
            in_view,
        }
    }
}
