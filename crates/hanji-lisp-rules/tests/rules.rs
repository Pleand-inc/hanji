use hanji_lisp_rules::{Group, Purpose, after, allowed, fits};

const EDGES: [usize; 6] = [0, 1, 2, 1_000_000, usize::MAX - 1, usize::MAX];

#[test]
fn a_cost_fits_when_the_sum_is_at_most_the_limit() {
    for used in EDGES {
        for cost in EDGES {
            for limit in EDGES {
                let is_within = used.checked_add(cost).is_some_and(|sum| sum <= limit);
                assert_eq!(
                    fits(used, cost, limit),
                    is_within,
                    "{used} and {cost} within {limit}"
                );
            }
        }
    }
}

#[test]
fn what_was_used_grows_by_the_cost_and_does_not_wrap() {
    for used in EDGES {
        for cost in EDGES {
            assert_eq!(after(used, cost), used.saturating_add(cost));
        }
    }
}

#[test]
fn each_group_is_allowed_in_the_evaluations_that_its_name_holds() {
    let purposes = [Purpose::Loading, Purpose::Building, Purpose::Running];
    for (group, expected) in [
        (Group::Everywhere, [true, true, true]),
        (Group::Loading, [true, false, false]),
        (Group::Building, [false, true, false]),
        (Group::Running, [false, false, true]),
        (Group::LoadingAndRunning, [true, false, true]),
        (Group::BuildingAndRunning, [false, true, true]),
    ] {
        assert_eq!(
            purposes.map(|purpose| allowed(purpose, group)),
            expected,
            "{group:?}"
        );
    }
}
