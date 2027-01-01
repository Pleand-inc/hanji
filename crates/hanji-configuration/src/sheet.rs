use hanji_lisp::{Argument, Call, Data, Kind, Object, Reply};
use hanji_protocol::numbers::TabNumber;

use crate::color::color_in;
use crate::complaint::{Complaint, found};
use crate::definitions::Order;
use crate::names::PartName;
use crate::numbers::length_in;
use crate::offers::{GREATEST_LENGTH, MOST_BYTES_OF_A_TEXT_IN_A_TREE, NODE, PERCENTAGE};
use crate::pipe::picture::TextAlign;
use crate::pipe::shape::Color;
use crate::tree::{Align, Length, Node, NodeKind, PlaceName, Style, TextOfANode, Tree};

const MOST_NODES: usize = 10_000;
const DEEPEST_TREE: usize = 64;
pub(super) const MOST_POINTS_OF_A_NODE: f32 = 10_000.0;
const POINTS_OF_A_TEXT_WITHOUT_A_SIZE: f32 = 13.0;
const A_LENGTH: &str = "points from 0 to 10,000, `(percent n)` with `n` from 0 to 100, or \
                        `(at-most n)` with `n` from 0 to 10,000";
const AN_ORDER: &str =
    "a list of the name of a command and its arguments, which are data, such as `'(select-tab 1)`";

#[derive(Clone, PartialEq, Debug)]
struct Sketch {
    node: Node,
    nodes: usize,
    height: usize,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Sheet {
    part: Option<PartName>,
    sketches: Vec<Sketch>,
    lengths: Vec<Length>,
}

fn has_a_long_text(data: &Data) -> bool {
    match data {
        Data::Text(text) | Data::Symbol(text) => text.len() > MOST_BYTES_OF_A_TEXT_IN_A_TREE,
        Data::List(items) => items.iter().any(has_a_long_text),
        Data::Table(entries) => entries.iter().any(|(_, value)| has_a_long_text(value)),
        Data::Boolean(_)
        | Data::Integer(_)
        | Data::Decimal(_)
        | Data::Object(_)
        | Data::Function(_)
        | Data::Refusal(_)
        | Data::Other(_) => false,
    }
}

pub fn order_in(data: &Data) -> Result<Order, Complaint> {
    let wrong = || {
        Complaint::new(Kind::Type, "a click takes no such value")
            .expecting(AN_ORDER)
            .finding(found(data))
    };
    let Data::List(items) = data else {
        return Err(wrong());
    };
    let mut items = items.iter();
    let Some(Data::Symbol(command)) = items.next() else {
        return Err(wrong());
    };
    let arguments: Vec<Data> = items.cloned().collect();
    if let Some(other) = arguments.iter().find(|argument| !argument.is_plain()) {
        return Err(wrong().finding(format!("{} among the arguments", found(other))));
    }
    if arguments.iter().any(has_a_long_text) {
        return Err(
            Complaint::new(Kind::Value, "an argument of a click is too long")
                .expecting("strings of at most 4 KiB")
                .finding("a longer one"),
        );
    }
    Ok(Order {
        command: command.clone(),
        arguments,
    })
}

fn is_the_word(data: &Data, word: &str) -> bool {
    matches!(data, Data::Symbol(held) if held == word)
}

fn color_at(argument: &Argument) -> Result<Option<Color>, Complaint> {
    color_in(&argument.data)
        .map(Some)
        .map_err(|complaint| complaint.at(argument.span))
}

fn text_of(call: &Call) -> String {
    match call.arguments.first().map(|argument| &argument.data) {
        Some(Data::Text(text)) => text.replace("\r\n", " ").replace(['\n', '\r'], " "),
        Some(_) | None => String::new(),
    }
}

fn is_among_children(kind: &NodeKind) -> bool {
    matches!(kind, NodeKind::Row | NodeKind::Column | NodeKind::Scroll)
}

fn set_the_drawing(kind: &mut NodeKind, name: &str, argument: &Argument) -> Result<(), Complaint> {
    let data = &argument.data;
    match kind {
        NodeKind::Text(text) => match name {
            ":color" => text.color = color_at(argument)?,
            ":size" => text.size = length_in(data).unwrap_or(text.size),
            ":weight" => text.is_bold = is_the_word(data, ":bold"),
            ":font" => text.is_in_the_font_of_the_terminal = is_the_word(data, ":terminal"),
            ":text-align" => {
                text.align = if is_the_word(data, ":center") {
                    TextAlign::Center
                } else if is_the_word(data, ":end") {
                    TextAlign::End
                } else {
                    TextAlign::Start
                };
            }
            ":name-of" => text.name_of = tab_in(data),
            ":find-field" => text.is_the_find_field = truth_of_the_find_field(data)?,
            _ => {}
        },
        NodeKind::TurningSign { size, color } => match name {
            ":color" => *color = color_at(argument)?,
            ":size" => *size = length_in(data).unwrap_or(*size),
            _ => {}
        },
        NodeKind::Row | NodeKind::Column | NodeKind::Scroll | NodeKind::Place(_) => {}
    }
    Ok(())
}

fn tab_in(data: &Data) -> Option<TabNumber> {
    if let Data::Integer(number) = data {
        u64::try_from(*number).ok().map(TabNumber)
    } else {
        None
    }
}

fn truth_of_the_find_field(data: &Data) -> Result<bool, Complaint> {
    if let Data::Boolean(is_the_field) = data {
        Ok(*is_the_field)
    } else {
        Err(
            Complaint::new(Kind::Value, "`:find-field` takes no such value")
                .expecting("#t or #f")
                .finding(found(data)),
        )
    }
}

fn tab_moved_by(data: &Data) -> Result<Option<TabNumber>, Complaint> {
    if let Data::Integer(_) = data {
        Ok(tab_in(data))
    } else {
        Err(
            Complaint::new(Kind::Value, "`:moves-tab` takes no such value")
                .expecting("the `:id` of a tab, an integer")
                .finding(found(data)),
        )
    }
}

fn set_the_edges(style: &mut Style, name: &str, argument: &Argument) -> Result<(), Complaint> {
    let edge = match name {
        ":background" => &mut style.background,
        ":hover-background" => &mut style.hover_background,
        ":pressed-background" => &mut style.pressed_background,
        ":focus-border" => &mut style.focus_border,
        ":border" => &mut style.borders.around,
        ":border-top" => &mut style.borders.top,
        ":border-bottom" => &mut style.borders.bottom,
        ":border-left" => &mut style.borders.left,
        ":border-right" => &mut style.borders.right,
        _ => return Ok(()),
    };
    *edge = color_at(argument)?;
    Ok(())
}

impl Sheet {
    #[must_use]
    pub fn for_the_part(part: PartName) -> Self {
        Self {
            part: Some(part),
            ..Self::for_an_example()
        }
    }

    #[must_use]
    pub fn for_an_example() -> Self {
        Self {
            part: None,
            sketches: Vec::new(),
            lengths: Vec::new(),
        }
    }

    pub fn make(
        &mut self,
        call: &Call,
        mut check_an_order: impl FnMut(&Order) -> Result<(), Complaint>,
    ) -> Result<Reply, Complaint> {
        let without_a_size = POINTS_OF_A_TEXT_WITHOUT_A_SIZE;
        let kind = match call.name.as_str() {
            "percent" => return self.keep_a_length(call, (PERCENTAGE, Length::Percent)),
            "at-most" => return self.keep_a_length(call, (GREATEST_LENGTH, Length::AtMost)),
            "row" => NodeKind::Row,
            "column" => NodeKind::Column,
            "scroll" => NodeKind::Scroll,
            "text" => NodeKind::Text(TextOfANode {
                text: text_of(call),
                size: without_a_size,
                color: None,
                is_bold: false,
                is_in_the_font_of_the_terminal: false,
                align: TextAlign::Start,
                name_of: None,
                is_the_find_field: false,
            }),
            "turning-sign" => NodeKind::TurningSign {
                size: without_a_size,
                color: None,
            },
            name => NodeKind::Place(self.place_named(name)?),
        };
        let mut node = Node::of(kind);
        for (name, argument) in &call.properties {
            self.set(&mut node, (name, argument))?;
        }
        let orders = node.on_click.iter().chain(&node.on_double_click);
        for order in orders.chain(&node.on_secondary_click) {
            check_an_order(order)?;
        }
        if is_among_children(&node.kind) {
            for argument in &call.arguments {
                self.add_children(&mut node.children, &argument.data)?;
            }
        }
        self.keep(node)
    }

    fn place_named(&self, name: &str) -> Result<PlaceName, Complaint> {
        let place = PlaceName::ALL
            .into_iter()
            .find(|place| place.word() == name)
            .ok_or_else(|| {
                Complaint::new(Kind::Internal, format!("`{name}` makes no node of hanji"))
            })?;
        let home = place.stands_in();
        let elsewhere = match self.part {
            Some(part) if part == home => return Ok(place),
            None if place == PlaceName::TerminalSample => return Ok(place),
            Some(part) => format!("the part `{}`", part.word()),
            None => "the function of an example".to_owned(),
        };
        let wanted = format!("the part `{}`", home.word());
        Err(Complaint::new(
            Kind::NotAllowedHere,
            format!("`{name}` is called in {wanted}, not in {elsewhere}"),
        )
        .expecting(format!("a call in {wanted}"))
        .finding(format!("a call in {elsewhere}")))
    }

    fn keep_a_length(
        &mut self,
        call: &Call,
        (kind, length): (u16, fn(f32) -> Length),
    ) -> Result<Reply, Complaint> {
        let number = numbered(self.lengths.len())?;
        let given = call
            .arguments
            .first()
            .and_then(|argument| length_in(&argument.data));
        self.lengths.push(length(given.unwrap_or_default()));
        Ok(Reply::Object {
            object: Object { kind, number },
            bytes: size_of::<Length>(),
        })
    }

    fn set(&self, node: &mut Node, (name, argument): (&str, &Argument)) -> Result<(), Complaint> {
        let data = &argument.data;
        let points = length_in(data);
        let style = &mut node.style;
        match name {
            ":width" => style.width = Some(self.length(name, data)?),
            ":height" => style.height = Some(self.length(name, data)?),
            ":grow" => style.grow = points,
            ":padding" => style.padding = points.unwrap_or_default(),
            ":gap" => style.gap = points.unwrap_or_default(),
            ":radius" => style.radius = points.unwrap_or_default(),
            ":align" => {
                style.align = if is_the_word(data, ":start") {
                    Align::Start
                } else if is_the_word(data, ":center") {
                    Align::Center
                } else if is_the_word(data, ":end") {
                    Align::End
                } else {
                    Align::Stretch
                };
            }
            ":on-click" => node.on_click = Some(order_in(data)?),
            ":on-double-click" => node.on_double_click = Some(order_in(data)?),
            ":on-secondary-click" => node.on_secondary_click = Some(order_in(data)?),
            ":moves-tab" => node.moves_tab = tab_moved_by(data)?,
            ":label" => {
                if let Data::Text(label) = data {
                    node.label = Some(label.clone());
                }
            }
            _ => {
                set_the_edges(style, name, argument)?;
                set_the_drawing(&mut node.kind, name, argument)?;
            }
        }
        Ok(())
    }

    fn length(&self, name: &str, data: &Data) -> Result<Length, Complaint> {
        let wrong = |kind: Kind| {
            Complaint::new(kind, format!("`{name}` takes no such value"))
                .expecting(A_LENGTH)
                .finding(found(data))
        };
        if let Data::Object(object) = data {
            return usize::try_from(object.number)
                .ok()
                .filter(|_| [PERCENTAGE, GREATEST_LENGTH].contains(&object.kind))
                .and_then(|number| self.lengths.get(number))
                .copied()
                .ok_or_else(|| wrong(Kind::Type).finding("a node"));
        }
        let points = length_in(data).ok_or_else(|| wrong(Kind::Type))?;
        if (0.0..=MOST_POINTS_OF_A_NODE).contains(&points) {
            Ok(Length::Points(points))
        } else {
            Err(wrong(Kind::Value))
        }
    }

    fn sketch(&self, object: Object) -> Option<(usize, &Sketch)> {
        let number = usize::try_from(object.number)
            .ok()
            .filter(|_| object.kind == NODE)?;
        self.sketches.get(number).map(|sketch| (number, sketch))
    }

    fn add_children(&self, children: &mut Vec<usize>, data: &Data) -> Result<(), Complaint> {
        let wrong = || {
            Complaint::new(Kind::Type, "a child of a node is no node")
                .expecting("a node, a list of nodes or #f")
                .finding(found(data))
        };
        match data {
            Data::Boolean(false) => Ok(()),
            Data::List(items) => items
                .iter()
                .try_for_each(|item| self.add_children(children, item)),
            Data::Object(object) => {
                let (number, _) = self.sketch(*object).ok_or_else(wrong)?;
                children.push(number);
                Ok(())
            }
            Data::Text(_) => {
                let written = found(data);
                Err(wrong().expecting(format!("a node, such as `(text {written})`")))
            }
            Data::Boolean(true)
            | Data::Integer(_)
            | Data::Decimal(_)
            | Data::Symbol(_)
            | Data::Table(_)
            | Data::Function(_)
            | Data::Refusal(_)
            | Data::Other(_) => Err(wrong()),
        }
    }

    fn keep(&mut self, node: Node) -> Result<Reply, Complaint> {
        let children = node
            .children
            .iter()
            .filter_map(|child| self.sketches.get(*child));
        let (nodes, height) = children.fold((1, 1), |(nodes, height): (usize, usize), child| {
            (
                nodes.saturating_add(child.nodes),
                height.max(child.height + 1),
            )
        });
        if nodes > MOST_NODES {
            return Err(
                Complaint::new(Kind::Value, "the tree of a part holds too many nodes")
                    .expecting("at most 10,000 nodes")
                    .finding("more"),
            );
        }
        if height > DEEPEST_TREE {
            return Err(
                Complaint::new(Kind::Value, "the nodes of a part nest too deep")
                    .expecting(format!("nodes that nest at most {DEEPEST_TREE} deep"))
                    .finding("deeper ones"),
            );
        }
        let number = numbered(self.sketches.len())?;
        self.sketches.push(Sketch {
            node,
            nodes,
            height,
        });
        Ok(Reply::Object {
            object: Object { kind: NODE, number },
            bytes: size_of::<Sketch>(),
        })
    }

    #[must_use]
    pub fn tree_from(&self, object: Object) -> Option<Tree> {
        let (root, _) = self.sketch(object)?;
        let mut tree = Tree::default();
        self.copy(&mut tree, root);
        Some(tree)
    }

    fn copy(&self, tree: &mut Tree, number: usize) {
        let Some(sketch) = self.sketches.get(number) else {
            return;
        };
        let place = tree.nodes.len();
        tree.nodes.push(Node {
            children: Vec::new(),
            ..sketch.node.clone()
        });
        for child in &sketch.node.children {
            let copied = tree.nodes.len();
            self.copy(tree, *child);
            if let Some(parent) = tree.nodes.get_mut(place) {
                parent.children.push(copied);
            }
        }
    }
}

fn numbered(count: usize) -> Result<u32, Complaint> {
    u32::try_from(count).map_or_else(
        |_| {
            Err(Complaint::new(
                Kind::Value,
                "a part makes more nodes than hanji counts",
            ))
        },
        Ok,
    )
}
