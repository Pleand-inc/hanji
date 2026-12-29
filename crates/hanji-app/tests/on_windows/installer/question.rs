#![cfg(test)]

use winsafe::{EnumWindows, HWND};

use crate::powershell::lines_of_powershell;
use crate::stage::wait_until;

const CLASSES_OF_A_BOX: [&str; 2] = ["#32770", "TTaskDialogForm"];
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

fn windows_on_the_screen() -> Vec<HWND> {
    let mut windows = Vec::new();
    EnumWindows(|window| {
        if window.IsWindowVisible() {
            windows.push(window);
        }
        true
    })
    .unwrap();
    windows
}

fn is_a_box(window: &HWND) -> bool {
    let class = window.GetClassName().unwrap_or_default();
    CLASSES_OF_A_BOX.contains(&class.as_str())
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
        let mut before = Vec::new();
        wait_until("a box of Inno Setup", || {
            let now: Vec<String> = windows_on_the_screen()
                .iter()
                .map(|window| {
                    let class = window.GetClassName().unwrap_or_default();
                    let title = window.GetWindowText().unwrap_or_default();
                    format!("{class}: {title}")
                })
                .collect();
            if now != before {
                eprintln!("on the screen: {now:?}");
                before = now;
            }
            found = windows_on_the_screen()
                .into_iter()
                .filter(is_a_box)
                .map(|window| Self {
                    parts: parts_of(&window),
                    window,
                })
                .inspect(|shown| {
                    let texts: Vec<&str> =
                        shown.parts.iter().map(|part| part.text.as_str()).collect();
                    eprintln!("a box: {texts:?}");
                })
                .find(|shown| shown.parts.iter().any(|part| part.text == text));
            found.is_some()
        });
        found.unwrap()
    }

    pub fn gets_the_answer(&self, names_of_the_button: [&str; 2]) {
        let mut parts = self.parts.iter();
        let button = parts.find(|part| names_of_the_button.contains(&part.text.as_str()));
        let button = &button.unwrap().window;
        wait_until("the end of the box", || {
            press(button);
            !self.window.IsWindow()
        });
    }
}
