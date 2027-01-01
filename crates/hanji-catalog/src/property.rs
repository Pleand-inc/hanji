use std::fmt;
use std::mem;

use hanji_configuration::pipe::shape::Color;
use hanji_configuration::tree::{Node, NodeKind, TextOfANode, Tree};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Property {
    Kind,
    Text,
    Color,
    Size,
    Weight,
    Font,
    TextAlign,
    NameOf,
    FindField,
    Width,
    Height,
    Grow,
    Background,
    HoverBackground,
    PressedBackground,
    Border,
    BorderTop,
    BorderBottom,
    BorderLeft,
    BorderRight,
    FocusBorder,
    Padding,
    Gap,
    Align,
    Radius,
    Label,
    OnClick,
    OnDoubleClick,
    OnSecondaryClick,
    MovesTab,
    Children,
}

fn text_of(node: &Node) -> Option<&TextOfANode> {
    match &node.kind {
        NodeKind::Text(text) => Some(text),
        NodeKind::Row
        | NodeKind::Column
        | NodeKind::Scroll
        | NodeKind::TurningSign { .. }
        | NodeKind::Place(_) => None,
    }
}

pub(crate) fn color_of(node: &Node) -> Option<Color> {
    match &node.kind {
        NodeKind::Text(text) => text.color,
        NodeKind::TurningSign { color, .. } => *color,
        NodeKind::Row | NodeKind::Column | NodeKind::Scroll | NodeKind::Place(_) => None,
    }
}

pub(crate) fn size_of(node: &Node) -> Option<f32> {
    match &node.kind {
        NodeKind::Text(text) => Some(text.size),
        NodeKind::TurningSign { size, .. } => Some(*size),
        NodeKind::Row | NodeKind::Column | NodeKind::Scroll | NodeKind::Place(_) => None,
    }
}

fn differs<T: PartialEq>(nodes: [&Node; 2], value_of: impl Fn(&Node) -> T) -> bool {
    let [one, other] = nodes.map(value_of);
    one != other
}

impl Property {
    pub const ALL: [Self; 31] = [
        Self::Kind,
        Self::Text,
        Self::Color,
        Self::Size,
        Self::Weight,
        Self::Font,
        Self::TextAlign,
        Self::NameOf,
        Self::FindField,
        Self::Width,
        Self::Height,
        Self::Grow,
        Self::Background,
        Self::HoverBackground,
        Self::PressedBackground,
        Self::Border,
        Self::BorderTop,
        Self::BorderBottom,
        Self::BorderLeft,
        Self::BorderRight,
        Self::FocusBorder,
        Self::Padding,
        Self::Gap,
        Self::Align,
        Self::Radius,
        Self::Label,
        Self::OnClick,
        Self::OnDoubleClick,
        Self::OnSecondaryClick,
        Self::MovesTab,
        Self::Children,
    ];

    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Kind => "the kind of the node",
            Self::Text => "the text",
            Self::Color => ":color",
            Self::Size => ":size",
            Self::Weight => ":weight",
            Self::Font => ":font",
            Self::TextAlign => ":text-align",
            Self::NameOf => ":name-of",
            Self::FindField => ":find-field",
            Self::Width => ":width",
            Self::Height => ":height",
            Self::Grow => ":grow",
            Self::Background => ":background",
            Self::HoverBackground => ":hover-background",
            Self::PressedBackground => ":pressed-background",
            Self::Border => ":border",
            Self::BorderTop => ":border-top",
            Self::BorderBottom => ":border-bottom",
            Self::BorderLeft => ":border-left",
            Self::BorderRight => ":border-right",
            Self::FocusBorder => ":focus-border",
            Self::Padding => ":padding",
            Self::Gap => ":gap",
            Self::Align => ":align",
            Self::Radius => ":radius",
            Self::Label => ":label",
            Self::OnClick => ":on-click",
            Self::OnDoubleClick => ":on-double-click",
            Self::OnSecondaryClick => ":on-secondary-click",
            Self::MovesTab => ":moves-tab",
            Self::Children => "the count of the children",
        }
    }

    #[must_use]
    pub fn is_another_in(self, nodes: [&Node; 2]) -> bool {
        let is_another_in_the_text =
            |value_of: fn(&TextOfANode) -> bool| differs(nodes, |node| text_of(node).map(value_of));
        match self {
            Self::Kind => differs(nodes, |node| (mem::discriminant(&node.kind), node.place())),
            Self::Text => differs(nodes, |node| text_of(node).map(|held| held.text.clone())),
            Self::Color => differs(nodes, color_of),
            Self::Size => differs(nodes, size_of),
            Self::Weight => is_another_in_the_text(|held| held.is_bold),
            Self::Font => is_another_in_the_text(|held| held.is_in_the_font_of_the_terminal),
            Self::TextAlign => differs(nodes, |node| text_of(node).map(|held| held.align)),
            Self::NameOf => differs(nodes, Node::name_of),
            Self::FindField => differs(nodes, Node::is_the_find_field),
            Self::Width => differs(nodes, |node| node.style.width),
            Self::Height => differs(nodes, |node| node.style.height),
            Self::Grow => differs(nodes, |node| node.style.grow),
            Self::Background => differs(nodes, |node| node.style.background),
            Self::HoverBackground => differs(nodes, |node| node.style.hover_background),
            Self::PressedBackground => differs(nodes, |node| node.style.pressed_background),
            Self::Border => differs(nodes, |node| node.style.borders.around),
            Self::BorderTop => differs(nodes, |node| node.style.borders.top),
            Self::BorderBottom => differs(nodes, |node| node.style.borders.bottom),
            Self::BorderLeft => differs(nodes, |node| node.style.borders.left),
            Self::BorderRight => differs(nodes, |node| node.style.borders.right),
            Self::FocusBorder => differs(nodes, |node| node.style.focus_border),
            Self::Padding => differs(nodes, |node| node.style.padding),
            Self::Gap => differs(nodes, |node| node.style.gap),
            Self::Align => differs(nodes, |node| node.style.align),
            Self::Radius => differs(nodes, |node| node.style.radius),
            Self::Label => differs(nodes, |node| node.label.clone()),
            Self::OnClick => differs(nodes, |node| node.on_click.clone()),
            Self::OnDoubleClick => differs(nodes, |node| node.on_double_click.clone()),
            Self::OnSecondaryClick => differs(nodes, |node| node.on_secondary_click.clone()),
            Self::MovesTab => differs(nodes, |node| node.moves_tab),
            Self::Children => differs(nodes, |node| node.children.len()),
        }
    }
}

impl fmt::Display for Property {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kind | Self::Text | Self::Children => formatter.write_str(self.word()),
            Self::Color
            | Self::Size
            | Self::Weight
            | Self::Font
            | Self::TextAlign
            | Self::NameOf
            | Self::FindField
            | Self::Width
            | Self::Height
            | Self::Grow
            | Self::Background
            | Self::HoverBackground
            | Self::PressedBackground
            | Self::Border
            | Self::BorderTop
            | Self::BorderBottom
            | Self::BorderLeft
            | Self::BorderRight
            | Self::FocusBorder
            | Self::Padding
            | Self::Gap
            | Self::Align
            | Self::Radius
            | Self::Label
            | Self::OnClick
            | Self::OnDoubleClick
            | Self::OnSecondaryClick
            | Self::MovesTab => write!(formatter, "`{}`", self.word()),
        }
    }
}

#[must_use]
pub fn differences([one, other]: [(&Tree, usize); 2]) -> Vec<(usize, Property)> {
    let mut found = Vec::new();
    let mut left = vec![(one.1, other.1)];
    while let Some((number, number_in_the_other)) = left.pop() {
        let nodes = (one.0.node(number), other.0.node(number_in_the_other));
        let (Some(node), Some(node_in_the_other)) = nodes else {
            continue;
        };
        let nodes = [node, node_in_the_other];
        let changed = Property::ALL.into_iter();
        let changed = changed.filter(|property| property.is_another_in(nodes));
        found.extend(changed.map(|property| (number, property)));
        let children = node.children.iter().copied();
        left.extend(
            children
                .zip(node_in_the_other.children.iter().copied())
                .rev(),
        );
    }
    found
}
