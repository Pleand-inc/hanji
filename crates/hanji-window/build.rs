#[path = "build/icon.rs"]
mod icon;

fn main() {
    icon::hand_to_the_linker_for("hanji", env!("CARGO_MANIFEST_DIR"));
}
