//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **A sweep's points from its five numbers** (protocol.md, "Points"): the 100 mm example, each
//! rule of the up and the down leg, a down leg from a top turned early, and the refusal of a leg
//! of over 60 points.

mod fixtures;

use experiment::points::{self, Legs, TooManyPoints, MOST_POINTS_IN_A_LEG};
use experiment::{Leg, PointNumbers};

/// The five numbers, the offset left to the down step unless given.
fn numbers(
    start: f32,
    top: f32,
    step_up: f32,
    step_down: f32,
    offset: Option<f32>,
) -> PointNumbers {
    PointNumbers {
        start_rpm: start,
        top_rpm: top,
        step_up_rpm: step_up,
        step_down_rpm: step_down,
        down_offset_rpm: offset,
    }
}

/// `count` targets from `first`, `step` apart (a negative step goes down): the expected legs,
/// written plainly.
fn targets(first: f32, step: f32, count: usize) -> Vec<f32> {
    let mut targets = Vec::new();
    for place in 0..count {
        targets.push(first + place as f32 * step);
    }
    targets
}

/// **protocol.md's example**: 3,000 to 14,000 RPM in steps of 1,000, down offset 500 -- 12 points
/// up, 3,000 ... 14,000, and 11 down, 13,500 ... 3,500.
#[test]
fn the_100_mm_example_has_12_points_up_and_11_down() {
    let example = fixtures::the_100_mm_example();
    let legs = points::legs(&example.points).unwrap();
    assert_eq!(legs.up.len(), 12);
    assert_eq!(legs.down.len(), 11);
    assert_eq!(legs.up, targets(3000.0, 1000.0, 12));
    assert_eq!(legs.down, targets(13_500.0, -1000.0, 11));
    assert_eq!(legs.up[0], 3000.0);
    assert_eq!(legs.up[11], 14_000.0);
    assert_eq!(legs.down[0], 13_500.0);
    assert_eq!(legs.down[10], 3500.0);
}

/// **The offset unset is the down step**, so that the top is not measured twice: 13,000 down to
/// 3,000.
#[test]
fn an_offset_left_unset_is_the_down_step() {
    let unset = numbers(3000.0, 14_000.0, 1000.0, 1000.0, None);
    assert_eq!(points::down_offset_rpm(&unset), 1000.0);
    let legs = points::legs(&unset).unwrap();
    assert_eq!(legs.down, targets(13_000.0, -1000.0, 11));
    assert!(!legs.down.contains(&14_000.0));

    // A down step of its own is the offset too, when no offset is set.
    let coarser = numbers(3000.0, 14_000.0, 1000.0, 2000.0, None);
    assert_eq!(points::down_offset_rpm(&coarser), 2000.0);
    assert_eq!(points::legs(&coarser).unwrap().down[0], 12_000.0);

    // A set offset is the one in use.
    let set = numbers(3000.0, 14_000.0, 1000.0, 1000.0, Some(250.0));
    assert_eq!(points::down_offset_rpm(&set), 250.0);
}

/// **Half a step puts the down points between the up ones**: each down point of the example lies
/// midway between two neighbouring up points.
#[test]
fn half_a_step_falls_between_the_up_points() {
    let legs = points::legs(&fixtures::the_100_mm_example().points).unwrap();
    for down in &legs.down {
        let below = *down - 500.0;
        let above = *down + 500.0;
        assert!(legs.up.contains(&below), "{down}: no up point at {below}");
        assert!(legs.up.contains(&above), "{down}: no up point at {above}");
        assert!(!legs.up.contains(down));
    }
}

/// **An offset of 0 measures the top again**: the down leg starts at the top.
#[test]
fn an_offset_of_zero_measures_the_top_again() {
    let again = numbers(3000.0, 14_000.0, 1000.0, 1000.0, Some(0.0));
    let legs = points::legs(&again).unwrap();
    assert_eq!(legs.down[0], 14_000.0);
    assert_eq!(legs.down, targets(14_000.0, -1000.0, 12));
}

/// **A top not on the step is still the last up point**; the down leg starts from that top.
#[test]
fn a_top_not_on_the_step_is_still_the_last_up_point() {
    let off_step = numbers(3000.0, 14_500.0, 1000.0, 1000.0, Some(500.0));
    let legs = points::legs(&off_step).unwrap();
    let mut expected = targets(3000.0, 1000.0, 12);
    expected.push(14_500.0);
    assert_eq!(legs.up, expected);
    assert_eq!(legs.down[0], 14_000.0);
    assert_eq!(*legs.down.last().unwrap(), 3000.0);
}

/// **A start equal to the top**: one point up, the top; the down leg empty with the offset left to
/// the step, the top again with an offset of 0.
#[test]
fn a_start_equal_to_the_top_is_one_point() {
    let one = numbers(8000.0, 8000.0, 1000.0, 1000.0, None);
    let legs = points::legs(&one).unwrap();
    assert_eq!(legs.up, vec![8000.0]);
    assert!(legs.down.is_empty());

    let again = numbers(8000.0, 8000.0, 1000.0, 1000.0, Some(0.0));
    assert_eq!(
        points::legs(&again).unwrap(),
        Legs {
            up: vec![8000.0],
            down: vec![8000.0],
        }
    );
}

/// **A down leg from a top turned early**: the last point dwelled becomes the sweep's top, and the
/// down leg goes on from it, with the planned offset and step.
#[test]
fn a_down_leg_from_a_turned_top() {
    let example = fixtures::the_100_mm_example();
    // The range rule turned the up leg after the dwell at 9,000 RPM.
    let down = points::down_leg(&example.points, 9000.0).unwrap();
    assert_eq!(down, targets(8500.0, -1000.0, 6));
    assert_eq!(*down.last().unwrap(), 3500.0);

    // Turned at the first point: the down leg has nothing at or above the start.
    assert!(points::down_leg(&example.points, 3000.0)
        .unwrap()
        .is_empty());

    // From the planned top, the down leg is the plan's.
    let planned = points::down_leg(&example.points, 14_000.0).unwrap();
    assert_eq!(planned, points::legs(&example.points).unwrap().down);
}

/// **Over 60 points in a leg is refused**, counted and never built: exactly 60 is taken, 61 is
/// not, on either leg.
#[test]
fn more_than_60_points_in_a_leg_are_refused() {
    // 1,000 to 60,000 in steps of 1,000: 59 below the top, and the top -- 60.
    let sixty_up = numbers(1000.0, 60_000.0, 1000.0, 59_000.0, None);
    let legs = points::legs(&sixty_up).unwrap();
    assert_eq!(legs.up.len(), MOST_POINTS_IN_A_LEG);

    // To 61,000: 61 points up.
    let sixty_one_up = numbers(1000.0, 61_000.0, 1000.0, 60_000.0, None);
    assert_eq!(
        points::legs(&sixty_one_up),
        Err(TooManyPoints {
            leg: Leg::Up,
            at_least: 61,
        })
    );

    // The down leg is counted alike: an offset of 0 and a fine down step from 60,000 to 1,000
    // makes 60 points; from 61,000, 61.
    let sixty_down = numbers(1000.0, 60_000.0, 59_000.0, 1000.0, Some(0.0));
    assert_eq!(points::legs(&sixty_down).unwrap().down.len(), 60);
    let sixty_one_down = numbers(1000.0, 61_000.0, 60_000.0, 1000.0, Some(0.0));
    assert_eq!(
        points::legs(&sixty_one_down),
        Err(TooManyPoints {
            leg: Leg::Down,
            at_least: 61,
        })
    );
}

/// **A step of nothing builds no points without end**: the count stops one past the limit and the
/// leg is refused, up or down, and a step backwards the same.
#[test]
fn a_step_of_nothing_is_refused_not_built() {
    let no_step_up = numbers(3000.0, 14_000.0, 0.0, 1000.0, None);
    assert_eq!(
        points::legs(&no_step_up),
        Err(TooManyPoints {
            leg: Leg::Up,
            at_least: 61,
        })
    );
    let no_step_down = numbers(3000.0, 14_000.0, 1000.0, 0.0, Some(500.0));
    assert_eq!(
        points::legs(&no_step_down),
        Err(TooManyPoints {
            leg: Leg::Down,
            at_least: 61,
        })
    );
    let backwards = numbers(3000.0, 14_000.0, -1000.0, 1000.0, None);
    assert!(points::legs(&backwards).is_err());
}

/// **points.rs's interface, held still** (tests/types.rs says how): each public item named with
/// its exact type, so that a change to one stops this file from compiling rather than the
/// firmware's build later.
#[test]
fn points_keep_their_signatures() {
    use experiment::points::{self, Legs, TooManyPoints};
    use experiment::{Leg, PointNumbers};
    let _: usize = points::MOST_POINTS_IN_A_LEG;
    let _: fn(&PointNumbers) -> Result<Legs, TooManyPoints> = points::legs;
    let _: fn(&PointNumbers, f32) -> Result<Vec<f32>, TooManyPoints> = points::down_leg;
    let _: fn(&PointNumbers) -> f32 = points::down_offset_rpm;
    let _ = Legs {
        up: vec![3000.0],
        down: Vec::new(),
    };
    let _ = TooManyPoints {
        leg: Leg::Up,
        at_least: 61usize,
    };
}
