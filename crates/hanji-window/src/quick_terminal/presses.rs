#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Stage {
    #[default]
    Hidden,
    Asked,
    AskedAgain,
    WithTheKeyboard,
    WithoutTheKeyboard,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Order {
    Show,
    AskForTheKeyboard,
    Hide,
    HideAndGiveTheKeyboardBack,
}

#[derive(Debug, Default)]
pub struct Presses {
    stage: Stage,
}

impl Presses {
    #[must_use]
    pub fn stage(&self) -> Stage {
        self.stage
    }

    #[must_use]
    pub fn press(&mut self) -> Order {
        match self.stage {
            Stage::Hidden => {
                self.stage = Stage::Asked;
                Order::Show
            }
            Stage::WithoutTheKeyboard => {
                self.stage = Stage::AskedAgain;
                Order::AskForTheKeyboard
            }
            Stage::Asked | Stage::AskedAgain => self.hide(),
            Stage::WithTheKeyboard => self.hide_and_give_the_keyboard_back(),
        }
    }

    pub fn the_keyboard_came(&mut self) {
        if self.stage != Stage::Hidden {
            self.stage = Stage::WithTheKeyboard;
        }
    }

    #[must_use]
    pub fn the_keyboard_went(&mut self, hides_without_it: bool) -> Option<Order> {
        if self.stage != Stage::WithTheKeyboard {
            return None;
        }
        if hides_without_it {
            return Some(self.hide());
        }
        self.stage = Stage::WithoutTheKeyboard;
        None
    }

    #[must_use]
    pub fn the_keyboard_was_refused(&mut self) -> Option<Order> {
        match self.stage {
            Stage::Hidden | Stage::WithTheKeyboard | Stage::WithoutTheKeyboard => None,
            Stage::Asked => {
                self.stage = Stage::WithoutTheKeyboard;
                None
            }
            Stage::AskedAgain => Some(self.hide()),
        }
    }

    #[must_use]
    pub fn leave(&mut self) -> Option<Order> {
        match self.stage {
            Stage::Hidden => None,
            Stage::Asked | Stage::AskedAgain | Stage::WithoutTheKeyboard => Some(self.hide()),
            Stage::WithTheKeyboard => Some(self.hide_and_give_the_keyboard_back()),
        }
    }

    fn hide(&mut self) -> Order {
        self.stage = Stage::Hidden;
        Order::Hide
    }

    fn hide_and_give_the_keyboard_back(&mut self) -> Order {
        self.stage = Stage::Hidden;
        Order::HideAndGiveTheKeyboardBack
    }
}
