use std::env;
use std::path::Path;

const CRATE_OF_THE_ICON: &str = "hanji-window";
const RESOURCE_FILE: &str = "hanji.res";

pub fn hand_to_the_linker_for(program: &str, folder_of_the_crate: &str) {
    let file = Path::new(folder_of_the_crate)
        .with_file_name(CRATE_OF_THE_ICON)
        .join(RESOURCE_FILE);
    println!("cargo::rerun-if-changed={}", file.display());
    let is_for = |name: &str, value: &str| env::var(name).is_ok_and(|held| held == value);
    if is_for("CARGO_CFG_TARGET_OS", "windows") && is_for("CARGO_CFG_TARGET_ENV", "msvc") {
        println!("cargo::rustc-link-arg-bin={program}={}", file.display());
    }
}
