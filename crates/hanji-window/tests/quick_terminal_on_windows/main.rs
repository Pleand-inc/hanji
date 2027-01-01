#![cfg(windows)]
#![cfg(test)]

#[path = "../program_on_windows/buttons.rs"]
mod buttons;
#[path = "../program_on_windows/front.rs"]
mod front;
#[path = "../program_on_windows/mouse.rs"]
mod mouse;
#[path = "../program_on_windows/orders.rs"]
mod orders;
#[path = "../program_on_windows/other_program.rs"]
mod other_program;
mod quick_terminal_at_the_keyboard;
#[path = "../program_on_windows/shapes.rs"]
mod shapes;
#[path = "../program_on_windows/stage.rs"]
mod stage;
#[path = "../program_on_windows/windows_of_a_process.rs"]
mod windows_of_a_process;
