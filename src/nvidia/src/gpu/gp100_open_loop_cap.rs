//! The board power cap of a Tesla P100 (`nvidia-smi -pl`, module parameter `gp100_pwr_cap`) over
//! the open-loop core clock of `gp100_open_loop` (stock divergence SD-NNNN).
//!
//! `gp100_power_cap::Governor` decides once a second, from the board power, how many rungs the
//! clock may climb. Here a rung is [`RUNG_STEP`] core multipliers (50.6 MHz) above the VBIOS's 32
//! (405 MHz): rung 0 is the VBIOS's clock and the floor, the top rung is `gp100_gpc_ndiv` (at most
//! 80, 1012.5 MHz). The ceiling the governor sets becomes `OpenLoop::limit`, which only ever
//! lowers the clock the temperature rule of `OpenLoop::settle` chooses. Nothing here writes a
//! register: the caller's 200 ms check settles the clocks after [`Cap::tick`].
//!
//! The clock runs at the voltage of the VBIOS, so lowering it saves the dynamic power of the clock
//! only: at 405 MHz the card cannot go lower, and a cap below what it draws there is held at the
//! floor with one warning (`Decision::Floor`).

use super::gp100_power_cap::{active_cap, Decision, Governor, Input};

/// Core multipliers per rung: the step of one `OpenLoop` move.
pub const RUNG_STEP: u16 = 4;
/// Nanoseconds between two ticks of the governor, which counts in seconds.
pub const TICK_NS: u64 = 1_000_000_000;

/// The rung of multiplier `ndiv`: rounded up, so a clock between two rungs counts as the upper.
pub const fn rung(boot: u16, ndiv: u16) -> usize {
    ndiv.saturating_sub(boot).div_ceil(RUNG_STEP) as usize
}

/// The multiplier of `rung`, at most `top`.
pub fn ndiv(boot: u16, top: u16, rung: usize) -> u16 {
    let above = u16::try_from(rung)
        .unwrap_or(u16::MAX)
        .saturating_mul(RUNG_STEP);
    boot.saturating_add(above).min(top.max(boot))
}

/// What the caller has each 200 ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    /// A monotonic clock.
    pub now_ns: u64,
    /// The board power read since the last sample (None: none, or not live).
    pub reading_mw: Option<u32>,
    /// The limit in force (`nvidia-smi -pl`; 0: none set).
    pub limit_mw: u32,
    /// The board's default limit.
    pub default_mw: u32,
}

/// The clock as the caller's [`OpenLoop`](super::gp100_open_loop::OpenLoop) has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    /// The VBIOS's multiplier.
    pub boot: u16,
    /// The one asked for (`gp100_gpc_ndiv`, at most 80).
    pub wanted: u16,
    /// The one now.
    pub ndiv: u16,
}

/// The cap of one card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cap {
    governor: Governor,
    last_ns: Option<u64>,
    /// The multiplier at the last tick: a clock that moved since is not settled.
    last_ndiv: Option<u16>,
    /// The last reading since the last tick.
    reading_mw: Option<u32>,
}

impl Cap {
    /// Takes one 200 ms sample. Once a second it ticks the governor and returns its decision
    /// with the multiplier for `OpenLoop::limit`; otherwise `None`.
    pub fn tick(&mut self, sample: Sample, clock: Clock) -> Option<(Decision, u16)> {
        if sample.reading_mw.is_some() {
            self.reading_mw = sample.reading_mw;
        }
        if self
            .last_ns
            .is_some_and(|last| sample.now_ns.saturating_sub(last) < TICK_NS)
        {
            return None;
        }
        self.last_ns = Some(sample.now_ns);
        let free = rung(clock.boot, clock.wanted);
        let held = rung(clock.boot, clock.ndiv);
        let input = Input {
            cap_mw: active_cap(sample.limit_mw, sample.default_mw),
            reading_mw: self.reading_mw.take(),
            held,
            free,
            floor: 0,
            settled: self.last_ndiv == Some(clock.ndiv),
        };
        self.last_ndiv = Some(clock.ndiv);
        let decision = self.governor.tick(input);
        let top = ndiv(clock.boot, clock.wanted, self.governor.apply(free));
        Some((decision, top))
    }

    /// The governor's ceiling as a multiplier (None: released).
    pub fn ceiling(&self, clock: Clock) -> Option<u16> {
        self.governor
            .ceiling()
            .map(|rung| ndiv(clock.boot, clock.wanted, rung))
    }
}

#[cfg(test)]
#[path = "gp100_open_loop_cap_tests.rs"]
mod tests;
