#![cfg(test)]

use winsafe::HWND;

use super::powershell::lines_of_powershell;

const MESSAGE_THAT_GIVES_THE_MENU: u32 = 0x01E1;
const BY_ITS_PLACE: u32 = 0x0400;
const GREY_OR_CHECKED: u32 = 0x9;

pub const PLAIN: u32 = 0;

pub fn lines_of_the_menu(menu: &HWND) -> Vec<(u32, String)> {
    let handle = menu.ptr().addr();
    let lines = lines_of_powershell(&format!(
        "$user = Add-Type -PassThru -Name User -Namespace Tests -MemberDefinition \
         '[DllImport(\"user32.dll\")] \
         public static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr first, IntPtr second); \
         [DllImport(\"user32.dll\")] public static extern int GetMenuItemCount(IntPtr menu); \
         [DllImport(\"user32.dll\")] public static extern uint GetMenuState(IntPtr menu, uint place, uint by); \
         [DllImport(\"user32.dll\", CharSet = CharSet.Unicode)] \
         public static extern int GetMenuString(IntPtr menu, uint place, System.Text.StringBuilder text, int most, uint by);'; \
         $menu = $user::SendMessage([IntPtr]{handle}, {MESSAGE_THAT_GIVES_THE_MENU}, [IntPtr]::Zero, [IntPtr]::Zero); \
         for ($place = 0; $place -lt $user::GetMenuItemCount($menu); $place++) {{ \
         $text = New-Object System.Text.StringBuilder 100; \
         [void]$user::GetMenuString($menu, $place, $text, 100, {BY_ITS_PLACE}); \
         \"$($user::GetMenuState($menu, $place, {BY_ITS_PLACE}) -band {GREY_OR_CHECKED}) $text\" }}"
    ));
    lines
        .iter()
        .map(|line| {
            let (state, text) = line.split_once(' ').unwrap();
            (state.parse().unwrap(), text.to_owned())
        })
        .collect()
}
