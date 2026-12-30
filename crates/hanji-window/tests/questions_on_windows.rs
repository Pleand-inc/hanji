#![cfg(windows)]
#![cfg(test)]

#[path = "program_on_windows/front.rs"]
mod front;
#[path = "program_on_windows/orders.rs"]
mod orders;
#[path = "program_on_windows/stage.rs"]
mod stage;
#[path = "program_on_windows/windows_of_a_process.rs"]
mod windows_of_a_process;

use std::thread::{self, JoinHandle};
use std::time::Duration;

use hanji_configuration::pipe::order::{Act, Order};
use winsafe::prelude::*;
use winsafe::{AtomStr, HWND, gui};

use front::{alone_at_the_keyboard, come_to_the_front};
use orders::send;
use stage::wait_until;

const CLASS_OF_A_QUESTION: &str = "Credential Dialog Xaml Host";
const LONGER_THAN_A_FEW_LOOKS: Duration = Duration::from_millis(700);

struct QuestionOfWindows {
    window: gui::WindowMain,
    thread: Option<JoinHandle<()>>,
}

impl QuestionOfWindows {
    fn opened() -> Self {
        let window = gui::WindowMain::new(gui::WindowMainOpts {
            class_name: CLASS_OF_A_QUESTION,
            title: "a question of a test",
            ..Default::default()
        });
        let shown = window.clone();
        let thread = thread::spawn(move || {
            shown.run_main(None).unwrap();
        });
        assert!(wait_until(|| {
            HWND::FindWindow(Some(AtomStr::from_str(CLASS_OF_A_QUESTION)), None)
                .unwrap_or_default()
                .is_some_and(|window| window.IsWindowVisible())
        }));
        Self {
            window,
            thread: Some(thread),
        }
    }

    fn is_in_front(&self) -> bool {
        HWND::GetForegroundWindow().as_ref() == Some(self.window.hwnd())
    }

    fn stays_behind(&self) -> bool {
        thread::sleep(LONGER_THAN_A_FEW_LOOKS);
        !self.is_in_front()
    }
}

impl Drop for QuestionOfWindows {
    fn drop(&mut self) {
        self.window.close();
        if let Some(thread) = self.thread.take() {
            thread.join().unwrap_or_default();
        }
    }
}

#[test]
fn a_question_of_windows_is_brought_to_the_front_once_while_the_app_asks_and_not_before() {
    alone_at_the_keyboard("question", |stage| {
        let question = QuestionOfWindows::opened();
        come_to_the_front(stage);
        assert!(question.stays_behind());

        send(stage, &Order::Act(Act::BringQuestionsToTheFront));
        assert!(wait_until(|| question.is_in_front()));

        come_to_the_front(stage);
        assert!(question.stays_behind());
    });
}

#[test]
fn a_question_that_opens_after_the_app_asked_is_left_where_it_is() {
    alone_at_the_keyboard("question-after", |stage| {
        send(stage, &Order::Act(Act::BringQuestionsToTheFront));
        send(stage, &Order::Act(Act::LeaveQuestionsWhereTheyAre));
        let question = QuestionOfWindows::opened();
        come_to_the_front(stage);
        assert!(question.stays_behind());
    });
}
