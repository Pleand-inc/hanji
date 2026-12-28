#![cfg(test)]

use std::fs;
use std::path::Path;

use hanji_configuration::request::{Effect, FolderRequest};
use hanji_configuration::runtime::Start;
use hanji_configuration::shipped::Shipped;
use hanji_lisp::Data;

use crate::drawing::shipped_by_hanji;
use crate::world::{World, read_of_the_user, text, three_tabs};

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../configuration");
const KEY_THAT_USES_CONSOLAS: &str = r#"(bind-key "cmd+opt+f" 'use-font-family "Consolas")"#;

pub const OF_MACOS: &str = "fonts.scm";
pub const OF_WINDOWS: &str = "windows/fonts.scm";

pub fn shipped_with_the_fonts(file: &str) -> Shipped {
    let fonts = fs::read_to_string(Path::new(FOLDER).join(file)).unwrap();
    shipped_by_hanji()
        .with_the_text("fonts.scm", &fonts)
        .unwrap()
}

fn world_with_the_fonts(file: &str) -> World {
    let start = Start::With {
        user: read_of_the_user(&[("init.scm", KEY_THAT_USES_CONSOLAS)]),
        copy: None,
    };
    World::shipping((shipped_with_the_fonts(file), three_tabs()), start)
}

fn kept_by(world: &World) -> Vec<(String, Data)> {
    let effects = world.effects.iter();
    effects
        .filter_map(|effect| {
            if let Effect::AskTheFolder {
                request: FolderRequest::Keep { option, value },
                ..
            } = effect
            {
                Some((option.clone(), value.clone()))
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn macos_has_two_described_families_and_windows_has_none() {
    let of_macos: &[&str] = &["Menlo", "Apple SD Gothic Neo"];
    for (file, families) in [(OF_MACOS, of_macos), (OF_WINDOWS, &[])] {
        let world = world_with_the_fonts(file);

        let description = world.runtime.layers().options.description();
        assert_eq!(description.fonts.families, families, "{file}");
    }
}

#[test]
fn a_chosen_family_is_kept_with_the_font_of_hangul_of_the_system_after_it() {
    for (file, font_of_hangul) in [
        (OF_MACOS, "Apple SD Gothic Neo"),
        (OF_WINDOWS, "Malgun Gothic"),
    ] {
        let mut world = world_with_the_fonts(file);

        world.press("cmd+opt+f");

        let families = Data::List(vec![text("Consolas"), text(font_of_hangul)]);
        assert_eq!(
            kept_by(&world),
            [(":font-families".to_owned(), families)],
            "{file}"
        );
    }
}
