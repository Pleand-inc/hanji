#![cfg(test)]

use std::process::Command;

pub fn send_the_message_of_a_made_button_to(process: u32) {
    let script = format!(
        "$user = Add-Type -PassThru -Name User -Namespace Tests -MemberDefinition \
         '[DllImport(\"user32.dll\", CharSet = CharSet.Unicode)] \
         public static extern uint RegisterWindowMessageW(string name); \
         [DllImport(\"user32.dll\")] public static extern IntPtr SendMessageW(\
         IntPtr window, uint number, IntPtr first, IntPtr second);'; \
         $window = (Get-Process -Id {process}).MainWindowHandle; \
         $made = $user::RegisterWindowMessageW('TaskbarButtonCreated'); \
         $user::SendMessageW($window, $made, [IntPtr]::Zero, [IntPtr]::Zero)"
    );
    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}
