use hanji_lisp::{Configuration, Evaluation, Failure, Kind, Span, Turn};

use crate::command_palette::ListedCommand;
use crate::complaint::{Complaint, unknown};
use crate::defined_command::DefinedCommand;
use crate::definitions::{Binding, Defined, Definitions, Does, Order};
use crate::keys::{Combination, Reach};
use crate::lines::application::LinesTogether;
use crate::lines::files::JudgedLines;
use crate::names::{LayerName, PartName};
use crate::options::Options;
use crate::pipe::order::{BoundKey, KeyFromEveryApp};
use crate::shipped::ClaudeCommands;
use crate::values::Values;

const FUNCTIONS_ON_VALUES: [&str; 2] = ["value", "set-value!"];

#[derive(Debug, Default)]
pub struct Layer {
    pub configuration: Configuration,
    pub definitions: Definitions,
}

impl Layer {
    fn failure(&self, complaint: Complaint) -> Failure {
        complaint.failure(|span| self.configuration.place_of(span))
    }

    fn names_of_the_commands(&self) -> impl Iterator<Item = String> {
        self.definitions
            .commands
            .iter()
            .map(|held| held.name.clone())
    }
}

#[derive(Debug, Default)]
pub struct Layers {
    pub default: Layer,
    pub user: Option<Layer>,
    pub options: Options,
    pub values: Values,
    pub claude: ClaudeCommands,
    pub lines: LinesTogether,
    pub(super) keys_of_the_lines: Vec<Binding>,
}

pub(super) fn nothing_binds(key: Combination) -> Complaint {
    Complaint::new(Kind::Value, format!("nothing binds the key `{key}`"))
        .expecting("a key of the default configuration")
        .finding(format!("`{key}`"))
}

fn wrong_count(order: &Order) -> Complaint {
    let command = &order.command;
    let count = order.arguments.len();
    Complaint::new(
        Kind::Arguments,
        format!("the command `{command}` does not take {count} arguments"),
    )
    .expecting(format!("the arguments of the function of `{command}`"))
    .finding(count.to_string())
}

impl Layers {
    pub fn of(
        layers: (Layer, Option<Layer>),
        claude: ClaudeCommands,
    ) -> Result<Self, Box<Failure>> {
        Self::with_the_lines(layers, claude, &JudgedLines::default())
    }

    pub fn with_the_lines(
        (default, user): (Layer, Option<Layer>),
        claude: ClaudeCommands,
        lines: &JudgedLines,
    ) -> Result<Self, Box<Failure>> {
        let options = user
            .as_ref()
            .map_or_default(|user| user.definitions.options.clone());
        let mut values = Values::default();
        for layer in user.iter().chain([&default]) {
            for value in &layer.definitions.values {
                values.declare(&value.name, &value.first);
            }
        }
        let mut layers = Self {
            default,
            user,
            options,
            values,
            claude,
            lines: LinesTogether::default(),
            keys_of_the_lines: Vec::new(),
        };
        let lines = lines.together(|line| layers.check_a_line(line));
        layers.join(lines)?;
        layers.check()?;
        Ok(layers)
    }

    #[must_use]
    pub fn layer(&self, name: LayerName) -> Option<&Layer> {
        match name {
            LayerName::Default => Some(&self.default),
            LayerName::User => self.user.as_ref(),
        }
    }

    pub fn advance(
        &mut self,
        (name, evaluation): (LayerName, &mut Evaluation),
        steps: usize,
    ) -> Option<Turn> {
        let layer = match name {
            LayerName::Default => Some(&mut self.default),
            LayerName::User => self.user.as_mut(),
        };
        layer.map(|layer| evaluation.advance(&mut layer.configuration, steps))
    }

    #[must_use]
    pub fn from_the_user_down(&self) -> [(LayerName, Option<&Layer>); 2] {
        [LayerName::User, LayerName::Default].map(|name| (name, self.layer(name)))
    }

    #[must_use]
    pub fn command(&self, name: &str) -> Option<(LayerName, Defined)> {
        self.from_the_user_down()
            .into_iter()
            .find_map(|(layer, held)| Some((layer, held?.definitions.command(name)?)))
    }

    #[must_use]
    pub fn part(&self, part: PartName, layer: LayerName) -> Option<Defined> {
        self.layer(layer)?.definitions.part(part)
    }

    #[must_use]
    pub fn layer_of_the_part(&self, part: PartName) -> Option<LayerName> {
        [LayerName::User, LayerName::Default]
            .into_iter()
            .find(|layer| self.part(part, *layer).is_some())
    }

    #[must_use]
    pub fn binding(&self, key: Combination) -> Option<&Binding> {
        self.bindings().find(|binding| binding.key == key)
    }

    fn bindings(&self) -> impl Iterator<Item = &Binding> {
        let of_the_user = self.user.iter();
        of_the_user
            .flat_map(|user| &user.definitions.bindings)
            .chain(&self.keys_of_the_lines)
            .chain(&self.default.definitions.bindings)
    }

    #[must_use]
    pub fn order_of(&self, key: Combination) -> Option<&Order> {
        match &self.binding(key)?.does {
            Does::Runs { order, .. } => Some(order),
            Does::Nothing => None,
        }
    }

    #[must_use]
    pub fn keys_that_run(&self, command: &str) -> Vec<Combination> {
        let runs_it = |binding: &&Binding| {
            self.order_of(binding.key)
                .is_some_and(|order| order.command == command && order.arguments.is_empty())
        };
        self.bindings()
            .filter(|binding| self.binding(binding.key) == Some(*binding))
            .filter(runs_it)
            .map(|binding| binding.key)
            .collect()
    }

    #[must_use]
    pub fn keys_for_the_window(&self) -> Vec<BoundKey> {
        let mut keys = Vec::new();
        for binding in self.bindings() {
            if self.binding(binding.key) == Some(binding) && binding.does != Does::Nothing {
                keys.extend(binding.key.for_the_window());
            }
        }
        keys
    }

    #[must_use]
    pub fn keys_from_every_app(&self) -> Vec<KeyFromEveryApp> {
        let in_force = |binding: &&Binding| self.binding(binding.key) == Some(*binding);
        self.bindings()
            .filter(in_force)
            .filter_map(Binding::from_every_app)
            .collect()
    }

    pub(super) fn check_what_a_key_does(
        &self,
        (reach, order): (&Reach, &Order),
    ) -> Result<(), Complaint> {
        match reach {
            Reach::ItsWindows => self.check_an_order(order),
            Reach::EveryApp { .. } if order.arguments.is_empty() => Ok(()),
            Reach::EveryApp { .. } => Err(wrong_count(order)),
        }
    }

    fn takes(&self, order: &Order) -> Option<bool> {
        let (layer, defined) = self.command(&order.command)?;
        let configuration = &self.layer(layer)?.configuration;
        Some(configuration.takes(defined.function, order.arguments.len()))
    }

    pub fn check_an_order(&self, order: &Order) -> Result<(), Complaint> {
        match self.takes(order) {
            Some(true) => Ok(()),
            Some(false) => Err(wrong_count(order)),
            None => {
                let known = self.names_of_the_commands();
                Err(unknown("command", (&order.command, &known)))
            }
        }
    }

    pub(super) fn names_of_the_commands(&self) -> Vec<String> {
        let layers = self.from_the_user_down().into_iter();
        layers
            .filter_map(|(_, held)| held)
            .flat_map(Layer::names_of_the_commands)
            .collect()
    }

    fn runs_without_a_value(&self, command: &str) -> bool {
        let order = Order {
            command: command.to_owned(),
            arguments: Vec::new(),
        };
        self.takes(&order) == Some(true)
    }

    #[must_use]
    pub fn commands_to_find(&self) -> Vec<ListedCommand> {
        let of_the_user = self.user.as_ref().map(|user| &user.definitions);
        let shipped = self.default.definitions.commands.iter();
        let shipped = shipped.filter_map(|shipped| {
            let anew = of_the_user.and_then(|user| user.defined_command(&shipped.name));
            let title = anew
                .and_then(|anew| anew.title.as_ref())
                .or(shipped.title.as_ref())?;
            Some(ListedCommand {
                name: shipped.name.clone(),
                title: title.clone(),
            })
        });
        let is_new = |held: &&DefinedCommand| {
            let shipped = &self.default.definitions;
            shipped.defined_command(&held.name).is_none()
        };
        let own = of_the_user.into_iter().flat_map(|user| &user.commands);
        let own = own.filter(is_new).map(|held| ListedCommand {
            name: held.name.clone(),
            title: held.title_or_name().to_owned(),
        });
        shipped
            .chain(own)
            .filter(|listed| self.runs_without_a_value(&listed.name))
            .collect()
    }

    #[must_use]
    pub fn fault_of_a_replaced_command(&self, order: &Order, giver: &str) -> Option<Failure> {
        let user = self.user.as_ref()?;
        let replacing = user.definitions.command(&order.command)?;
        if self.takes(order) != Some(false) {
            return None;
        }
        let command = &order.command;
        let told = Complaint::new(
            Kind::Arguments,
            format!(
                "the function of `{command}` does not take what {giver} of the default \
                 configuration gives it"
            ),
        )
        .expecting(format!(
            "a function that takes {} arguments",
            order.arguments.len()
        ))
        .finding("a function with another count of parameters")
        .at(replacing.span);
        Some(user.failure(told))
    }

    fn check(&self) -> Result<(), Box<Failure>> {
        for (name, held) in self.from_the_user_down() {
            let Some(layer) = held else {
                continue;
            };
            for binding in &layer.definitions.bindings {
                self.check_a_binding(name, (layer, binding))?;
            }
            layer
                .check_the_added_functions()
                .map_err(|complaint| Box::new(layer.failure(complaint)))?;
            self.check_the_names_of_values(layer)?;
        }
        Ok(())
    }

    fn check_a_binding(
        &self,
        name: LayerName,
        (layer, binding): (&Layer, &Binding),
    ) -> Result<(), Box<Failure>> {
        let key = binding.key;
        let is_replaced = self.binding(key) != Some(binding);
        match &binding.does {
            Does::Nothing => {
                let has_a_default =
                    name == LayerName::User && self.default.definitions.binding(key).is_some();
                if has_a_default {
                    return Ok(());
                }
                let complaint = nothing_binds(key).at(binding.span);
                Err(Box::new(layer.failure(complaint)))
            }
            Does::Runs { .. } if is_replaced => Ok(()),
            Does::Runs { order, named_at } => {
                if name == LayerName::Default {
                    let giver = format!("the key `{key}`");
                    if let Some(failure) = self.fault_of_a_replaced_command(order, &giver) {
                        return Err(Box::new(failure));
                    }
                }
                let is_known = self.command(&order.command).is_some();
                self.check_what_a_key_does((&binding.reach, order))
                    .map_err(|complaint| {
                        let span = if is_known { binding.span } else { *named_at };
                        Box::new(layer.failure(complaint.at(span)))
                    })
            }
        }
    }

    fn check_the_names_of_values(&self, layer: &Layer) -> Result<(), Box<Failure>> {
        let quoted = layer.configuration.quoted_arguments();
        let mut undeclared: Vec<(Span, String)> = quoted
            .into_iter()
            .filter(|quoted| FUNCTIONS_ON_VALUES.contains(&quoted.function.as_str()))
            .filter(|quoted| self.values.read(&quoted.symbol).is_none())
            .map(|quoted| (quoted.span, quoted.symbol))
            .collect();
        undeclared.sort();
        match undeclared.first() {
            Some((span, name)) => Err(Box::new(layer.failure(self.undeclared(name).at(*span)))),
            None => Ok(()),
        }
    }

    #[must_use]
    pub fn undeclared(&self, name: &str) -> Complaint {
        unknown("declared value", (name, &self.values.names()))
    }
}
