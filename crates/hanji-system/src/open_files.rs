use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct OpenFiles {
    pub soft: Option<u64>,
    pub hard: Option<u64>,
}

impl OpenFiles {
    #[must_use]
    pub fn raised_to(self, wanted: u64) -> Self {
        let reachable = self.hard.map_or(wanted, |hard| hard.min(wanted));
        Self {
            soft: self.soft.map(|soft| soft.max(reachable)),
            hard: self.hard,
        }
    }
}
