#![cfg(test)]

use hanji_catalog::catalogue::Catalogue;
use hanji_catalog::check::faults_of;
use hanji_catalog::default_configuration::DefaultConfiguration;
use hanji_configuration::shipped::{ClaudeCommands, Shipped};

use crate::json::Json;

pub const COMMITTED: &str = include_str!("../../../../catalog/catalog.json");

pub const FILE_OF_MACOS: &str = include_str!("../../../../configuration/system.scm");

pub fn committed() -> Catalogue {
    Catalogue::read(COMMITTED.as_bytes()).unwrap()
}

pub fn shipped() -> Shipped {
    Shipped::with_the_default(ClaudeCommands::reporting_through("/hanji-holder report"))
        .with_the_text("system.scm", FILE_OF_MACOS)
        .unwrap()
}

pub fn default_configuration() -> DefaultConfiguration {
    DefaultConfiguration::of(&shipped()).unwrap()
}

pub fn text_of(shipped: &Shipped, file: &str) -> String {
    let mut files = shipped.files.iter();
    files.find(|held| held.name == file).unwrap().text.clone()
}

pub fn changed(shipped: Shipped, (file, before): (&str, &str), after: &str) -> Shipped {
    let text = text_of(&shipped, file);
    assert_eq!(text.matches(before).count(), 1, "`{before}` in {file}");
    shipped
        .with_the_text(file, &text.replace(before, after))
        .unwrap()
}

pub fn shipped_with((file, before): (&str, &str), after: &str) -> Shipped {
    changed(shipped(), (file, before), after)
}

pub fn with_more(shipped: Shipped, file: &str, added: &str) -> Shipped {
    let text = format!("{}\n{added}\n", text_of(&shipped, file));
    shipped.with_the_text(file, &text).unwrap()
}

pub fn shipped_with_more(file: &str, added: &str) -> Shipped {
    with_more(shipped(), file, added)
}

pub fn catalogue_after(change: impl FnOnce(&mut Json)) -> Catalogue {
    let mut catalogue = Json::read(COMMITTED);
    change(&mut catalogue);
    Catalogue::read(&catalogue.bytes()).unwrap()
}

pub fn faults_in_the_file(bytes: &[u8], shipped: &Shipped) -> Vec<String> {
    let faults = faults_of(bytes, shipped).into_iter();
    faults.map(|fault| fault.to_string()).collect()
}

pub fn faults_with_the_default(shipped: &Shipped) -> Vec<String> {
    faults_in_the_file(COMMITTED.as_bytes(), shipped)
}

pub fn faults_after(change: impl FnOnce(&mut Json)) -> Vec<String> {
    let mut catalogue = Json::read(COMMITTED);
    change(&mut catalogue);
    faults_in_the_file(&catalogue.bytes(), &shipped())
}

pub fn faults_with(path: &str, value: &str) -> Vec<String> {
    faults_after(|catalogue| catalogue.set(path, value))
}

pub fn assert_told(faults: &[String], wanted: &str) {
    assert!(
        faults.iter().any(|fault| fault == wanted),
        "`{wanted}` is not among {faults:#?}"
    );
}
