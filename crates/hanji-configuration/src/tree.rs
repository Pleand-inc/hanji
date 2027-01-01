use hanji_protocol::numbers::TabNumber;

use crate::definitions::Order;
use crate::names::PartName;
use crate::pipe::picture::TextAlign;
use crate::pipe::shape::Color;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Length {
    Points(f32),
    Percent(f32),
    AtMost(f32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Align {
    Start,
    Center,
    End,
    #[default]
    Stretch,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlaceName {
    TabBar,
    AgentList,
    AgentTerminal,
    Drawer,
    TerminalSample,
}

impl PlaceName {
    pub const ALL: [Self; 5] = [
        Self::TabBar,
        Self::AgentList,
        Self::AgentTerminal,
        Self::Drawer,
        Self::TerminalSample,
    ];

    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::TabBar => "tab-bar",
            Self::AgentList => "agent-list",
            Self::AgentTerminal => "agent-terminal",
            Self::Drawer => "drawer",
            Self::TerminalSample => "terminal-sample",
        }
    }

    #[must_use]
    pub fn part(self) -> Option<PartName> {
        match self {
            Self::TabBar => Some(PartName::TabBar),
            Self::AgentList => Some(PartName::AgentList),
            Self::AgentTerminal | Self::Drawer | Self::TerminalSample => None,
        }
    }

    #[must_use]
    pub fn stands_in(self) -> PartName {
        match self {
            Self::TabBar | Self::AgentList | Self::AgentTerminal | Self::Drawer => PartName::Window,
            Self::TerminalSample => PartName::Settings,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct TextOfANode {
    pub text: String,
    pub size: f32,
    pub color: Option<Color>,
    pub is_bold: bool,
    pub is_in_the_font_of_the_terminal: bool,
    pub align: TextAlign,
    pub name_of: Option<TabNumber>,
    pub is_the_find_field: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum NodeKind {
    Row,
    Column,
    Scroll,
    Text(TextOfANode),
    TurningSign { size: f32, color: Option<Color> },
    Place(PlaceName),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Borders {
    pub around: Option<Color>,
    pub top: Option<Color>,
    pub bottom: Option<Color>,
    pub left: Option<Color>,
    pub right: Option<Color>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Style {
    pub width: Option<Length>,
    pub height: Option<Length>,
    pub grow: Option<f32>,
    pub background: Option<Color>,
    pub hover_background: Option<Color>,
    pub pressed_background: Option<Color>,
    pub focus_border: Option<Color>,
    pub borders: Borders,
    pub padding: f32,
    pub gap: f32,
    pub align: Align,
    pub radius: f32,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub style: Style,
    pub on_click: Option<Order>,
    pub on_double_click: Option<Order>,
    pub on_secondary_click: Option<Order>,
    pub moves_tab: Option<TabNumber>,
    pub label: Option<String>,
    pub children: Vec<usize>,
}

impl Node {
    #[must_use]
    pub fn of(kind: NodeKind) -> Self {
        Self {
            kind,
            style: Style::default(),
            on_click: None,
            on_double_click: None,
            on_secondary_click: None,
            moves_tab: None,
            label: None,
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn place(&self) -> Option<PlaceName> {
        match self.kind {
            NodeKind::Place(place) => Some(place),
            NodeKind::Row
            | NodeKind::Column
            | NodeKind::Scroll
            | NodeKind::Text(_)
            | NodeKind::TurningSign { .. } => None,
        }
    }

    #[must_use]
    pub fn text(&self) -> Option<&TextOfANode> {
        match &self.kind {
            NodeKind::Text(text) => Some(text),
            NodeKind::Row
            | NodeKind::Column
            | NodeKind::Scroll
            | NodeKind::TurningSign { .. }
            | NodeKind::Place(_) => None,
        }
    }

    #[must_use]
    pub fn name_of(&self) -> Option<TabNumber> {
        self.text()?.name_of
    }

    #[must_use]
    pub fn is_the_find_field(&self) -> bool {
        self.text().is_some_and(|text| text.is_the_find_field)
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Tree {
    pub(crate) nodes: Vec<Node>,
}

impl Tree {
    pub const ROOT: usize = 0;

    #[must_use]
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    #[must_use]
    pub fn node(&self, number: usize) -> Option<&Node> {
        self.nodes.get(number)
    }

    #[must_use]
    pub(crate) fn parent_of(&self, number: usize) -> Option<usize> {
        let mut nodes = self.nodes.iter();
        nodes.position(|node| node.children.contains(&number))
    }

    #[must_use]
    pub fn with_all_below(&self, number: usize) -> Vec<usize> {
        let mut in_their_order = Vec::new();
        let mut left = vec![number];
        while let Some(number) = left.pop() {
            in_their_order.push(number);
            let children = self.node(number).map(|node| &node.children);
            left.extend(children.into_iter().flatten().rev());
        }
        in_their_order
    }

    #[must_use]
    pub fn count_of(&self, place: PlaceName) -> usize {
        self.nodes
            .iter()
            .filter(|node| node.place() == Some(place))
            .count()
    }

    #[must_use]
    pub fn count_of_find_fields(&self) -> usize {
        self.nodes
            .iter()
            .filter(|node| node.is_the_find_field())
            .count()
    }

    #[must_use]
    pub fn has_the_drawer_under_the_agent_terminal(&self) -> bool {
        let mut columns = self
            .nodes
            .iter()
            .filter(|node| node.kind == NodeKind::Column);
        columns.any(|column| {
            let stands_at = |place: PlaceName| {
                let mut children = column.children.iter();
                children.position(|child| self.node(*child).and_then(Node::place) == Some(place))
            };
            let agent_terminal = stands_at(PlaceName::AgentTerminal);
            agent_terminal.is_some() && agent_terminal < stands_at(PlaceName::Drawer)
        })
    }

    #[must_use]
    pub fn shows_the_name_of(&self, tab: TabNumber) -> bool {
        self.nodes.iter().any(|node| node.name_of() == Some(tab))
    }

    #[must_use]
    pub fn of_the_terminals_alone() -> Self {
        let place = |name: PlaceName| Node::of(NodeKind::Place(name));
        let agent = Node {
            style: Style {
                grow: Some(1.0),
                ..Style::default()
            },
            ..place(PlaceName::AgentTerminal)
        };
        let drawer = Node {
            style: Style {
                height: Some(Length::Percent(40.0)),
                ..Style::default()
            },
            ..place(PlaceName::Drawer)
        };
        let column = Node {
            children: vec![1, 2],
            ..Node::of(NodeKind::Column)
        };
        Self {
            nodes: vec![column, agent, drawer],
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Trees {
    pub window: Tree,
    pub tab_bar: Option<Tree>,
    pub agent_list: Option<Tree>,
    pub find_bar: Option<Tree>,
    pub settings: Option<Tree>,
    pub first_start: Option<Tree>,
    pub command_palette: Option<Tree>,
}

impl Default for Trees {
    fn default() -> Self {
        Self {
            window: Tree::of_the_terminals_alone(),
            tab_bar: None,
            agent_list: None,
            find_bar: None,
            settings: None,
            first_start: None,
            command_palette: None,
        }
    }
}

impl Trees {
    #[must_use]
    pub fn of(&self, part: PartName) -> Option<&Tree> {
        match part {
            PartName::Window => Some(&self.window),
            PartName::TabBar => self.tab_bar.as_ref(),
            PartName::AgentList => self.agent_list.as_ref(),
            PartName::FindBar => self.find_bar.as_ref(),
            PartName::Settings => self.settings.as_ref(),
            PartName::FirstStart => self.first_start.as_ref(),
            PartName::CommandPalette => self.command_palette.as_ref(),
        }
    }

    pub fn put(&mut self, part: PartName, tree: Option<Tree>) {
        match part {
            PartName::Window => self.window = tree.unwrap_or_else(Tree::of_the_terminals_alone),
            PartName::TabBar => self.tab_bar = tree,
            PartName::AgentList => self.agent_list = tree,
            PartName::FindBar => self.find_bar = tree,
            PartName::Settings => self.settings = tree,
            PartName::FirstStart => self.first_start = tree,
            PartName::CommandPalette => self.command_palette = tree,
        }
    }

    #[must_use]
    pub fn is_shown(&self, part: PartName) -> bool {
        match part {
            PartName::Window => true,
            PartName::TabBar => self.window.count_of(PlaceName::TabBar) > 0,
            PartName::AgentList => self.window.count_of(PlaceName::AgentList) > 0,
            PartName::FindBar => self.find_bar.is_some(),
            PartName::Settings => self.settings.is_some(),
            PartName::FirstStart => self.first_start.is_some(),
            PartName::CommandPalette => self.command_palette.is_some(),
        }
    }

    #[must_use]
    pub fn shows_the_name_of(&self, tab: TabNumber) -> bool {
        [PartName::Window, PartName::TabBar, PartName::AgentList]
            .into_iter()
            .filter(|part| self.is_shown(*part))
            .filter_map(|part| self.of(part))
            .any(|tree| tree.shows_the_name_of(tab))
    }
}
