#![cfg(test)]

use winsafe::{EnumWindows, HWND};

use crate::powershell::lines_of_powershell;
use crate::stage::wait_until;

const CLASS_OF_A_BOX_OF_INNO_SETUP: &str = "TTaskDialogForm";
const MESSAGE_THAT_GIVES_A_TEXT: u32 = 0x0D;
const MESSAGE_THAT_PRESSES_A_BUTTON: u32 = 0xF5;
const MOST_LETTERS_OF_A_TEXT: usize = 1_000;

struct Part {
    window: HWND,
    text: String,
}

pub struct BoxOnTheScreen {
    window: HWND,
    parts: Vec<Part>,
}

fn box_on_the_screen() -> Option<HWND> {
    let mut found = None;
    EnumWindows(|window| {
        let class = window.GetClassName().unwrap_or_default();
        if window.IsWindowVisible() && class == CLASS_OF_A_BOX_OF_INNO_SETUP {
            found = Some(window);
        }
        true
    })
    .unwrap();
    found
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
         foreach ($part in {}) {{ \
         $text = New-Object System.Text.StringBuilder {MOST_LETTERS_OF_A_TEXT}; \
         [void]$user::SendMessage([IntPtr]$part, {MESSAGE_THAT_GIVES_A_TEXT}, [IntPtr]{MOST_LETTERS_OF_A_TEXT}, $text); \
         \"$text\" }}",
        handles.join(", ")
    ));
    assert_eq!(texts.len(), windows.len(), "{texts:?}");
    let parts = windows.into_iter().zip(texts);
    parts.map(|(window, text)| Part { window, text }).collect()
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
    pub fn awaited() -> Self {
        let mut found = None;
        wait_until("a box of Inno Setup", || {
            found = box_on_the_screen();
            found.is_some()
        });
        let window = found.unwrap();
        Self {
            parts: parts_of(&window),
            window,
        }
    }

    pub fn texts(&self) -> Vec<&str> {
        self.parts.iter().map(|part| part.text.as_str()).collect()
    }

    pub fn gets_the_answer(&self, answer: &str) {
        let button = self.parts.iter().find(|part| part.text == answer);
        let button = button.unwrap_or_else(|| panic!("no button is {answer}: {:?}", self.texts()));
        wait_until("the end of the box", || {
            press(&button.window);
            !self.window.IsWindow()
        });
    }
}
