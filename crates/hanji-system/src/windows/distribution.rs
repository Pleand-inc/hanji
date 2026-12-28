use winsafe::{HKEY, RegistryValue, co};

const DISTRIBUTIONS: &str = r"Software\Microsoft\Windows\CurrentVersion\Lxss";
const KEY_OF_THE_DEFAULT_ONE: &str = "DefaultDistribution";
const NAME: &str = "DistributionName";

fn text_of_the_user(key: &str, value: &str) -> Option<String> {
    let read = HKEY::CURRENT_USER.RegGetValue(Some(key), Some(value), co::RRF::RT_REG_SZ);
    match read {
        Ok(RegistryValue::Sz(text)) => {
            Some(text.trim_end_matches('\0').to_owned()).filter(|text| !text.is_empty())
        }
        Ok(_) | Err(_) => None,
    }
}

pub fn default_distribution() -> Option<String> {
    let key = text_of_the_user(DISTRIBUTIONS, KEY_OF_THE_DEFAULT_ONE)?;
    text_of_the_user(&format!(r"{DISTRIBUTIONS}\{key}"), NAME)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_that_the_registry_lacks_gives_no_text() {
        assert_eq!(text_of_the_user(r"Software\hanji\no-such-key", NAME), None);
    }

    #[test]
    fn a_value_that_a_key_lacks_gives_no_text() {
        assert_eq!(
            text_of_the_user("Environment", "no-such-value-of-hanji"),
            None
        );
    }
}
