use std::fmt::{self, Display, Formatter};

use hanji_lisp::{Call, Data, Evaluation, Failure, Kind, Purpose, Reply, Span, Turn};

use crate::complaint::{Complaint, found};
use crate::definitions::Defined;
use crate::drawing::{Beside, Fault};
use crate::layers::Layers;
use crate::loading::{Said, list_of, text_said_in};
use crate::names::{LayerName, PartName};
use crate::offers::NODE;
use crate::pipe::told::Appearance;
use crate::sheet::Sheet;
use crate::tree::{PlaceName, Tree};
use crate::view::{View, word, word_of_an_appearance};

pub(super) const STEPS_AT_A_TIME: usize = 100_000;

#[derive(Clone, PartialEq, Eq, Debug)]
enum Built {
    Part(PartName),
    Example(String),
}

impl Display for Built {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Part(part) => write!(out, "the part `{}`", part.word()),
            Self::Example(name) => write!(out, "the example `{name}`"),
        }
    }
}

#[derive(Debug)]
pub struct Building {
    pub layer: LayerName,
    built: Built,
    evaluation: Evaluation,
    sheet: Sheet,
    defined_at: Span,
    is_the_drawer_open: bool,
    fault_of_the_user: Option<Failure>,
}

impl Building {
    #[must_use]
    pub fn of(
        named: (PartName, LayerName),
        layers: &Layers,
        (view, beside): (&View, &Beside),
    ) -> Option<Self> {
        let of_the_part = match named.0 {
            PartName::FindBar => Some(beside.search.clone().unwrap_or_default().data()),
            PartName::Settings => Some(beside.settings.unwrap_or_default().data(layers)),
            PartName::FirstStart => Some(list_of(
                beside.folders_to_start_in.as_deref().unwrap_or_default(),
            )),
            PartName::CommandPalette => {
                Some(beside.command_palette.clone().unwrap_or_default().data())
            }
            PartName::Window | PartName::TabBar | PartName::AgentList => None,
        };
        let arguments = [view.data()].into_iter().chain(of_the_part).collect();
        Self::of_a_part(named, layers, (arguments, view.is_the_drawer_open()))
    }

    #[must_use]
    pub fn of_a_part(
        (part, layer): (PartName, LayerName),
        layers: &Layers,
        (arguments, is_the_drawer_open): (Vec<Data>, bool),
    ) -> Option<Self> {
        let defined = layers.part(part, layer)?;
        Some(Self {
            layer,
            built: Built::Part(part),
            evaluation: Evaluation::of(defined.function, Purpose::Building, arguments),
            sheet: Sheet::for_the_part(part),
            defined_at: defined.span,
            is_the_drawer_open,
            fault_of_the_user: None,
        })
    }

    #[must_use]
    pub fn of_an_example(
        (name, layer): (&str, LayerName),
        defined: Defined,
        appearance: Appearance,
    ) -> Self {
        let appearance = word(word_of_an_appearance(appearance));
        Self {
            layer,
            built: Built::Example(name.to_owned()),
            evaluation: Evaluation::of(defined.function, Purpose::Building, vec![appearance]),
            sheet: Sheet::for_an_example(),
            defined_at: defined.span,
            is_the_drawer_open: false,
            fault_of_the_user: None,
        }
    }

    pub fn to_its_end(
        mut self,
        layers: &mut Layers,
        said: &mut Vec<Said>,
    ) -> Result<Tree, Box<Fault>> {
        loop {
            if let Some(result) = self.advance((&mut *layers, STEPS_AT_A_TIME), said) {
                return result.map_err(|(layer, failure)| Box::new(Fault { layer, failure }));
            }
        }
    }

    pub fn advance(
        &mut self,
        (layers, steps): (&mut Layers, usize),
        said: &mut Vec<Said>,
    ) -> Option<Result<Tree, (LayerName, Failure)>> {
        let end = self.evaluation.spent().steps.saturating_add(steps);
        loop {
            let left = end.saturating_sub(self.evaluation.spent().steps);
            if left == 0 {
                return None;
            }
            match layers.advance((self.layer, &mut self.evaluation), left)? {
                Turn::Paused => return None,
                Turn::Asked(call) => {
                    let reply = self
                        .reply_to(&call, (layers, said))
                        .unwrap_or_else(|complaint| Reply::Fails(complaint.into()));
                    self.evaluation.reply(reply);
                }
                Turn::Ended(Ok(data)) => {
                    let tree = self.tree_in(&data);
                    let failure = |complaint: Complaint| self.failure(complaint, layers);
                    return Some(tree.map_err(|complaint| (self.layer, failure(complaint))));
                }
                Turn::Ended(Err(failure)) => {
                    let of_the_user = self
                        .fault_of_the_user
                        .take()
                        .filter(|fault| fault.kind == failure.kind)
                        .map(|fault| (LayerName::User, fault));
                    return Some(Err(of_the_user.unwrap_or((self.layer, failure))));
                }
            }
        }
    }

    fn failure(&self, complaint: Complaint, layers: &Layers) -> Failure {
        let layer = layers.layer(self.layer).unwrap_or(&layers.default);
        complaint
            .at(self.defined_at)
            .failure(|span| layer.configuration.place_of(span))
    }

    fn reply_to(
        &mut self,
        call: &Call,
        (layers, said): (&Layers, &mut Vec<Said>),
    ) -> Result<Reply, Complaint> {
        match call.name.as_str() {
            "log-message" => {
                if let Some(layer) = layers.layer(self.layer) {
                    said.push(Said {
                        text: text_said_in(call),
                        place: layer.configuration.place_of(call.span),
                    });
                }
                Ok(Reply::Value(Data::Boolean(true)))
            }
            "value" => value_named_in(call, layers).map(Reply::Value),
            "key-of" => layers.text_of_the_key_named_in(call).map(Reply::Value),
            _ => {
                let giver = self.built.to_string();
                let layer = self.layer;
                let fault = &mut self.fault_of_the_user;
                self.sheet.make(call, |order| {
                    let checked = layers.check_an_order(order);
                    if checked.is_err() && layer == LayerName::Default {
                        *fault = layers.fault_of_a_replaced_command(order, &giver);
                    }
                    checked
                })
            }
        }
    }

    fn tree_in(&self, data: &Data) -> Result<Tree, Complaint> {
        let tree = if let Data::Object(object) = data
            && object.kind == NODE
        {
            self.sheet.tree_from(*object)
        } else {
            None
        };
        let built = &self.built;
        let tree = tree.ok_or_else(|| {
            Complaint::new(
                Kind::Type,
                format!("the function of {built} returned no node"),
            )
            .expecting("a node, which is made by a function such as `row`")
            .finding(found(data))
        })?;
        match &self.built {
            Built::Part(PartName::Window) => self.check_the_places(&tree)?,
            Built::Part(part @ (PartName::FindBar | PartName::CommandPalette)) => {
                check_the_find_field(*part, &tree)?;
            }
            Built::Part(PartName::Settings) | Built::Example(_) => check_the_sample(&tree)?,
            Built::Part(PartName::TabBar | PartName::AgentList | PartName::FirstStart) => {}
        }
        Ok(tree)
    }

    fn check_the_places(&self, tree: &Tree) -> Result<(), Complaint> {
        for place in PlaceName::ALL {
            let is_needed = match place {
                PlaceName::AgentTerminal => true,
                PlaceName::Drawer => self.is_the_drawer_open,
                PlaceName::TabBar | PlaceName::AgentList | PlaceName::TerminalSample => false,
            };
            let word = place.word();
            let count = tree.count_of(place);
            let complaint = if count == 0 && is_needed {
                format!("`({word})` is missing in the part `:window`")
            } else if count > 1 {
                format!("`({word})` stands {count} times in the part `:window`")
            } else {
                continue;
            };
            return Err(Complaint::new(Kind::Value, complaint)
                .expecting(format!("`({word})` once"))
                .finding(count.to_string()));
        }
        if tree.count_of(PlaceName::Drawer) > 0 && !tree.has_the_drawer_under_the_agent_terminal() {
            return Err(Complaint::new(
                Kind::NotAllowedHere,
                "`(drawer)` is not under `(agent-terminal)` in the part `:window`",
            )
            .expecting("`(drawer)` after `(agent-terminal)` among the children of one `column`")
            .finding("`(drawer)` in another place"));
        }
        Ok(())
    }
}

fn check_the_sample(tree: &Tree) -> Result<(), Complaint> {
    let count = tree.count_of(PlaceName::TerminalSample);
    if count <= 1 {
        return Ok(());
    }
    Err(Complaint::new(
        Kind::Value,
        format!("`(terminal-sample)` stands {count} times"),
    )
    .expecting("`(terminal-sample)` at most once")
    .finding(count.to_string()))
}

fn check_the_find_field(part: PartName, tree: &Tree) -> Result<(), Complaint> {
    let part = part.word();
    let count = tree.count_of_find_fields();
    if count == 1 {
        return Ok(());
    }
    let complaint = if count == 0 {
        format!("a text with `:find-field #t` is missing in the part `{part}`")
    } else {
        format!("a text with `:find-field #t` stands {count} times in the part `{part}`")
    };
    Err(Complaint::new(Kind::Value, complaint)
        .expecting("a text with `:find-field #t` once")
        .finding(count.to_string()))
}

pub fn value_named_in(call: &Call, layers: &Layers) -> Result<Data, Complaint> {
    let name = match call.arguments.first().map(|argument| &argument.data) {
        Some(Data::Symbol(name)) => name.as_str(),
        Some(_) | None => "",
    };
    layers
        .values
        .read(name)
        .cloned()
        .ok_or_else(|| layers.undeclared(name))
}
