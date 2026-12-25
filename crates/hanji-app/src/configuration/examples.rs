use crate::configuration::building::Building;
use crate::configuration::declared_example::{DeclaredExample, Shows};
use crate::configuration::definitions::Defined;
use crate::configuration::drawing::Fault;
use crate::configuration::layers::Layers;
use crate::configuration::layout::{LinesOfOnePoint, Plan};
use crate::configuration::loading::Said;
use crate::configuration::names::{LayerName, PartName};
use crate::configuration::tree::Trees;
use crate::configuration::written_view::WrittenView;
use crate::fonts::POINTS_WITHOUT_A_SETTING;
use crate::pipe::shape::Size;
use crate::pipe::told::Appearance;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KindOfExample {
    Node,
    Window,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Example {
    pub name: String,
    pub kind: KindOfExample,
    pub size: Size,
    pub appearance: Appearance,
    pub layer: LayerName,
}

#[derive(Clone, PartialEq, Debug)]
pub struct BuiltExample {
    pub trees: Trees,
    pub size: Size,
    pub is_the_drawer_open: bool,
}

impl BuiltExample {
    #[must_use]
    pub fn plan(self, lines: LinesOfOnePoint) -> Plan {
        Plan {
            trees: self.trees,
            size: self.size,
            is_the_drawer_open: self.is_the_drawer_open,
            lines,
        }
    }
}

fn listed((layer, declared): (LayerName, &DeclaredExample)) -> Example {
    let (kind, size, appearance) = match &declared.shows {
        Shows::Node { size, .. } => (KindOfExample::Node, *size, Appearance::Light),
        Shows::Window(view) => (KindOfExample::Window, view.size, view.appearance),
    };
    Example {
        name: declared.name.clone(),
        kind,
        size,
        appearance,
        layer,
    }
}

impl Layers {
    fn declared_examples(&self, layer: LayerName) -> &[DeclaredExample] {
        self.layer(layer)
            .map_or_default(|layer| layer.definitions.examples.as_slice())
    }

    fn example(&self, name: &str) -> Option<(LayerName, &DeclaredExample)> {
        [LayerName::User, LayerName::Default]
            .into_iter()
            .find_map(|layer| {
                let mut declared = self.declared_examples(layer).iter();
                let held = declared.find(|held| held.name == name)?;
                Some((layer, held))
            })
    }

    #[must_use]
    pub fn examples(&self) -> Vec<Example> {
        let of_the_default = self.declared_examples(LayerName::Default);
        let replaces = |user: &&DeclaredExample| {
            let mut names = of_the_default.iter().map(|held| &held.name);
            names.any(|name| *name == user.name)
        };
        let added = self
            .declared_examples(LayerName::User)
            .iter()
            .filter(|user| !replaces(user));
        of_the_default
            .iter()
            .chain(added)
            .filter_map(|declared| self.example(&declared.name))
            .map(listed)
            .collect()
    }

    pub fn build_the_example(
        &mut self,
        (name, appearance): (&str, Appearance),
        said: &mut Vec<Said>,
    ) -> Option<Result<BuiltExample, Box<Fault>>> {
        let (layer, declared) = self.example(name)?;
        let span = declared.span;
        Some(match declared.shows.clone() {
            Shows::Node { function, size } => {
                let defined = Defined { function, span };
                Building::of_an_example((name, layer), defined, appearance)
                    .to_its_end(self, said)
                    .map(|tree| BuiltExample {
                        trees: Trees {
                            window: tree,
                            ..Trees::default()
                        },
                        size,
                        is_the_drawer_open: false,
                    })
            }
            Shows::Window(view) => self.build_the_window((&view, appearance), said),
        })
    }

    fn build_the_window(
        &mut self,
        (view, appearance): (&WrittenView, Appearance),
        said: &mut Vec<Said>,
    ) -> Result<BuiltExample, Box<Fault>> {
        let font_size = self.options.font_size.unwrap_or(POINTS_WITHOUT_A_SETTING);
        let is_the_drawer_open = view.is_the_drawer_open;
        let data = view.data(appearance, font_size);
        let mut trees = Trees::default();
        for part in PartName::ALL {
            let building = self
                .layer_of_the_part(part)
                .filter(|_| trees.is_shown(part))
                .and_then(|layer| {
                    let view = (vec![data.clone()], is_the_drawer_open);
                    Building::of_a_part((part, layer), self, view)
                });
            if let Some(building) = building {
                let tree = building.to_its_end(self, said)?;
                trees.put(part, Some(tree));
            }
        }
        Ok(BuiltExample {
            trees,
            size: view.size,
            is_the_drawer_open,
        })
    }
}
