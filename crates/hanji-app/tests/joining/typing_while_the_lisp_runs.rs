#![cfg(test)]

use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::{Key, Told};

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::{command, letter};
use crate::world::{World, row_of, tabs};

const KEYS: &str = "(define-command 'endless (lambda () (let on () (on))))
                    (define-command 'read-again (lambda () (reload-configuration)))
                    (bind-key \"cmd+e\" 'endless)
                    (bind-key \"cmd+u\" 'read-again)";
const ENDLESS_FILE: &str = "(let on () (on))";
const ENDLESS_PART: &str = "(define-part :agent-list (lambda (view) (let on () (on))))";
const COMMAND_FAILED: &str = "명령을 끝내지 못했어요";
const CONFIGURATION_FAILED: &str = "설정을 적용하지 못했어요. 앞의 설정을 그대로 써요";
const LINE_OF_THE_AGENT: &str = "a line of the agent";
const TURNS_BEFORE_THE_LIMIT: usize = 4;

fn goes_on_before_the_limit(world: &mut World, (key, failed): (Key, &str)) {
    world.forget();
    world.session.take(Told::Key(key), world.now);
    world.turn();

    world.session.take(Told::Key(letter("a")), world.now);
    let screen = world.screen_of(10, vec![row_of(LINE_OF_THE_AGENT)]);
    world.holder.show(screen);
    for _ in 0..TURNS_BEFORE_THE_LIMIT {
        world.turn();
    }

    assert_eq!(world.notice(), None);
    assert_eq!(world.typed(10), "a");
    assert_eq!(world.rows_shown(0)[0], LINE_OF_THE_AGENT);
    let is_a_picture = |order: &Order| matches!(order, Order::Draw { .. });
    assert!(world.orders.iter().any(is_a_picture));
    world.settle();
    let notice = world.notice().unwrap();
    assert!(notice.starts_with(failed), "{notice}");
    assert!(notice.contains("limit-steps"), "{notice}");
}

#[test]
fn letters_and_lines_go_on_while_a_command_runs_to_its_limit() {
    let mut world = World::with(HolderOfATest::with(tabs(1)), KEYS);
    goes_on_before_the_limit(&mut world, (command("e"), COMMAND_FAILED));
}

#[test]
fn letters_and_lines_go_on_while_a_loading_and_a_part_run_to_their_limits() {
    for saved in [ENDLESS_FILE, ENDLESS_PART] {
        let mut world = World::with(HolderOfATest::with(tabs(1)), KEYS);
        world.write_the_configuration_of_the_user(saved);
        goes_on_before_the_limit(&mut world, (command("u"), CONFIGURATION_FAILED));
    }
}
