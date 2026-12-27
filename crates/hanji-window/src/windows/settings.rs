use hanji_configuration::pipe::told::Appearance;
use winsafe::{GetDoubleClickTime, GetSystemMetrics, HKEY, RegistryValue, co};

use crate::presses::{AreaOfADoubleClick, DoubleClick};
use crate::wheel::Notch;

const KEY_OF_THE_APPEARANCE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const VALUE_OF_THE_APPEARANCE: &str = "AppsUseLightTheme";
const KEY_OF_THE_WHEEL: &str = r"Control Panel\Desktop";
const VALUE_OF_THE_WHEEL: &str = "WheelScrollLines";

#[must_use]
pub fn appearance() -> Appearance {
    let value = HKEY::CURRENT_USER.RegGetValue(
        Some(KEY_OF_THE_APPEARANCE),
        Some(VALUE_OF_THE_APPEARANCE),
        co::RRF::RT_REG_DWORD,
    );
    match value {
        Ok(RegistryValue::Dword(0)) => Appearance::Dark,
        Ok(_) | Err(_) => Appearance::Light,
    }
}

#[must_use]
pub fn milliseconds_of_a_double_click() -> u32 {
    GetDoubleClickTime()
}

#[must_use]
pub fn double_click() -> DoubleClick {
    DoubleClick {
        milliseconds: milliseconds_of_a_double_click(),
        area: AreaOfADoubleClick {
            width: GetSystemMetrics(co::SM::CXDOUBLECLK),
            height: GetSystemMetrics(co::SM::CYDOUBLECLK),
        },
    }
}

#[must_use]
pub fn notch() -> Notch {
    let value = HKEY::CURRENT_USER.RegGetValue(
        Some(KEY_OF_THE_WHEEL),
        Some(VALUE_OF_THE_WHEEL),
        co::RRF::RT_REG_SZ,
    );
    match value {
        Ok(RegistryValue::Sz(lines)) => {
            Notch::read(lines.trim_end_matches('\0')).unwrap_or_default()
        }
        Ok(_) | Err(_) => Notch::default(),
    }
}
