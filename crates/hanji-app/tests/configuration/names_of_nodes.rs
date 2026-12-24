use hanji_app::configuration::layout::Scrolls;

use crate::world::{World, part_with};

#[test]
fn a_node_without_a_label_is_read_with_its_texts_or_else_with_its_command() {
    let cases = [
        ("(text \"새\") (text \"탭\")", "새 탭"),
        ("(turning-sign :size 12)", "new-tab"),
    ];
    for (held, name) in cases {
        let row = format!("(column (row :height 20 :on-click '(new-tab) {held}))");
        let plan = World::with(&part_with(&row)).plan();
        let read = plan.read_aloud(&plan.layout(&Scrolls::default()), (1, None));
        let names: Vec<&str> = read
            .iter()
            .filter(|held| held.order.is_some())
            .map(|held| held.element.label.as_str())
            .collect();
        assert_eq!(names, [name]);
    }
}
