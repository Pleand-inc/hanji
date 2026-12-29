#![cfg(test)]

use hanji_app::drawing::composition::Composition;
use hanji_configuration::pipe::told::Told;

use crate::pressed_keys::letter;
use crate::world::{World, tabs};

fn syllable(text: &str) -> Composition {
    let mut composition = Composition::default();
    composition.push(2, text);
    composition
}

fn shown(world: &World) -> &Composition {
    &world.session.app.scene.terminals[0].composition
}

#[test]
fn letters_that_are_meant_alone_are_sent_one_by_one_and_the_last_one_with_the_space() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.compose("ㅋ");
    for sent in ["ㅋ", "ㅋㅋ"] {
        world.tell_at_once(vec![
            Told::Text("ㅋ".to_owned()),
            Told::Composition("ㅋ".to_owned()),
        ]);
        assert_eq!(world.holder.typed_into(10), sent.as_bytes());
        assert_eq!(*shown(&world), syllable("ㅋ"));
    }
    world.tell_at_once(vec![
        Told::Text("ㅋ".to_owned()),
        Told::Composition(String::new()),
        Told::Key(letter(" ")),
    ]);
    assert_eq!(world.typed(10), "ㅋㅋㅋ ");
}

#[test]
fn a_syllable_that_is_taken_back_is_shown_letter_by_letter_and_sent_nowhere() {
    let mut world = World::of(tabs(1));
    world.forget();
    for text in ["안", "아", "ㅇ"] {
        world.compose(text);
        assert_eq!(*shown(&world), syllable(text));
    }
    world.compose("");
    assert!(shown(&world).is_empty());
    assert_eq!(world.typed(10), "");
}
