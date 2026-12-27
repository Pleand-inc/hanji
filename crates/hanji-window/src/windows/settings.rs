use hanji_configuration::pipe::told::Appearance;
use winsafe::{GetDoubleClickTime, HKEY, RegistryValue, co};

const KEY_OF_THE_APPEARANCE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const VALUE_OF_THE_APPEARANCE: &str = "AppsUseLightTheme";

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
