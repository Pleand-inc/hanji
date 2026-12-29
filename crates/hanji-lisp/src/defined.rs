use crate::configuration::Configuration;
use crate::names::Symbol;
use crate::place::Span;
use crate::program::{Definition, Node};
use crate::value::{Function, Value};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DefinedTable {
    pub name: String,
    pub keys: Vec<String>,
}

fn is_inside(inner: Span, outer: Span) -> bool {
    inner.file == outer.file
        && (outer.line, outer.column) <= (inner.line, inner.column)
        && (inner.end_line, inner.end_column) <= (outer.end_line, outer.end_column)
}

impl Configuration {
    fn written(&self, name: Symbol) -> Option<String> {
        self.world.names.word(name).map(str::to_owned)
    }

    fn defined(&self) -> impl Iterator<Item = (Definition, Value)> {
        let values = self.world.globals.iter().copied();
        let definitions = self.program.definitions.iter().copied();
        definitions
            .zip(values)
            .filter_map(|(definition, value)| Some((definition, value?)))
    }

    #[must_use]
    pub fn defined_names(&self) -> Vec<String> {
        let definitions = self.program.definitions.iter();
        definitions
            .filter_map(|definition| self.written(definition.name))
            .collect()
    }

    #[must_use]
    pub fn names_of(&self, function: Function) -> Vec<String> {
        self.defined()
            .filter(|(_, value)| *value == function.0)
            .filter_map(|(definition, _)| self.written(definition.name))
            .collect()
    }

    #[must_use]
    pub fn tables_defined_in(&self, file: &str) -> Vec<DefinedTable> {
        self.defined()
            .filter(|(definition, _)| self.program.place(definition.span).file == file)
            .filter_map(|(definition, value)| {
                let Value::Table(spot) = value else {
                    return None;
                };
                let entries = self.world.store.tables.get(spot.position())?;
                Some(DefinedTable {
                    name: self.written(definition.name)?,
                    keys: entries
                        .iter()
                        .filter_map(|(key, _)| self.written(*key))
                        .collect(),
                })
            })
            .collect()
    }

    #[must_use]
    pub fn defined_functions_called_in(&self, form: Span) -> Vec<String> {
        let nodes = self.program.nodes.iter().zip(&self.program.spans);
        nodes
            .filter(|(_, span)| is_inside(**span, form))
            .filter_map(|(node, _)| self.defined_function_called_by(*node))
            .collect()
    }

    fn defined_function_called_by(&self, node: Node) -> Option<String> {
        let Node::Call(run) = node else {
            return None;
        };
        let Some(Node::Global(index)) = self.program.nodes.get(run.first) else {
            return None;
        };
        self.written(self.program.definitions.get(*index)?.name)
    }
}
