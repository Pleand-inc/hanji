#![cfg(test)]

use hanji_protocol::answer::Records;
use hanji_protocol::tabs::TabChange;

use crate::plan::RECORDS_FIND_NO_ROOM;
use crate::world::World;

#[test]
fn the_next_holder_has_the_tabs_of_the_last_write_that_succeeded() {
    let mut world = World::named("lost-changes");
    let mut viewer = world.viewer();
    let kept = ["exec cat", "exec sleep 100"].map(|lines| viewer.opens_lines(lines).number);
    world.holds(RECORDS_FIND_NO_ROOM);
    viewer.changes(TabChange::Close {
        tab: kept[1],
        is_confirmed: true,
    });
    let opened = viewer.opens_lines("exec cat").number;
    viewer.until("not-saved", |viewer| viewer.records == [Records::NotSaved]);
    let numbers = viewer.tabs.iter().map(|tab| tab.number);
    assert_eq!(numbers.collect::<Vec<_>>(), [kept[0], opened]);
    world.kill();
    world.holds_no_more(RECORDS_FIND_NO_ROOM);
    world.start();
    let next = world.viewer();
    let numbers = next.tabs.iter().map(|tab| tab.number);
    assert_eq!(numbers.collect::<Vec<_>>(), kept);
}
