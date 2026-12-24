use hanji_lisp_rules::{Group, Purpose, allowed};

use crate::crossing::Copied;
use crate::data::Data;
use crate::evaluation::calling::check_the_count;
use crate::evaluation::taking::Placed;
use crate::evaluation::{Call, Doing, Evaluation, Reply};
use crate::failure::{Fault, Kind};
use crate::memory::Memory;
use crate::names::{as_told, is_a_property};
use crate::natives::arguments::{argument_at, value_at};
use crate::offer::{FaultsStand, Offer, Parameter};
use crate::value::Value;

const PURPOSES: [Purpose; 3] = [Purpose::Loading, Purpose::Building, Purpose::Running];

struct Taken {
    place: usize,
    data: Data,
}

#[derive(Default)]
struct Given {
    properties: Vec<(String, Taken)>,
    arguments: Vec<Taken>,
    items: usize,
    bytes: usize,
}

impl Given {
    fn count(&mut self, place: usize, copied: Copied) -> Taken {
        self.items += copied.items;
        self.bytes = self.bytes.saturating_add(copied.bytes);
        Taken {
            place,
            data: copied.data,
        }
    }
}

fn name_of_a_purpose(purpose: Purpose) -> &'static str {
    match purpose {
        Purpose::Loading => "while the files are loaded",
        Purpose::Building => "while a part is built",
        Purpose::Running => "while a command runs",
    }
}

fn names_of_the_purposes(group: Group) -> String {
    let names: Vec<_> = PURPOSES
        .into_iter()
        .filter(|purpose| allowed(*purpose, group))
        .map(name_of_a_purpose)
        .collect();
    names.join(" or ")
}

fn names_of(properties: &[Parameter]) -> String {
    let names: Vec<_> = properties
        .iter()
        .map(|property| property.name.as_str())
        .collect();
    names.join(", ")
}

fn check_the_purpose(offer: &Offer, purpose: Purpose) -> Result<(), Fault> {
    if allowed(purpose, offer.allowed) {
        return Ok(());
    }
    let here = name_of_a_purpose(purpose);
    let there = names_of_the_purposes(offer.allowed);
    Err(Fault::new(
        Kind::NotAllowedHere,
        format!("`{}` is called {there}, not {here}", offer.name),
    )
    .expecting(format!("a call {there}"))
    .finding(format!("a call {here}")))
}

impl Memory {
    fn property_in(&self, arguments: &[Value], place: usize) -> Result<Option<&str>, Fault> {
        if let Some(Value::Symbol(symbol)) = arguments.get(place) {
            Ok(Some(self.word(*symbol)?).filter(|word| is_a_property(word)))
        } else {
            Ok(None)
        }
    }

    fn given(&self, offer: &Offer, arguments: &[Value]) -> Result<Given, Fault> {
        let mut given = Given::default();
        let mut place = 0;
        while !offer.shape.properties.is_empty()
            && let Some(name) = self.property_in(arguments, place)?
        {
            let place_of_the_value = place + 1;
            let has_a_value = place_of_the_value < arguments.len();
            let placed = Placed {
                parameter: property_to_take(offer, &given, (name, has_a_value))
                    .map_err(|fault| fault.at_argument(place))?,
                place: place_of_the_value,
                value: value_at(arguments, place_of_the_value)?,
            };
            let copied = self.take_one(&placed, given.bytes).map_err(|fault| {
                let argument = argument_at(place_of_the_value);
                let message = fault
                    .message
                    .replace(&argument, &format!("the value of `{name}`"));
                fault.saying(message)
            })?;
            let taken = given.count(place_of_the_value, copied);
            given.properties.push((name.to_owned(), taken));
            place += 2;
        }
        self.check_that_no_property_follows(offer, (arguments, place))?;
        let shape = &offer.shape;
        let most = shape
            .rest
            .is_none()
            .then_some(shape.needed.len() + shape.optional.len());
        let count = arguments.len().saturating_sub(place);
        check_the_count(&offer.name, (shape.needed.len(), most), count)?;
        let parameters = shape
            .needed
            .iter()
            .chain(&shape.optional)
            .chain(shape.rest.iter().cycle());
        for (parameter, place) in parameters.zip(place..arguments.len()) {
            let placed = Placed {
                parameter: parameter.clone(),
                place,
                value: value_at(arguments, place)?,
            };
            let copied = self.take_one(&placed, given.bytes)?;
            let taken = given.count(place, copied);
            given.arguments.push(taken);
        }
        Ok(given)
    }

    fn take_one(&self, placed: &Placed, bytes_given: usize) -> Result<Copied, Fault> {
        let left = self.budget.bytes_left().saturating_sub(bytes_given);
        self.taken(placed, left)
            .map_err(|fault| fault.at_argument(placed.place))
    }

    fn check_that_no_property_follows(
        &self,
        offer: &Offer,
        (arguments, first): (&[Value], usize),
    ) -> Result<(), Fault> {
        for place in first..arguments.len() {
            if let Some(name) = self.property_in(arguments, place)?
                && offer.shape.properties.iter().any(|one| one.name == name)
            {
                return Err(Fault::new(
                    Kind::Arguments,
                    format!(
                        "the properties of `{}` stand before its other arguments",
                        offer.name
                    ),
                )
                .expecting(format!(
                    "`{name}` with its value before the other arguments"
                ))
                .finding(format!("`{name}` after another argument"))
                .at_argument(place));
            }
        }
        Ok(())
    }
}

fn property_to_take(
    offer: &Offer,
    given: &Given,
    (name, has_a_value): (&str, bool),
) -> Result<Parameter, Fault> {
    let properties = &offer.shape.properties;
    let Some(property) = properties.iter().find(|property| property.name == name) else {
        let known = names_of(properties);
        let told = as_told(name);
        return Err(Fault::new(
            Kind::Arguments,
            format!("`{}` has no property `{told}`; it has {known}", offer.name),
        )
        .expecting(format!("one of {known}"))
        .finding(format!("`{told}`")));
    };
    if given.properties.iter().any(|(other, _)| other == name) {
        return Err(
            Fault::new(Kind::Arguments, format!("`{name}` is given twice"))
                .expecting(format!("`{name}` once"))
                .finding("a second one"),
        );
    }
    if !has_a_value {
        return Err(
            Fault::new(Kind::Arguments, format!("`{name}` has no value"))
                .expecting(format!("a value after `{name}`"))
                .finding("the end of the call"),
        );
    }
    Ok(property.clone())
}

impl Evaluation {
    pub(super) fn ask(&mut self, index: u16, arguments: &[Value]) -> Result<Doing, Fault> {
        let offer = self.memory.language.offer(index)?;
        check_the_purpose(offer, self.purpose)?;
        let name = offer.name.clone();
        let given = match self.memory.given(offer, arguments) {
            Ok(given) => given,
            Err(fault) => {
                return Err(match offer.shape.faults_stand {
                    FaultsStand::AtTheArgument => fault,
                    FaultsStand::AtTheCall => Fault {
                        argument: None,
                        ..fault
                    },
                });
            }
        };
        self.memory.budget.step(given.items)?;
        self.memory.budget.take(given.bytes)?;
        let placed = |taken: Taken| self.argument(taken.place, taken.data);
        Ok(Doing::Ask(Call {
            name,
            properties: given
                .properties
                .into_iter()
                .map(|(name, taken)| Ok((name, placed(taken)?)))
                .collect::<Result<_, Fault>>()?,
            arguments: given
                .arguments
                .into_iter()
                .map(placed)
                .collect::<Result<_, _>>()?,
            span: self.program.span(self.at),
        }))
    }

    pub(super) fn take(&mut self, reply: Reply) -> Result<Doing, Fault> {
        match reply {
            Reply::Value(data) => self.memory.copied_in(data).map(Doing::Give),
            Reply::Object { object, bytes } => {
                self.memory.budget.take(bytes)?;
                Ok(Doing::Give(Value::Object(object)))
            }
            Reply::Refusal(reason) => {
                let reason = self.memory.symbol(&reason)?;
                Ok(Doing::Give(Value::Refusal(reason)))
            }
            Reply::Fails(objection) => {
                let span = objection.span.unwrap_or_else(|| self.program.span(self.at));
                let fault = Fault::new(objection.kind, objection.message)
                    .expecting(objection.expected)
                    .finding(objection.found);
                Ok(self.fail_at(fault, span))
            }
        }
    }
}
