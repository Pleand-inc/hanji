#![cfg(test)]

use winsafe::{EnumWindows, HWND};

use crate::powershell::lines_of_powershell;
use crate::stage::wait_until;

const CLASS_OF_A_BOX: &str = "#32770";
const MESSAGE_THAT_GIVES_A_TEXT: u32 = 0x0D;
const MESSAGE_THAT_PRESSES_A_BUTTON: u32 = 0xF5;
const MOST_LETTERS_OF_A_TEXT: usize = 1_000;
const MARK_BEFORE_A_TEXT: &str = "text:";

struct Part {
    window: HWND,
    text: String,
}

pub struct BoxOnTheScreen {
    window: HWND,
    parts: Vec<Part>,
}

fn boxes_on_the_screen() -> Vec<BoxOnTheScreen> {
    let mut windows = Vec::new();
    EnumWindows(|window| {
        let class = window.GetClassName().unwrap_or_default();
        if window.IsWindowVisible() && class == CLASS_OF_A_BOX {
            windows.push(window);
        }
        true
    })
    .unwrap();
    windows
        .into_iter()
        .map(|window| BoxOnTheScreen {
            parts: parts_of(&window),
            window,
        })
        .collect()
}

fn parts_of(window: &HWND) -> Vec<Part> {
    let mut windows = Vec::new();
    window.EnumChildWindows(|part| {
        windows.push(part);
        true
    });
    let handles: Vec<String> = windows
        .iter()
        .map(|part| part.ptr().addr().to_string())
        .collect();
    let texts = lines_of_powershell(&format!(
        "$user = Add-Type -PassThru -Name User -Namespace Tests -MemberDefinition \
         '[DllImport(\"user32.dll\", CharSet = CharSet.Unicode)] \
         public static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr most, System.Text.StringBuilder text);'; \
         foreach ($part in @({})) {{ \
         $text = New-Object System.Text.StringBuilder {MOST_LETTERS_OF_A_TEXT}; \
         [void]$user::SendMessage([IntPtr]$part, {MESSAGE_THAT_GIVES_A_TEXT}, [IntPtr]{MOST_LETTERS_OF_A_TEXT}, $text); \
         \"{MARK_BEFORE_A_TEXT}$text\" }}",
        handles.join(", ")
    ));
    let texts = texts
        .iter()
        .filter_map(|line| line.strip_prefix(MARK_BEFORE_A_TEXT));
    let parts = windows.into_iter().zip(texts);
    parts
        .map(|(window, text)| Part {
            window,
            text: text.to_owned(),
        })
        .collect()
}

fn press(button: &HWND) {
    let handle = button.ptr().addr();
    lines_of_powershell(&format!(
        "$user = Add-Type -PassThru -Name User -Namespace Tests -MemberDefinition \
         '[DllImport(\"user32.dll\")] \
         public static extern bool PostMessage(IntPtr window, uint message, IntPtr first, IntPtr second);'; \
         [void]$user::PostMessage([IntPtr]{handle}, {MESSAGE_THAT_PRESSES_A_BUTTON}, [IntPtr]::Zero, [IntPtr]::Zero)"
    ));
}

impl BoxOnTheScreen {
    pub fn that_says(text: &str) -> Self {
        let mut found = None;
        wait_until(text, || {
            found = boxes_on_the_screen()
                .into_iter()
                .find(|shown| shown.part_with(text).is_some());
            found.is_some()
        });
        found.unwrap()
    }

    fn part_with(&self, text: &str) -> Option<&Part> {
        self.parts.iter().find(|part| part.text == text)
    }

    pub fn gets_the_answer(&self, answer: &str) {
        let button = &self.part_with(answer).unwrap().window;
        wait_until("the end of the box", || {
            press(button);
            !self.window.IsWindow()
        });
    }
}
