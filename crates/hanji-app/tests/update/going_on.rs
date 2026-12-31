#![cfg(test)]

use std::fs;

use hanji_system::User;

use crate::world::{App, World};

#[test]
fn a_second_update_of_a_user_is_refused_until_the_first_ended() {
    let world = World::with("second", "0.8.0");
    world.release("0.9.0");
    let mut refusals = Vec::new();
    let said = world.update_hearing(&[], |line| {
        if line.ends_with("고 있어요") {
            refusals.push(world.update(&[]).refusal());
        }
    });
    said.assert_done();
    assert_eq!(
        refusals,
        ["다른 업데이트가 진행 중이에요. 끝난 뒤 다시 실행해 주세요"; 2]
    );
    assert_eq!(world.installed_version(), "0.9.0");
}

#[test]
fn what_a_broken_off_update_left_is_taken_away_and_holds_nothing_back() {
    let world = World::with("broken-off", "0.8.0");
    world.release("0.9.0");
    let user = User::of_this_program();
    let of_the_user = world.at("of-the-user");
    fs::create_dir_all(of_the_user.join("update")).unwrap();
    fs::write(of_the_user.join("update.lock"), "").unwrap();
    fs::write(of_the_user.join("update/hanji-setup-0.9.0.pkg"), "a part").unwrap();
    App::of("0.9.0").put_at(&world.at(&format!("Applications/.Hanji-next-{user}.app")));
    world.update(&[]).assert_done();
    assert_eq!(world.installed_version(), "0.9.0");
    world.assert_that_nothing_is_left();
}

#[test]
fn the_new_app_of_another_user_stays_beside_the_installed_one() {
    let world = World::with("two-users", "0.8.0");
    world.release("0.9.0");
    let of_another = world.at("Applications/.Hanji-next-another.app");
    App::of("0.10.0").put_at(&of_another);
    world.update(&[]).assert_done();
    assert_eq!(world.installed_version(), "0.9.0");
    assert!(
        of_another
            .join("Contents/Resources/only-in-0.10.0")
            .exists()
    );
}
