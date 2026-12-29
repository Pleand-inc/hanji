#![cfg(test)]

use hanji_configuration::pipe::told::Appearance;
use winsafe::{HKEY, RegistryValue, co};

use super::stage::Stage;

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const VALUE: &str = "AppsUseLightTheme";
const DARK: u32 = 0;
const LIGHT: u32 = 1;

struct LookOfTheApps {
    kept: u32,
}

fn write_the_look(look: u32) {
    HKEY::CURRENT_USER
        .RegSetKeyValue(Some(KEY), Some(VALUE), RegistryValue::Dword(look))
        .unwrap();
}

impl LookOfTheApps {
    fn kept() -> Self {
        let value = HKEY::CURRENT_USER.RegGetValue(Some(KEY), Some(VALUE), co::RRF::RT_REG_DWORD);
        let kept = match value {
            Ok(RegistryValue::Dword(look)) => look,
            Ok(_) | Err(_) => LIGHT,
        };
        Self { kept }
    }
}

impl Drop for LookOfTheApps {
    fn drop(&mut self) {
        write_the_look(self.kept);
    }
}

#[test]
fn a_look_of_the_apps_that_no_message_told_reaches_the_app() {
    let kept = LookOfTheApps::kept();
    let stage = Stage::open("look-of-the-apps");
    for (look, appearance) in [
        (DARK, Appearance::Dark),
        (LIGHT, Appearance::Light),
        (DARK, Appearance::Dark),
    ] {
        write_the_look(look);
        stage.last_state(|state| state.appearance == appearance);
    }
    drop(kept);
}
