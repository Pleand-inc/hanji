use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_configuration::pipe::order::Order;

use crate::session::Session;

impl Session {
    pub(super) fn tell_the_other_window(&mut self, configuration: ConfigurationOfAWindow) {
        self.orders.push(Order::TellTheOtherWindow(configuration));
    }

    pub(super) fn choose_the_default_in_both_windows(&mut self, is_chosen: bool) {
        self.configuration.runtime.choose_the_default(is_chosen);
        self.tell_the_other_window(if is_chosen {
            ConfigurationOfAWindow::IsTheDefault
        } else {
            ConfigurationOfAWindow::IsThatOfTheFiles
        });
    }

    pub(super) fn follow_the_other_window(&mut self, configuration: ConfigurationOfAWindow) {
        match configuration {
            ConfigurationOfAWindow::ReadsTheFilesAgain => {
                self.configuration.read_as_the_other_window_does(self.now);
            }
            ConfigurationOfAWindow::IsTheDefault => {
                self.configuration.runtime.choose_the_default(true);
            }
            ConfigurationOfAWindow::IsThatOfTheFiles => {
                self.configuration.runtime.choose_the_default(false);
            }
        }
    }
}
