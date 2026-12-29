#![cfg(test)]

use winsafe::{EnumWindows, HWND};

use crate::powershell::lines_of_powershell;
use crate::stage::wait_until;

const CLASS_OF_A_BOX: &str = "#32770";
const NAME_OF_THE_PROGRAM: &str = "hanji";
const FINDS_ITS_PARTS: &str = "Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes; \
     $parts = [Windows.Automation.AutomationElement]::FromHandle([IntPtr]HANDLE).FindAll(\
     [Windows.Automation.TreeScope]::Descendants, \
     [Windows.Automation.Condition]::TrueCondition);";

pub struct BoxOnTheScreen {
    window: HWND,
    pub texts: Vec<String>,
}

fn answer_about(window: &HWND, script: &str) -> Vec<String> {
    let handle = window.ptr().addr().to_string();
    let finds = FINDS_ITS_PARTS.replace("HANDLE", &handle);
    lines_of_powershell(&format!("{finds} {script}"))
}

fn boxes() -> Vec<HWND> {
    let mut boxes = Vec::new();
    EnumWindows(|window| {
        let class = window.GetClassName().unwrap_or_default();
        if window.IsWindowVisible() && class == CLASS_OF_A_BOX {
            boxes.push(window);
        }
        true
    })
    .unwrap();
    boxes
}

fn box_of_hanji() -> Option<BoxOnTheScreen> {
    boxes().into_iter().find_map(|window| {
        let texts = answer_about(&window, "$parts | ForEach-Object { $_.Current.Name }");
        let mut lines = texts.iter();
        lines
            .any(|text| text.contains(NAME_OF_THE_PROGRAM))
            .then_some(BoxOnTheScreen { window, texts })
    })
}

impl BoxOnTheScreen {
    pub fn awaited() -> Self {
        let mut found = None;
        wait_until("a box of hanji", || {
            found = box_of_hanji();
            found.is_some()
        });
        found.unwrap()
    }

    pub fn says(&self, text: &str) -> bool {
        self.texts.iter().any(|line| line == text)
    }

    pub fn gets_the_answer(self, button: &str) {
        let press = format!(
            "$button = $parts | Where-Object {{ $_.Current.Name -eq '{button}' }} \
             | Select-Object -First 1; \
             $button.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke(); \
             'pressed'"
        );
        assert_eq!(
            answer_about(&self.window, &press),
            ["pressed"],
            "{:?}",
            self.texts
        );
        wait_until("the end of the box", || !self.window.IsWindow());
    }
}
