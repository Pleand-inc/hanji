pub const MOST_POINTS: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Points {
    points: [char; MOST_POINTS],
    count: usize,
}

impl Points {
    #[must_use]
    pub fn of(points: &[char]) -> Self {
        let mut kept = Self::default();
        for point in points {
            kept.push(*point);
        }
        kept
    }

    pub fn push(&mut self, point: char) {
        if let Some(place) = self.points.get_mut(self.count) {
            *place = point;
            self.count += 1;
        }
    }

    #[must_use]
    pub fn as_slice(&self) -> &[char] {
        self.points.get(..self.count).unwrap_or(&self.points)
    }
}
