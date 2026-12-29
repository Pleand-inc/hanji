use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::picture::Picture;
use hanji_configuration::pipe::told::Answer;

#[derive(Debug, Default)]
pub struct Frames {
    last_number: u32,
    is_visible: bool,
    waiting: Option<u32>,
    sent: Option<Picture>,
}

impl Frames {
    pub fn note_whether_the_window_is_visible(&mut self, is_visible: bool) {
        if !is_visible {
            self.sent = None;
        }
        self.is_visible = is_visible;
    }

    pub fn note_what_was_drawn(&mut self, answer: Answer) {
        if self.waiting == Some(answer.number) {
            self.waiting = None;
        }
    }

    #[must_use]
    pub fn is_visible(&self) -> bool {
        self.is_visible
    }

    #[must_use]
    pub fn takes_a_picture(&self) -> bool {
        self.is_visible && self.waiting.is_none()
    }

    pub fn order_for(&mut self, picture: Picture) -> Option<Order> {
        if !self.takes_a_picture() || self.sent.as_ref() == Some(&picture) {
            return None;
        }
        self.last_number = self.last_number.wrapping_add(1);
        self.waiting = Some(self.last_number);
        self.sent = Some(picture.clone());
        Some(Order::Draw {
            number: self.last_number,
            picture,
        })
    }
}
