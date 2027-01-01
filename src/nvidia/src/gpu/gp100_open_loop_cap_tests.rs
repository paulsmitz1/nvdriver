extern crate std;

use super::*;
use std::vec::Vec;

const DEFAULT_MW: u32 = 250_000;
const MS: u64 = 1_000_000;

fn clock(ndiv: u16) -> Clock {
    Clock {
        boot: 32,
        wanted: 80,
        ndiv,
    }
}

/// Runs `seconds` of 200 ms samples with the card at the governor's multiplier at once, the board
/// drawing `draw(ndiv)`. Returns the multiplier after each tick and the decisions other than `None`.
fn run(
    cap: &mut Cap,
    ndiv: &mut u16,
    start_s: u64,
    seconds: u64,
    limit_mw: u32,
    draw: impl Fn(u16) -> Option<u32>,
) -> (Vec<u16>, Vec<Decision>) {
    let (mut clocks, mut decisions) = (Vec::new(), Vec::new());
    for k in 0..seconds * 5 {
        let sample = Sample {
            now_ns: (start_s * 1000 + k * 200) * MS,
            reading_mw: draw(*ndiv),
            limit_mw,
            default_mw: DEFAULT_MW,
        };
        if let Some((decision, top)) = cap.tick(sample, clock(*ndiv)) {
            *ndiv = top;
            clocks.push(top);
            if decision != Decision::None {
                decisions.push(decision);
            }
        }
    }
    (clocks, decisions)
}

/// 60 W at 405 MHz plus 1.5 W per multiplier above it.
fn board(ndiv: u16) -> Option<u32> {
    Some(60_000 + 1_500 * u32::from(ndiv - 32))
}

#[test]
fn rungs_are_four_multipliers_from_the_vbios_clock() {
    assert_eq!(
        [32, 33, 35, 36, 37, 80].map(|n| rung(32, n)),
        [0, 1, 1, 1, 2, 12]
    );
    assert_eq!(
        [0, 1, 11, 12, 13, 99].map(|r| ndiv(32, 80, r)),
        [32, 36, 76, 80, 80, 80]
    );
    // A wanted clock between two rungs is the top rung, and nothing goes below the VBIOS's.
    assert_eq!((rung(32, 78), ndiv(32, 78, 12)), (12, 78));
    assert_eq!((rung(32, 20), ndiv(32, 20, 3)), (0, 32));
}

#[test]
fn without_a_cap_below_the_default_the_clock_stays_where_it_was_asked() {
    for limit_mw in [0, DEFAULT_MW, 300_000] {
        let (mut cap, mut ndiv) = (Cap::default(), 80);
        let (clocks, decisions) = run(&mut cap, &mut ndiv, 0, 30, limit_mw, board);
        assert!(clocks.iter().all(|&n| n == 80), "{limit_mw}");
        assert!(decisions.is_empty());
        assert_eq!(cap.ceiling(clock(80)), None);
    }
}

#[test]
fn the_governor_ticks_once_a_second_and_takes_the_last_reading() {
    let mut cap = Cap::default();
    let sample = |ms: u64, reading_mw| Sample {
        now_ns: ms * MS,
        reading_mw,
        limit_mw: 0,
        default_mw: DEFAULT_MW,
    };
    assert!(cap.tick(sample(0, None), clock(80)).is_some());
    for ms in [200, 400, 600, 800] {
        assert_eq!(cap.tick(sample(ms, Some(1)), clock(80)), None);
    }
    assert!(cap.tick(sample(1000, None), clock(80)).is_some());
    assert_eq!(cap.reading_mw, None, "the reading went to the tick");
}

#[test]
fn over_the_cap_the_clock_steps_down_a_rung_at_a_time_to_where_it_holds() {
    // 132 W at multiplier 80, over a 110 W cap.
    let (mut cap, mut ndiv) = (Cap::default(), 80);
    let (clocks, decisions) = run(&mut cap, &mut ndiv, 0, 120, 110_000, board);
    assert!(
        clocks.windows(2).all(|w| w[1] <= w[0]),
        "only down: {clocks:?}"
    );
    // 60 + 1.5 * (64 - 32) = 108 W is the highest rung below 110 W.
    assert_eq!(ndiv, 64);
    assert!(decisions.iter().all(|d| matches!(d, Decision::Down { .. })));
    assert_eq!(decisions.len(), 4, "80 -> 64 in four rungs: {decisions:?}");
    assert_eq!(cap.ceiling(clock(ndiv)), Some(64));
}

#[test]
fn a_cap_below_the_floor_holds_the_vbios_clock_and_warns_once() {
    let (mut cap, mut ndiv) = (Cap::default(), 80);
    let (_, decisions) = run(&mut cap, &mut ndiv, 0, 200, 50_000, board);
    assert_eq!(ndiv, 32);
    let floors = decisions
        .iter()
        .filter(|d| matches!(d, Decision::Floor { rung: 0, .. }))
        .count();
    assert_eq!(floors, 1, "{decisions:?}");
}

#[test]
fn below_the_cap_by_the_margin_the_clock_climbs_back_and_the_cap_is_released() {
    let (mut cap, mut ndiv) = (Cap::default(), 80);
    run(&mut cap, &mut ndiv, 0, 120, 110_000, board);
    assert_eq!(ndiv, 64);
    // The load ends: 40 W at every clock.
    let (clocks, decisions) = run(&mut cap, &mut ndiv, 120, 900, 110_000, |_| Some(40_000));
    assert!(
        clocks.windows(2).all(|w| w[1] >= w[0]),
        "only up: {clocks:?}"
    );
    assert_eq!(ndiv, 80);
    assert!(matches!(decisions.last(), Some(Decision::Released { .. })));
    assert_eq!(cap.ceiling(clock(80)), None);
}

#[test]
fn clearing_the_limit_releases_the_ceiling_at_once() {
    let (mut cap, mut ndiv) = (Cap::default(), 80);
    run(&mut cap, &mut ndiv, 0, 120, 110_000, board);
    assert_eq!(ndiv, 64);
    let (clocks, decisions) = run(&mut cap, &mut ndiv, 120, 2, 0, board);
    assert_eq!(clocks[0], 80);
    assert_eq!(decisions, [Decision::Released { mean_mw: 0 }]);
}

#[test]
fn a_lost_reading_holds_the_ceiling_and_never_raises_it() {
    let (mut cap, mut ndiv) = (Cap::default(), 80);
    run(&mut cap, &mut ndiv, 0, 120, 110_000, board);
    assert_eq!(ndiv, 64);
    let (clocks, decisions) = run(&mut cap, &mut ndiv, 120, 300, 110_000, |_| None);
    assert!(clocks.iter().all(|&n| n == 64));
    assert_eq!(decisions, [Decision::Lost { ceiling: Some(8) }]);
}
