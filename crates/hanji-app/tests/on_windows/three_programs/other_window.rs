#![cfg(test)]

use std::process::{Child, Command, Stdio};

use super::person::bring_to_the_front;
use crate::stage::wait_until;
use crate::windows_of_a_process::visible_windows_of;

const SHOWS_A_RED_WINDOW_BESIDE_THE_LIST: &str = "Add-Type -AssemblyName System.Windows.Forms; \
    $form = New-Object System.Windows.Forms.Form; \
    $form.BackColor = 'Red'; \
    $form.StartPosition = 'Manual'; \
    $form.SetBounds(500, 300, 300, 200); \
    [void]$form.ShowDialog()";

pub struct OtherWindow {
    program: Child,
}

impl OtherWindow {
    pub fn in_front() -> Self {
        let program = Command::new("powershell")
            .args(["-NoProfile", "-Command", SHOWS_A_RED_WINDOW_BESIDE_THE_LIST])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let other = Self { program };
        let process = other.program.id();
        wait_until("a window of another program", || {
            !visible_windows_of(process).is_empty()
        });
        bring_to_the_front(process);
        other
    }
}

impl Drop for OtherWindow {
    fn drop(&mut self) {
        let is_ended = self.program.kill().and_then(|()| self.program.wait());
        if let Err(cause) = is_ended {
            eprintln!("the other window was left: {cause}");
        }
    }
}
