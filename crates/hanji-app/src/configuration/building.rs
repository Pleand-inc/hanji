use hanji_lisp::{Call, Data, Evaluation, Failure, Kind, Purpose, Reply, Span, Turn};

use crate::configuration::complaint::{Complaint, found};
use crate::configuration::layers::Layers;
use crate::configuration::loading::{Said, text_said_in};
use crate::configuration::names::{LayerName, PartName};
use crate::configuration::offers::NODE;
use crate::configuration::sheet::Sheet;
use crate::configuration::tree::{PlaceName, Tree};
use crate::configuration::view::View;

#[derive(Debug)]
pub struct Building {
    pub part: PartName,
    pub layer: LayerName,
    evaluation: Evaluation,
    sheet: Sheet,
    defined_at: Span,
    is_the_drawer_open: bool,
    fault_of_the_user: Option<Failure>,
}

impl Building {
    #[must_use]
    pub fn of((part, layer): (PartName, LayerName), layers: &Layers, view: &View) -> Option<Self> {
        let defined = layers.part(part, layer)?;
        Some(Self {
            part,
            layer,
            evaluation: Evaluation::of(defined.function, Purpose::Building, vec![view.data()]),
            sheet: Sheet::for_the_part(part),
            defined_at: defined.span,
            is_the_drawer_open: view.is_the_drawer_open(),
            fault_of_the_user: None,
        })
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
            _ => {
                let giver = format!("the part `{}`", self.part.word());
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
        let part = self.part.word();
        let tree = tree.ok_or_else(|| {
            Complaint::new(
                Kind::Type,
                format!("the function of the part `{part}` returned no node"),
            )
            .expecting("a node, which is made by a function such as `row`")
            .finding(found(data))
        })?;
        if self.part == PartName::Window {
            self.check_the_places(&tree)?;
        }
        Ok(tree)
    }

    fn check_the_places(&self, tree: &Tree) -> Result<(), Complaint> {
        for place in PlaceName::ALL {
            let is_needed = match place {
                PlaceName::AgentTerminal => true,
                PlaceName::Drawer => self.is_the_drawer_open,
                PlaceName::TabBar | PlaceName::AgentList => false,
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
