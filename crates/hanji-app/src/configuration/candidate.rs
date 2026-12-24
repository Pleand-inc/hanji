use hanji_lisp::{Failure, Language, Loading};

use crate::configuration::drawing::Drawing;
use crate::configuration::layers::{Layer, Layers};
use crate::configuration::loading::{LoadingLayer, LoadingStep, ReadFiles, Said};
use crate::configuration::request::Origin;
use crate::configuration::shipped::{ClaudeCommands, Shipped};
use crate::configuration::values::Values;
use crate::configuration::view::View;

#[derive(Debug)]
struct Source {
    origin: Origin,
    held: Vec<(String, Vec<u8>)>,
    user: Option<Box<Loading>>,
    claude: ClaudeCommands,
}

#[derive(Debug)]
enum Stage {
    LoadsTheDefault(Box<LoadingLayer>),
    LoadsTheUser {
        default: Box<Layer>,
        user: Box<LoadingLayer>,
    },
    Draws {
        layers: Box<Layers>,
        drawing: Box<Drawing>,
    },
}

#[derive(Debug)]
pub struct Candidate {
    source: Source,
    stage: Stage,
}

#[derive(Debug)]
pub struct Settled {
    pub origin: Origin,
    pub held: Vec<(String, Vec<u8>)>,
    pub layers: Box<Layers>,
    pub drawing: Box<Drawing>,
}

#[derive(Debug)]
pub enum CandidateStep {
    GoesOn(Box<Candidate>),
    Settled(Settled),
    Failed(Vec<Failure>),
}

impl Source {
    fn drawn(
        &self,
        layers: (Layer, Option<Layer>),
        (view, values): (&View, &Values),
    ) -> Result<Stage, Vec<Failure>> {
        let mut layers =
            Layers::of(layers, self.claude.clone()).map_err(|failure| vec![*failure])?;
        layers.values.keep_what_was_set_in(values);
        Ok(Stage::Draws {
            layers: Box::new(layers),
            drawing: Box::new(Drawing::on_trial(view.clone())),
        })
    }
}

impl Candidate {
    pub fn of(
        (origin, read): (Origin, Option<ReadFiles>),
        language: &Language,
        shipped: &Shipped,
    ) -> Result<Self, Vec<Failure>> {
        let (held, user) = match read {
            Some(read) => (read.held, Some(read.loading?)),
            None => (Vec::new(), None),
        };
        let claude = shipped.claude.clone();
        let default = ReadFiles::of_the_default(language, shipped).loading?;
        Ok(Self {
            stage: Stage::LoadsTheDefault(Box::new(LoadingLayer::of(default, claude.clone()))),
            source: Source {
                origin,
                held,
                user,
                claude,
            },
        })
    }

    #[must_use]
    pub fn is_inside_an_evaluation(&self) -> bool {
        match &self.stage {
            Stage::LoadsTheDefault(default) => default.has_begun(),
            Stage::LoadsTheUser { user, .. } => user.has_begun(),
            Stage::Draws { drawing, .. } => drawing.is_inside_a_part(),
        }
    }

    #[must_use]
    pub fn advance(
        self,
        (steps, view, values): (usize, &View, &Values),
        said: &mut Vec<Said>,
    ) -> CandidateStep {
        let Self { mut source, stage } = self;
        let around = (view, values);
        let next = match stage {
            Stage::LoadsTheDefault(default) => match default.advance(steps, said) {
                LoadingStep::GoesOn(default) => Ok(Stage::LoadsTheDefault(default)),
                LoadingStep::Failed(failure) => Err(vec![failure]),
                LoadingStep::Loaded(default) => match source.user.take() {
                    Some(user) => Ok(Stage::LoadsTheUser {
                        default,
                        user: Box::new(LoadingLayer::of(user, source.claude.clone())),
                    }),
                    None => source.drawn((*default, None), around),
                },
            },
            Stage::LoadsTheUser { default, user } => match user.advance(steps, said) {
                LoadingStep::GoesOn(user) => Ok(Stage::LoadsTheUser { default, user }),
                LoadingStep::Failed(failure) => Err(vec![failure]),
                LoadingStep::Loaded(user) => source.drawn((*default, Some(*user)), around),
            },
            Stage::Draws {
                mut layers,
                mut drawing,
            } => {
                if !drawing.advance((&mut layers, steps), said) {
                    Ok(Stage::Draws { layers, drawing })
                } else if layers.user.is_some() && !drawing.faults.is_empty() {
                    let faults = drawing.faults.into_iter();
                    Err(faults.map(|fault| fault.failure).collect())
                } else {
                    return CandidateStep::Settled(Settled {
                        origin: source.origin,
                        held: source.held,
                        layers,
                        drawing,
                    });
                }
            }
        };
        match next {
            Ok(stage) => CandidateStep::GoesOn(Box::new(Self { source, stage })),
            Err(failures) => CandidateStep::Failed(failures),
        }
    }
}
