use std::ops::Range;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Run<Look> {
    pub look: Look,
    pub columns: Range<u16>,
}

impl<Look> Run<Look> {
    pub fn count(&self) -> u16 {
        self.columns.end.saturating_sub(self.columns.start)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Runs<Look> {
    runs: Vec<Run<Look>>,
}

impl<Look: PartialEq> Runs<Look> {
    pub fn new() -> Self {
        Self { runs: Vec::new() }
    }

    pub fn add(&mut self, look: Look, columns: Range<u16>) {
        match self.runs.last_mut() {
            Some(last) if last.look == look && last.columns.end == columns.start => {
                last.columns.end = columns.end;
            }
            Some(_) | None => self.runs.push(Run { look, columns }),
        }
    }

    pub fn into_runs(self) -> Vec<Run<Look>> {
        self.runs
    }
}

#[cfg(test)]
mod tests {
    use super::{Run, Runs};

    #[test]
    fn neighbours_of_one_look_are_one_run() {
        let mut runs = Runs::new();
        runs.add('a', 0..1);
        runs.add('a', 1..3);
        runs.add('b', 3..4);
        runs.add('b', 5..6);
        let expected = [('a', 0..3), ('b', 3..4), ('b', 5..6)];
        assert_eq!(
            runs.into_runs(),
            expected.map(|(look, columns)| Run { look, columns })
        );
    }
}
