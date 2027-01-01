use std::collections::VecDeque;

use hanji_lisp::Failure;

use crate::building::Building;
use crate::command_palette::CommandPalette;
use crate::folders::THE_HOME;
use crate::layers::Layers;
use crate::loading::Said;
use crate::names::{LayerName, PartName};
use crate::search::Search;
use crate::settings::Settings;
use crate::tree::{Tree, Trees};
use crate::view::View;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Broken {
    parts: Vec<(PartName, LayerName)>,
}

impl Broken {
    fn layer_for(&self, part: PartName, layers: &Layers) -> Option<LayerName> {
        [LayerName::User, LayerName::Default]
            .into_iter()
            .filter(|layer| !self.parts.contains(&(part, *layer)))
            .find(|layer| layers.part(part, *layer).is_some())
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Fault {
    pub layer: LayerName,
    pub failure: Failure,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Beside {
    pub search: Option<Search>,
    pub settings: Option<Settings>,
    pub folders_to_start_in: Option<Vec<String>>,
    pub command_palette: Option<CommandPalette>,
}

#[derive(Debug)]
pub struct Drawing {
    pub view: View,
    pub beside: Beside,
    pub trees: Trees,
    pub broken: Broken,
    pub faults: Vec<Fault>,
    is_a_trial: bool,
    left: VecDeque<PartName>,
    building: Option<(PartName, Building)>,
}

impl Drawing {
    #[must_use]
    pub fn on_trial(view: View, layers: &Layers) -> Self {
        let beside = Beside {
            search: Some(Search::default()),
            settings: Some(Settings::default()),
            folders_to_start_in: Some(vec![THE_HOME.to_owned()]),
            command_palette: Some(CommandPalette::of(layers)),
        };
        Self {
            is_a_trial: true,
            ..Self::for_a_frame((view, beside), Broken::default())
        }
    }

    #[must_use]
    pub fn for_a_frame((view, beside): (View, Beside), broken: Broken) -> Self {
        Self {
            view,
            beside,
            trees: Trees::default(),
            broken,
            faults: Vec::new(),
            is_a_trial: false,
            left: PartName::ALL.into(),
            building: None,
        }
    }

    #[must_use]
    pub fn is_inside_a_part(&self) -> bool {
        self.building.is_some()
    }

    pub fn advance(&mut self, (layers, steps): (&mut Layers, usize), said: &mut Vec<Said>) -> bool {
        let Some((part, mut building)) = self.building.take().or_else(|| self.next(layers)) else {
            return true;
        };
        match building.advance((layers, steps), said) {
            None => self.building = Some((part, building)),
            Some(Ok(tree)) => self.put(part, Some(tree)),
            Some(Err((_, failure))) => {
                let layer = building.layer;
                self.faults.push(Fault { layer, failure });
                self.broken.parts.push((part, layer));
                if self.is_a_trial && layers.user.is_some() {
                    self.left.clear();
                } else {
                    self.left.push_front(part);
                }
            }
        }
        self.building.is_none() && self.left.is_empty()
    }

    fn put(&mut self, part: PartName, tree: Option<Tree>) {
        self.trees.put(part, tree);
    }

    fn builds(&self, part: PartName) -> bool {
        match part {
            PartName::Window | PartName::TabBar | PartName::AgentList => {
                self.is_a_trial || !self.view.is_the_quick_terminal && self.trees.is_shown(part)
            }
            PartName::FindBar => self.beside.search.is_some(),
            PartName::Settings => self.beside.settings.is_some(),
            PartName::FirstStart => self.beside.folders_to_start_in.is_some(),
            PartName::CommandPalette => self.beside.command_palette.is_some(),
        }
    }

    fn next(&mut self, layers: &Layers) -> Option<(PartName, Building)> {
        while let Some(part) = self.left.pop_front() {
            if !self.builds(part) {
                continue;
            }
            let shown = (&self.view, &self.beside);
            let building = self
                .broken
                .layer_for(part, layers)
                .and_then(|layer| Building::of((part, layer), layers, shown));
            if let Some(building) = building {
                return Some((part, building));
            }
            self.put(part, None);
        }
        None
    }
}
