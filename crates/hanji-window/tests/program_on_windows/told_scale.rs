#![cfg(test)]

use std::process::Command;

use hanji_configuration::pipe::told::WindowState;

use super::stage::Stage;

const WM_DPICHANGED: u32 = 0x02E0;
const DOTS_OF_AN_INCH_AT_150_PERCENT: u32 = 144;

pub fn tell_a_scale_of_150_percent(stage: &Stage) -> WindowState {
    let both_ways = DOTS_OF_AN_INCH_AT_150_PERCENT << 16 | DOTS_OF_AN_INCH_AT_150_PERCENT;
    let script = format!(
        "$user = Add-Type -PassThru -Name User -Namespace Tests -MemberDefinition \
         '[DllImport(\"user32.dll\")] public static extern IntPtr SendMessageW(\
         IntPtr window, uint number, IntPtr first, int[] rectangle);'; \
         $window = (Get-Process -Id {process}).MainWindowHandle; \
         $user::SendMessageW($window, {WM_DPICHANGED}, [IntPtr]{both_ways}, \
         [int[]](0, 0, 600, 450))",
        process = stage.hanji.id()
    );
    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    stage.last_state(|state| state.scale.to_bits() == 1.5_f32.to_bits())
}
