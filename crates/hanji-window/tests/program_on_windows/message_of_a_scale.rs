#![cfg(test)]

use std::process::Command;

const WM_DPICHANGED: u32 = 0x02E0;
const DOTS_OF_AN_INCH_AT_150_PERCENT: u32 = 144;

pub fn send_a_scale_of_150_percent_to(process: u32) {
    let both_ways = DOTS_OF_AN_INCH_AT_150_PERCENT << 16 | DOTS_OF_AN_INCH_AT_150_PERCENT;
    let script = format!(
        "$user = Add-Type -PassThru -Name User -Namespace Tests -MemberDefinition \
         '[DllImport(\"user32.dll\")] public static extern IntPtr SendMessageW(\
         IntPtr window, uint number, IntPtr first, int[] rectangle);'; \
         $window = (Get-Process -Id {process}).MainWindowHandle; \
         $user::SendMessageW($window, {WM_DPICHANGED}, [IntPtr]{both_ways}, \
         [int[]](0, 0, 600, 450))"
    );
    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}
