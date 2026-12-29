use std::sync::mpsc::{self, Receiver, Sender};

use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;

const DEFAULT_CONFIGURATION: &str = "--default-configuration";
const QUICK_TERMINAL: &str = "--quick-terminal";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WindowOfHanji {
    Main,
    QuickTerminal,
}

pub struct OtherWindow {
    is_the_default_in_force: bool,
    to_it: Sender<ConfigurationOfAWindow>,
    from_it: Receiver<ConfigurationOfAWindow>,
}

impl OtherWindow {
    #[must_use]
    pub fn of_each_of_both(arguments: &[String]) -> [Self; 2] {
        let is_the_default_in_force = arguments.iter().any(|word| word == DEFAULT_CONFIGURATION);
        let (to_the_one, from_the_other) = mpsc::channel();
        let (to_the_other, from_the_one) = mpsc::channel();
        [(to_the_other, from_the_other), (to_the_one, from_the_one)].map(|(to_it, from_it)| Self {
            is_the_default_in_force,
            to_it,
            from_it,
        })
    }

    pub fn tell(&mut self, configuration: ConfigurationOfAWindow) {
        self.note(configuration);
        self.to_it.send(configuration).unwrap_or_else(drop);
    }

    pub fn told(&mut self) -> Option<ConfigurationOfAWindow> {
        let configuration = self.from_it.try_recv().ok()?;
        self.note(configuration);
        Some(configuration)
    }

    #[must_use]
    pub fn is_the_default_in_force(&self) -> bool {
        self.is_the_default_in_force
    }

    fn note(&mut self, configuration: ConfigurationOfAWindow) {
        match configuration {
            ConfigurationOfAWindow::ReadsTheFilesAgain => {}
            ConfigurationOfAWindow::IsTheDefault => self.is_the_default_in_force = true,
            ConfigurationOfAWindow::IsThatOfTheFiles => self.is_the_default_in_force = false,
        }
    }
}

#[must_use]
pub fn arguments_of_the_quick_terminal(
    arguments: &[String],
    is_the_default_in_force: bool,
) -> Vec<String> {
    let of_hanji = arguments
        .iter()
        .map(String::as_str)
        .filter(|word| *word != DEFAULT_CONFIGURATION);
    let default = is_the_default_in_force.then_some(DEFAULT_CONFIGURATION);
    of_hanji
        .chain([QUICK_TERMINAL])
        .chain(default)
        .map(str::to_owned)
        .collect()
}
