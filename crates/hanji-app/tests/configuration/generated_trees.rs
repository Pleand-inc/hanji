#![cfg(test)]

const TERMINALS: &str = "terminals";
const TERMINALS_FROM_THE_TOP: [&str; 2] = ["agent-terminal", "drawer"];
const PLACES: [&str; 3] = ["tab-bar", "agent-list", TERMINALS];
const DEPTH: u16 = 4;

#[derive(Debug)]
struct Draws {
    state: u64,
}

impl Draws {
    fn below(&mut self, bound: u16) -> u16 {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        u16::try_from((self.state >> 33) % u64::from(bound)).unwrap()
    }

    fn one_time_in(&mut self, times: u16) -> bool {
        self.below(times) == 0
    }

    fn one_of(&mut self, texts: &[&'static str]) -> &'static str {
        let count = u16::try_from(texts.len()).unwrap();
        texts[usize::from(self.below(count))]
    }
}

#[derive(Debug)]
struct Manner {
    along: &'static str,
    across: &'static str,
    has_a_gap: bool,
    is_aligned: bool,
    most_percent: u16,
}

#[derive(Debug)]
pub struct Generator {
    draws: Draws,
    places: Vec<&'static str>,
}

fn part(name: &str, node: &str) -> String {
    format!("(define-part :{name} (lambda (view) {node}))\n")
}

impl Generator {
    pub fn of(seed: u64) -> Self {
        Self {
            draws: Draws { state: seed },
            places: Vec::new(),
        }
    }

    pub fn parts_with_any_sizes(&mut self) -> String {
        let mut parts = String::new();
        for name in ["tab-bar", "agent-list"] {
            let node = self.any_node(DEPTH - 1);
            parts.push_str(&part(name, &node));
        }
        self.places = PLACES.to_vec();
        let mut children = vec![self.any_node(DEPTH - 1), self.any_node(DEPTH - 1)];
        while !self.places.is_empty() {
            children.push(self.a_place());
        }
        let direction = self.draws.one_of(&["row", "column"]);
        let window = self.any_box(direction, &children);
        parts + &part("window", &window)
    }

    pub fn parts_whose_children_fit(&mut self) -> String {
        let mut parts = String::new();
        for name in ["tab-bar", "agent-list"] {
            let node = self.box_with_children_that_fit(DEPTH - 1, "");
            parts.push_str(&part(name, &node));
        }
        self.places = PLACES.to_vec();
        let direction = self.draws.one_of(&["row", "column"]);
        let count = 2 + u16::try_from(PLACES.len()).unwrap();
        let (manner, properties) = self.manner(direction, count);
        let mut children = Vec::new();
        for _ in 0..2 {
            let lengths = self.lengths_that_fit(&manner);
            children.push(self.box_with_children_that_fit(DEPTH - 1, &lengths));
        }
        for _ in PLACES {
            let lengths = self.lengths_that_fit(&manner);
            children.push(self.place_that_fits(&lengths));
        }
        let window = format!("({direction}{properties} {})", children.join(" "));
        parts + &part("window", &window)
    }

    fn any_node(&mut self, depth: u16) -> String {
        let kinds = if depth == 0 { 3 } else { 6 };
        match self.draws.below(kinds) {
            0 => {
                let lengths = self.any_lengths();
                let size = 6 + self.draws.below(67);
                format!("(text{lengths} :size {size} \"claude\")")
            }
            1 => {
                let lengths = self.any_lengths();
                let size = 6 + self.draws.below(67);
                format!("(turning-sign{lengths} :size {size})")
            }
            2 => self.a_place(),
            _ => {
                let kind = self.draws.one_of(&["row", "column", "scroll"]);
                let mut children = Vec::new();
                for _ in 0..self.draws.below(5) {
                    children.push(self.any_node(depth - 1));
                }
                self.any_box(kind, &children)
            }
        }
    }

    fn a_place(&mut self) -> String {
        let kind = self.place_that_is_left();
        if kind == TERMINALS {
            let children = TERMINALS_FROM_THE_TOP.map(|terminal| {
                let lengths = self.any_lengths();
                format!("({terminal}{lengths})")
            });
            return self.any_box("column", &children);
        }
        let lengths = self.any_lengths();
        format!("({kind}{lengths})")
    }

    fn place_that_fits(&mut self, lengths: &str) -> String {
        let kind = self.place_that_is_left();
        if kind == TERMINALS {
            let (manner, properties) = self.manner("column", 2);
            let children = TERMINALS_FROM_THE_TOP.map(|terminal| {
                let lengths = self.lengths_that_fit(&manner);
                format!("({terminal}{lengths})")
            });
            return format!("(column{lengths}{properties} {})", children.join(" "));
        }
        format!("({kind}{lengths})")
    }

    fn place_that_is_left(&mut self) -> &'static str {
        if self.places.is_empty() {
            return "row";
        }
        let count = u16::try_from(self.places.len()).unwrap();
        self.places.remove(usize::from(self.draws.below(count)))
    }

    fn any_box(&mut self, kind: &str, children: &[String]) -> String {
        let mut properties = vec![self.any_lengths()];
        if self.draws.one_time_in(2) {
            properties.push(format!(" :padding {}", self.draws.below(40)));
        }
        if self.draws.one_time_in(2) {
            properties.push(format!(" :gap {}", self.draws.below(20)));
        }
        if self.draws.one_time_in(2) {
            properties.push(self.any_alignment());
        }
        format!("({kind}{} {})", properties.concat(), children.join(" "))
    }

    fn any_lengths(&mut self) -> String {
        let mut lengths = Vec::new();
        for name in ["width", "height"] {
            match self.draws.below(4) {
                0 => lengths.push(format!(" :{name} {}", self.draws.below(600))),
                1 => lengths.push(self.any_percent(name)),
                _ => {}
            }
        }
        if self.draws.one_time_in(3) {
            lengths.push(format!(" :grow {}", self.draws.below(5)));
        }
        lengths.concat()
    }

    fn any_percent(&mut self, name: &str) -> String {
        format!(" :{name} (percent {})", self.draws.below(101))
    }

    fn any_alignment(&mut self) -> String {
        let align = self.draws.one_of(&["start", "center", "end", "stretch"]);
        format!(" :align :{align}")
    }

    fn manner(&mut self, direction: &str, count: u16) -> (Manner, String) {
        let (along, across) = if direction == "row" {
            ("width", "height")
        } else {
            ("height", "width")
        };
        let manner = Manner {
            along,
            across,
            has_a_gap: self.draws.one_time_in(2),
            is_aligned: self.draws.one_time_in(2),
            most_percent: 100 / count,
        };
        let mut properties = vec![format!(" :padding {}", self.draws.below(20))];
        if manner.has_a_gap {
            properties.push(format!(" :gap {}", 1 + self.draws.below(20)));
        }
        if manner.is_aligned {
            properties.push(self.any_alignment());
        }
        (manner, properties.concat())
    }

    fn lengths_that_fit(&mut self, manner: &Manner) -> String {
        let along = if manner.has_a_gap || self.draws.one_time_in(2) {
            format!(" :grow {}", 1 + self.draws.below(4))
        } else {
            let percent = self.draws.below(manner.most_percent + 1);
            format!(" :{} (percent {percent})", manner.along)
        };
        let across = if manner.is_aligned || self.draws.one_time_in(2) {
            self.any_percent(manner.across)
        } else {
            String::new()
        };
        along + &across
    }

    fn box_with_children_that_fit(&mut self, depth: u16, lengths: &str) -> String {
        let direction = self.draws.one_of(&["row", "column"]);
        let count = 1 + self.draws.below(4);
        let (manner, properties) = self.manner(direction, count);
        let mut children = Vec::new();
        for _ in 0..count {
            let of_the_child = self.lengths_that_fit(&manner);
            children.push(if depth == 0 || self.draws.one_time_in(3) {
                self.leaf_that_fits(&of_the_child)
            } else {
                self.box_with_children_that_fit(depth - 1, &of_the_child)
            });
        }
        format!("({direction}{lengths}{properties} {})", children.join(" "))
    }

    fn leaf_that_fits(&mut self, lengths: &str) -> String {
        if self.draws.one_time_in(2) {
            self.place_that_fits(lengths)
        } else {
            format!("(row{lengths})")
        }
    }
}
