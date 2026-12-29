#![cfg(test)]

use crate::stage::answer_of_powershell;

const SAYS_WHETHER_THE_CONTENT_IS_SHOWN: &str = "Add-Type -AssemblyName System.Windows.Forms; \
    [System.Windows.Forms.SystemInformation]::DragFullWindows";

pub struct ContentOfDraggedWindows {
    was_shown: bool,
}

fn show(is_shown: bool) -> String {
    let number = u8::from(is_shown);
    answer_of_powershell(&format!(
        "$user = Add-Type -PassThru -Name User -Namespace Tests -MemberDefinition \
         '[DllImport(\"user32.dll\")] public static extern bool SystemParametersInfo(\
         uint action, uint shown, IntPtr nothing, uint told);'; \
         $user::SystemParametersInfo(0x25, {number}, [IntPtr]::Zero, 2)"
    ))
}

impl ContentOfDraggedWindows {
    pub fn shown_for_now() -> Self {
        let was_shown = answer_of_powershell(SAYS_WHETHER_THE_CONTENT_IS_SHOWN) == "True";
        let content = Self { was_shown };
        assert_eq!(show(true), "True");
        content
    }
}

impl Drop for ContentOfDraggedWindows {
    fn drop(&mut self) {
        if !self.was_shown {
            show(false);
        }
    }
}
