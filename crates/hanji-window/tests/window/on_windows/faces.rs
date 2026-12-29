#![cfg(test)]

use super::sheet::{faces, faces_at};

#[test]
fn the_metrics_name_the_order_and_give_the_cell_of_the_font() {
    let faces = faces(&["Consolas"], 14.0);
    let metrics = faces.metrics();
    assert_eq!(metrics.number, 5);
    assert_eq!(metrics.families_in_use, ["Consolas"]);
    assert_eq!(
        (metrics.width_in_pixels, metrics.height_in_pixels),
        (faces.cell.width, faces.cell.height)
    );
    assert_eq!((faces.cell.width, faces.cell.height), (8, 17));
    assert_eq!([metrics.cell.width, metrics.cell.height], [8.0, 17.0]);
    assert!(metrics.line_of_macos > 1.0);
    assert!(metrics.line_of_the_terminal > 1.0);
}

#[test]
fn the_metrics_at_a_scale_are_whole_in_pixels_and_that_count_by_the_scale_in_points() {
    for scale in [1.25, 1.5] {
        let faces = faces_at((&["Consolas"], 14.0), scale);
        let metrics = faces.metrics();
        assert_eq!(
            (metrics.width_in_pixels, metrics.height_in_pixels),
            (faces.cell.width, faces.cell.height)
        );
        assert_eq!(metrics.cell, faces.cell.in_points(scale));
        assert_eq!(
            faces.cell,
            faces_at((&["Consolas"], 14.0 * scale), 1.0).cell
        );
    }
}

#[test]
fn faces_that_come_to_another_scale_are_measured_as_an_order_at_that_scale() {
    let come = faces(&["Consolas"], 14.0).at_the_scale(1.5);
    let ordered = faces_at((&["Consolas"], 14.0), 1.5);
    assert_eq!(come.metrics(), ordered.metrics());
}

#[test]
fn a_larger_size_gives_a_larger_cell() {
    let small = faces(&["Consolas"], 14.0).cell;
    let large = faces(&["Consolas"], 28.0).cell;
    assert!(small.width < large.width);
    assert!(small.height < large.height);
    assert!(small.baseline < large.baseline);
}

#[test]
fn without_a_family_that_is_installed_one_of_windows_is_in_use() {
    for described in [&[][..], &["A Family That Is Missing"]] {
        let in_use = faces(described, 14.0).metrics().families_in_use;
        assert_eq!(in_use.len(), 1);
        assert!(["Cascadia Mono", "Consolas"].contains(&in_use[0].as_str()));
    }
}
