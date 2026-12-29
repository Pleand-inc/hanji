#[path = "../hanji-window/build/icon.rs"]
mod icon;

fn main() {
    icon::hand_to_the_linker_for("hanji-app", env!("CARGO_MANIFEST_DIR"));
}
