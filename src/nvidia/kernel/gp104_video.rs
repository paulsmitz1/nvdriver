// SPDX-License-Identifier: LicenseRef-MITNC-1.1
//! GP104 (`chip HAL 0x1f`, arch `0x130`) runtime video-engine lifecycle coordinator
//! for `OBJBSP` (`NVDEC0`, `0xc2b0`) and dual `OBJMSENC0/1` (`0xc2b7`).
//!
//! Pure `RegisterIo` / `ResetIo` / `clock_gating::Services` coordinator for Milestone 3 A4
//! wiring (not yet wired into `adapter_start.rs` or `rmapi_engine.rs`). Reuses
//! `gp104_video_fw` (`load_video_clock_gating`, firmware validation),
//! `nvdec_gp104`, `gp104_nvenc`, `video_context_gp104`, and `clock_gating::ChipTable::Gp104`
//! (`_nv046984rm` for `0x8_4000`, `_nv046424rm` for `0x1c_8000`/`0x1c_c000`).

use crate::gp104_video_fw::load_video_clock_gating;
use nv_rs_abi::NvStatus;
use nv_rs_core::gpu::{
    bar0_poll::is_pri_fault_word,
    clock_gating::{self, ChipTable, Inputs as ClockGatingInputs, Services as ClockGatingServices},
    gp104_nvenc::{
        self, Gp104NvencEngine, Gp104NvencLoadConfig, Gp104NvencPresence, ImageSegments, ResetIo,
        GP104_NVENC_INSTANCE_COUNT,
    },
    nvdec_gp104::{Gp104NvdecAllocConfig, Gp104NvdecEngine},
    nvdec_hs_run::{NVDEC_TABLE, PMC_ENABLE},
    registers::RegisterIo,
    video_context_gp104::{Gp104EncoderOwner, Gp104MediaContextOwner, Gp104ReadyMedia},
};
use nv_rs_core::rmapi::status::{INVALID_CLASS, INVALID_STATE};

const NVENC_COUNT: usize = GP104_NVENC_INSTANCE_COUNT as usize;

/// Per-instance load configuration for GP104 `OBJMSENC0/1` (`0xc2b7`).
#[derive(Clone, Copy, Debug)]
pub struct Gp104NvencSlotConfig<'a> {
    pub reset_bit: u8,
    pub gpu_de0: u32,
    pub skip_scrub: bool,
    pub image_address: u64,
    pub segments: &'a ImageSegments,
    pub version: u8,
    pub pte_selector: u8,
    pub suppressed_classes: &'a [u32],
}

impl<'a> Gp104NvencSlotConfig<'a> {
    fn engine_load_config(&self) -> Gp104NvencLoadConfig<'a> {
        Gp104NvencLoadConfig {
            reset_bit: self.reset_bit,
            gpu_de0: self.gpu_de0,
            skip_scrub: self.skip_scrub,
            image_address: self.image_address,
            segments: self.segments,
            version: self.version,
        }
    }
}

/// Load configuration for [`Gp104VideoRuntime::state_load`].
#[derive(Clone, Copy, Debug)]
pub struct Gp104VideoLoadConfig<'a> {
    pub enable_nvdec: bool,
    pub nvdec_ls_mode: bool,
    pub nvdec_scrubbing: bool,
    pub cg_inputs: ClockGatingInputs,
    pub nvenc: [Option<Gp104NvencSlotConfig<'a>>; NVENC_COUNT],
}

/// Pure-I/O lifecycle coordinator for GP104 `NVDEC0` (`0xc2b0`) and dual `NVENC0/1` (`0xc2b7`),
/// including GP104 clock gating and `video_context_gp104` channel-context owners.
pub struct Gp104VideoRuntime<B> {
    loaded: bool,
    presence: Option<Gp104NvencPresence>,
    nvdec: Option<Gp104NvdecEngine>,
    nvdec_cg_loaded: bool,
    nvenc: [Option<Gp104NvencEngine>; NVENC_COUNT],
    nvenc_owners: [Option<Gp104EncoderOwner<B>>; NVENC_COUNT],
    nvenc_cg_loaded: [bool; NVENC_COUNT],
    nvenc_reset_bits: [Option<u8>; NVENC_COUNT],
}

impl<B: AsMut<[u32]> + AsRef<[u32]>> Gp104VideoRuntime<B> {
    pub const fn new() -> Self {
        Self {
            loaded: false,
            presence: None,
            nvdec: None,
            nvdec_cg_loaded: false,
            nvenc: [None, None],
            nvenc_owners: [None, None],
            nvenc_cg_loaded: [false, false],
            nvenc_reset_bits: [None, None],
        }
    }

    pub const fn is_loaded(&self) -> bool { self.loaded }
    pub const fn presence(&self) -> Option<Gp104NvencPresence> { self.presence }
    pub const fn nvdec(&self) -> Option<&Gp104NvdecEngine> { self.nvdec.as_ref() }
    pub fn nvenc(&self, instance: u32) -> Option<&Gp104NvencEngine> {
        self.nvenc.get(instance as usize)?.as_ref()
    }
    pub const fn nvdec_cg_loaded(&self) -> bool { self.nvdec_cg_loaded }
    pub fn nvenc_cg_loaded(&self, instance: u32) -> bool {
        self.nvenc_cg_loaded.get(instance as usize).copied().unwrap_or(false)
    }

    /// Returns `true` if any engine, owner, or BLCG rollback obligation remains active.
    pub fn needs_cleanup(&self) -> bool {
        self.nvdec.is_some()
            || self.nvdec_cg_loaded
            || self.nvenc.iter().any(Option::is_some)
            || self.nvenc_owners.iter().any(Option::is_some)
            || self.nvenc_cg_loaded.iter().any(|&v| v)
            || self.nvenc_reset_bits.iter().any(Option::is_some)
    }

    fn validate_load_config(cfg: &Gp104VideoLoadConfig<'_>) -> Result<(), NvStatus> {
        // Same validator the engine runs at the start of `state_load`. With `version == 0`
        // it checks the 49-bit DMA ceiling, because the hardware version is only known
        // after HWCFG1 is read; `state_load` then enforces the resolved ceiling.
        for slot in cfg.nvenc.iter().flatten() {
            if slot.pte_selector > 3 {
                return Err(NvStatus::INVALID_ARGUMENT);
            }
            Gp104NvencEngine::validate_load_args(slot.engine_load_config())?;
        }
        if let (Some(a), Some(b)) = (cfg.nvenc[0], cfg.nvenc[1])
            && a.reset_bit == b.reset_bit
        {
            return Err(NvStatus::INVALID_ARGUMENT);
        }
        Ok(())
    }

    fn has_active_channels(&self) -> bool {
        self.nvdec.as_ref().is_some_and(|e| e.alloc_count() != 0)
            || self.nvenc.iter().flatten().any(|e| e.alloc_count() != 0)
    }

    /// Loads `NVDEC0` (if enabled) and fuse-present `NVENC0/1` instances with GP104 BLCG/SLCG
    /// and `Gp104EncoderOwner` class registration. Validates arguments before any BAR0 access.
    /// `FALCON_SCTL.LSMODE` verification is deferred to `alloc_nvdec_channel` after optional
    /// scrub completion and lazy ACR bootstrap (matching `Gp104NvdecEngine`), so cold loads and
    /// reloads after ACR teardown succeed without requiring `LSMODE` up front. Unwinds started
    /// engines in reverse order on error and retains pending cleanup flags if rollback fails so
    /// [`Self::state_unload`] retries cleanly.
    pub fn state_load<S, F>(
        &mut self,
        io: &mut S,
        cfg: Gp104VideoLoadConfig<'_>,
        class_rows: impl Iterator<Item = (u32, u32)> + Clone,
        mut allocate_words: F,
    ) -> Result<Gp104NvencPresence, NvStatus>
    where
        S: ResetIo + ClockGatingServices,
        F: FnMut(u32, usize) -> Option<B>,
    {
        if self.loaded || self.needs_cleanup() {
            return Err(NvStatus::STATE_IN_USE);
        }
        Self::validate_load_config(&cfg)?;
        let presence = gp104_nvenc::probe_present_engines(io)?;
        self.presence = Some(presence);

        let load_res = (|| -> Result<(), NvStatus> {
            if cfg.enable_nvdec {
                let mut blcg = false;
                let cg = load_video_clock_gating(io, cfg.cg_inputs, NVDEC_TABLE, &mut blcg);
                self.nvdec_cg_loaded = blcg;
                cg?;
                self.nvdec = Gp104NvdecEngine::new(0, cfg.nvdec_ls_mode, cfg.nvdec_scrubbing);
            }
            for idx in 0..NVENC_COUNT {
                let instance = idx as u32;
                let Some(slot) = cfg.nvenc[idx] else { continue };
                if !presence.is_present(instance) {
                    continue;
                }
                let mut engine = Gp104NvencEngine::new(instance).ok_or(INVALID_STATE)?;
                let mut owner = Gp104EncoderOwner::new(instance as u8, slot.pte_selector)?;
                owner.load_registered_classes(
                    class_rows.clone(),
                    slot.suppressed_classes,
                    |n| allocate_words(instance, n),
                )?;
                let mut cg_loaded = false;
                let engine_res = engine.state_load(io, slot.engine_load_config(), |s, tbl| {
                    load_video_clock_gating(s, cfg.cg_inputs, tbl, &mut cg_loaded)
                });
                if let Err(err) = engine_res {
                    // Latch rollback if the engine is still out of reset or BLCG could not be
                    // cleared; retain the load-time reset bit until both engine and BLCG cleanup
                    // finish so `state_unload` validates caller bits before any MMIO.
                    if engine.needs_cleanup() || cg_loaded {
                        self.nvenc[idx] = Some(engine);
                        self.nvenc_cg_loaded[idx] = cg_loaded;
                        self.nvenc_reset_bits[idx] = Some(slot.reset_bit);
                    }
                    return Err(err);
                }
                self.nvenc_cg_loaded[idx] = cg_loaded;
                self.nvenc_reset_bits[idx] = Some(slot.reset_bit);
                self.nvenc[idx] = Some(engine);
                owner.finish_load(|| Ok(()))?;
                self.nvenc_owners[idx] = Some(owner);
            }
            Ok(())
        })();

        if let Err(err) = load_res {
            let _ = self.unwind_locked(io, self.nvenc_reset_bits, |_| Ok(()));
            if !self.needs_cleanup() {
                self.presence = None;
            }
            return Err(err);
        }
        self.loaded = true;
        Ok(presence)
    }

    pub fn alloc_nvdec_channel<R, D, A>(
        &mut self,
        io: &mut R,
        delay: D,
        cfg: Gp104NvdecAllocConfig,
        acr_bootstrap: A,
    ) -> Result<u32, NvStatus>
    where
        R: RegisterIo,
        D: FnMut(u32),
        A: FnMut(&mut R) -> Result<(), NvStatus>,
    {
        if !self.loaded {
            return Err(INVALID_STATE);
        }
        self.nvdec.as_mut().ok_or(INVALID_STATE)?.alloc_channel(io, delay, cfg, acr_bootstrap)
    }

    pub fn free_nvdec_channel(&mut self, class_id: u32) -> Result<u32, NvStatus> {
        self.nvdec.as_mut().ok_or(INVALID_STATE)?.free_channel(class_id)
    }

    pub fn alloc_nvenc_channel(
        &mut self,
        instance: u32,
        class_id: u32,
        param_bytes: u32,
    ) -> Result<u32, NvStatus> {
        if !self.loaded
            || self.nvenc_owners.get(instance as usize).and_then(Option::as_ref).is_none()
        {
            return Err(INVALID_STATE);
        }
        // Preserve parameter-size error precedence (`INVALID_ARGUMENT`) before checking
        // the owner's retained class list (`INVALID_CLASS`) and before mutating alloc_count.
        let _ = gp104_nvenc::resolve_class_engine_desc(class_id, param_bytes, instance)?;
        // The owner's retained class list is the gate; the engine only checks the hardware class.
        if self.ready_nvenc_media(instance, class_id).is_none() {
            return Err(INVALID_CLASS);
        }
        self.nvenc
            .get_mut(instance as usize)
            .and_then(Option::as_mut)
            .ok_or(INVALID_STATE)?
            .alloc_channel(class_id, param_bytes, instance)
    }

    pub fn free_nvenc_channel(&mut self, instance: u32) -> Result<u32, NvStatus> {
        self.nvenc
            .get_mut(instance as usize)
            .and_then(Option::as_mut)
            .ok_or(INVALID_STATE)?
            .free_channel()
    }

    pub fn ready_nvenc_media(&self, instance: u32, class_id: u32) -> Option<Gp104ReadyMedia> {
        self.nvenc_owners.get(instance as usize)?.as_ref()?.ready_media(class_id)
    }

    pub fn nvenc_media_contexts(
        &mut self,
        instance: u32,
        ready: Gp104ReadyMedia,
    ) -> Result<Gp104MediaContextOwner<'_, B>, NvStatus> {
        self.nvenc_owners
            .get_mut(instance as usize)
            .and_then(Option::as_mut)
            .ok_or(INVALID_STATE)?
            .media_contexts(ready)
    }

    fn retire_nvenc_owner(&mut self, idx: usize) -> Result<(), NvStatus> {
        if let Some(owner) = self.nvenc_owners[idx].as_mut() {
            owner.retire()?;
            self.nvenc_owners[idx] = None;
        }
        Ok(())
    }

    /// Unloads active GP104 video engines in reverse order (`NVENC1` -> `NVENC0` -> `NVDEC0`),
    /// clearing BLCG before resetting each engine. Pre-validates active channel counts and
    /// reset bits before any BAR0 access. On `owner.retire()` returning `STATE_IN_USE` (e.g.
    /// a retained VA mapping), returns without resetting hardware; earlier retired owners stay
    /// cleared and `alloc_nvenc_channel` refuses retired instances so a retry finishes cleanly.
    /// On a mid-teardown error, keeps the failed step latched for retry and unwinds remaining
    /// engines, returning the first error observed.
    pub fn state_unload<S, T>(
        &mut self,
        io: &mut S,
        nvenc_reset_bits: [Option<u8>; NVENC_COUNT],
        acr_teardown: T,
    ) -> Result<(), NvStatus>
    where
        S: ResetIo + ClockGatingServices,
        T: FnMut(&mut S) -> Result<(), NvStatus>,
    {
        if self.has_active_channels() {
            return Err(NvStatus::STATE_IN_USE);
        }
        for idx in 0..NVENC_COUNT {
            if let Some(expected) = self.nvenc_reset_bits[idx]
                .or_else(|| self.nvenc[idx].as_ref().and_then(Gp104NvencEngine::active_reset_bit))
            {
                match nvenc_reset_bits[idx] {
                    Some(bit) if bit == expected => {}
                    _ => return Err(NvStatus::INVALID_ARGUMENT),
                }
            }
        }
        for idx in (0..NVENC_COUNT).rev() {
            self.retire_nvenc_owner(idx)?;
        }
        self.loaded = false;
        let res = self.unwind_locked(io, nvenc_reset_bits, acr_teardown);
        if !self.needs_cleanup() {
            self.presence = None;
        }
        res
    }

    fn release_reset<S: ResetIo>(io: &mut S, pmc: u32, mask: u32) -> Result<(), NvStatus> {
        io.write32(PMC_ENABLE, pmc | mask)?;
        io.delay_us(2);
        let check = io.read32(PMC_ENABLE)?;
        if is_pri_fault_word(check) || check & mask == 0 {
            return Err(INVALID_STATE);
        }
        Ok(())
    }

    fn unwind_locked<S, T>(
        &mut self,
        io: &mut S,
        nvenc_reset_bits: [Option<u8>; NVENC_COUNT],
        mut acr_teardown: T,
    ) -> Result<(), NvStatus>
    where
        S: ResetIo + ClockGatingServices,
        T: FnMut(&mut S) -> Result<(), NvStatus>,
    {
        let mut first_err: Option<NvStatus> = None;
        let mut record = |e: NvStatus| { first_err.get_or_insert(e); };

        for idx in (0..NVENC_COUNT).rev() {
            if let Err(e) = self.retire_nvenc_owner(idx) {
                record(e);
                continue;
            }
            let effective_bit = self.nvenc_reset_bits[idx]
                .or(nvenc_reset_bits[idx])
                .or_else(|| self.nvenc[idx].as_ref().and_then(Gp104NvencEngine::active_reset_bit));
            if self.nvenc_cg_loaded[idx] {
                let Some(table) = self.nvenc[idx].as_ref().map(|e| e.regs().clock_gating_table()) else {
                    self.nvenc_cg_loaded[idx] = false;
                    self.nvenc_reset_bits[idx] = None;
                    continue;
                };
                // Check PMC_ENABLE before any BLCG write so teardown never writes BLCG to an
                // engine that is already in reset (e.g. hold_reset cleared PMC_ENABLE and then
                // failed its final read) and keeps the latch when reset state is unreadable.
                let reset_state = match effective_bit
                    .and_then(|bit| 1u32.checked_shl(bit.into()).map(|mask| (bit, mask)))
                {
                    Some((bit, mask)) => match io.read32(PMC_ENABLE) {
                        Ok(pmc) if !is_pri_fault_word(pmc) => Some((bit, mask, pmc)),
                        Ok(_) => { record(INVALID_STATE); None }
                        Err(e) => { record(e); None }
                    },
                    None => { record(INVALID_STATE); None }
                };
                match reset_state {
                    None => continue,
                    // Engine is already in reset: never write BLCG while in reset. Perform a
                    // controlled recovery using the load-time reset bit: release reset, clear
                    // BLCG, then fall through to re-assert reset via `hold_reset`/`state_unload`.
                    Some((bit, mask, pmc)) if pmc & mask == 0 => {
                        if let Err(e) = Self::release_reset(io, pmc, mask) {
                            record(e);
                            continue;
                        }
                        match clock_gating::clear_blcg_for(io, ChipTable::Gp104, table) {
                            Ok(()) => self.nvenc_cg_loaded[idx] = false,
                            Err(e) => {
                                record(e);
                                if let Some(engine) = self.nvenc[idx].as_ref() {
                                    let _ = engine.regs().hold_reset(io, bit);
                                }
                                continue;
                            }
                        }
                    }
                    Some(_) => match clock_gating::clear_blcg_for(io, ChipTable::Gp104, table) {
                        Ok(()) => self.nvenc_cg_loaded[idx] = false,
                        // Keep engine out of reset so a retry can clear BLCG without PRI-faulting.
                        Err(e) => { record(e); continue; }
                    },
                }
            }
            if let Some(mut engine) = self.nvenc[idx].take() {
                let unload_res = match effective_bit {
                    Some(bit) if engine.active_reset_bit().is_some() => engine.state_unload(io, bit),
                    Some(bit) => engine.regs().hold_reset(io, bit),
                    None => Err(INVALID_STATE),
                };
                if let Err(e) = unload_res {
                    record(e);
                    self.nvenc[idx] = Some(engine);
                }
            }
            if !self.nvenc_cg_loaded[idx] && self.nvenc[idx].is_none() {
                self.nvenc_reset_bits[idx] = None;
            }
        }
        // Clear NVDEC0 BLCG before unloading/tearing down ACR (strict reverse of state_load).
        if self.nvdec_cg_loaded {
            match clock_gating::clear_blcg_for(io, ChipTable::Gp104, NVDEC_TABLE) {
                Ok(()) => self.nvdec_cg_loaded = false,
                Err(e) => {
                    record(e);
                    return first_err.map_or(Ok(()), Err);
                }
            }
        }
        if let Some(mut nvdec) = self.nvdec.take()
            && let Err(e) = nvdec.unload(io, &mut acr_teardown)
        {
            record(e);
            self.nvdec = Some(nvdec);
        }
        first_err.map_or(Ok(()), Err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nv_rs_core::gpu::{
        gp104_nvenc::{GP104_NVENC_ALLOC_PARAM_BYTES, GP104_NVENC_CLASS, GP104_NVENC_FUSE_REG},
        nvdec_gp104::GP104_NVDEC_CLASS,
        nvdec_hs_run::{CPUCTL, DMACTL, HWCFG1, PMC_ENABLE},
        video_falcon::{FALCON_IDLESTATE, FALCON_SCTL_LSMODE},
    };
    use nv_rs_core::le;
    use std::collections::BTreeMap;
    use std::vec::Vec;

    #[derive(Default)]
    struct MockIo { regs: BTreeMap<u32, u32>, writes: Vec<(u32, u32)>, reads: Vec<u32>, fail_w: Vec<(u32, Option<u32>)>, sticky_pmc: u32 }

    impl MockIo {
        fn gp104(fuse: u32) -> Self {
            let mut m = Self::default();
            m.regs.insert(GP104_NVENC_FUSE_REG, fuse);
            m.regs.insert(0x8_4240, FALCON_SCTL_LSMODE);
            for b in [0x1c_8000u32, 0x1c_c000] {
                for (o, v) in [(HWCFG1, 4), (0x108, 0x100), (0x118, 0x2), (0x294, 0x11)] { m.regs.insert(b + o, v); }
            }
            m
        }
    }

    impl RegisterIo for MockIo {
        fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
            self.reads.push(offset);
            Ok(*self.regs.get(&offset).unwrap_or(&0))
        }
        fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
            if self.fail_w.iter().any(|&(r, v)| r == offset && v.is_none_or(|x| x == value)) { return Err(INVALID_STATE); }
            self.writes.push((offset, value));
            self.regs.insert(
                offset,
                if offset == PMC_ENABLE { value | self.sticky_pmc } else if matches!(offset, 0x1c_8118 | 0x1c_c118) { value | 2 } else { value },
            );
            Ok(())
        }
    }
    impl ResetIo for MockIo {
        fn delay_us(&mut self, _: u32) {}
        fn timeout_start(&mut self) -> Result<(), NvStatus> { Ok(()) }
        fn timeout_check(&mut self, _: u32) -> Result<NvStatus, NvStatus> { Ok(NvStatus::OK) }
    }
    impl ClockGatingServices for MockIo {
        fn feature_state(&mut self, _: u32, _: u32) -> Result<u32, NvStatus> { Ok(0) }
        fn record_feature(&mut self, _: u32, _: u32, _: bool) -> Result<(), NvStatus> { Ok(()) }
        fn graphics_select(&mut self) -> Result<(), NvStatus> { Ok(()) }
        fn graphics_write32(&mut self, _: u32, _: u32) -> Result<(), NvStatus> { Ok(()) }
        fn nv042890(&mut self) -> Result<bool, NvStatus> { Ok(false) }
        fn nv042924(&mut self) -> Result<(), NvStatus> { Ok(()) }
        fn nv042925(&mut self) -> Result<(), NvStatus> { Ok(()) }
        fn child_slot_118(&mut self, _: bool) -> Result<(), NvStatus> { Ok(()) }
        fn child_slot_178(&mut self, _: u32) -> Result<bool, NvStatus> { Ok(false) }
        fn graphics_slot_c78(&mut self) -> Result<u32, NvStatus> { Ok(0) }
        fn graphics_slot_1038(&mut self) -> Result<(), NvStatus> { Ok(()) }
    }

    fn seg() -> ImageSegments {
        let mut raw = [0u8; 16];
        for (o, v) in [(0, 0), (4, 256), (8, 256), (12, 256)] { le::idx::put_u32(&mut raw, o, v); }
        ImageSegments::parse(&raw, 1024).unwrap()
    }
    fn slot(reset_bit: u8, addr: u64, segments: &ImageSegments) -> Gp104NvencSlotConfig<'_> {
        Gp104NvencSlotConfig { reset_bit, gpu_de0: 0x1340_00a1, skip_scrub: true, image_address: addr, segments, version: 0, pte_selector: 3, suppressed_classes: &[] }
    }
    fn classes() -> impl Iterator<Item = (u32, u32)> + Clone {
        [(GP104_NVENC_CLASS, 0xe97b_6c00), (GP104_NVENC_CLASS, 0xe97b_6c01)].into_iter()
    }
    const CG_IN: ClockGatingInputs = ClockGatingInputs { gpu_22c8: None, gpu_6d41: false };

    #[test]
    fn runtime_full_load_cg_order_guards_and_reverse_unload() {
        let s = seg();
        let mut io = MockIo::gp104(0);
        let mut rt: Gp104VideoRuntime<Vec<u32>> = Gp104VideoRuntime::new();

        let bad_pte = Gp104NvencSlotConfig { pte_selector: 4, ..slot(10, 0x10_0000, &s) };
        for pair in [
            (Some(slot(32, 0x10_0000, &s)), None),
            (Some(slot(10, 0x10_0000, &s)), Some(slot(10, 0x20_0000, &s))),
            (Some(slot(10, 0, &s)), None),
            (Some(slot(10, 0x10_0001, &s)), None),
            (Some(bad_pte), None),
            (Some(Gp104NvencSlotConfig { version: 0x40, ..slot(10, 1u64 << 40, &s) }), None),
        ] {
            let cfg = Gp104VideoLoadConfig { enable_nvdec: true, nvdec_ls_mode: true, nvdec_scrubbing: false, cg_inputs: CG_IN, nvenc: [pair.0, pair.1] };
            assert_eq!(rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])), Err(NvStatus::INVALID_ARGUMENT));
        }
        assert!(io.reads.is_empty() && io.writes.is_empty());

        let cfg = Gp104VideoLoadConfig { enable_nvdec: true, nvdec_ls_mode: true, nvdec_scrubbing: false, cg_inputs: CG_IN, nvenc: [Some(slot(10, 0x10_0000, &s)), Some(slot(11, 0x20_0000, &s))] };
        let pres = rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])).unwrap();
        assert!(pres.nvenc0 && pres.nvenc1 && rt.is_loaded() && rt.nvdec_cg_loaded() && rt.nvenc_cg_loaded(0) && rt.nvenc_cg_loaded(1));
        for (blcg, slcg) in [(0x8_5320u32, 0x8_4134u32), (0x1c_8f20, 0x1c_8134), (0x1c_cf20, 0x1c_c134)] {
            assert!(io.writes.iter().position(|w| w.0 == blcg).unwrap() < io.writes.iter().position(|w| w.0 == slcg).unwrap());
        }

        assert_eq!(rt.alloc_nvenc_channel(0, GP104_NVENC_CLASS, GP104_NVENC_ALLOC_PARAM_BYTES), Ok(1));
        assert_eq!(rt.state_unload(&mut io, [Some(10), Some(11)], |_| Ok(())), Err(NvStatus::STATE_IN_USE));
        assert_eq!(rt.free_nvenc_channel(0), Ok(0));
        let ops_before = io.writes.len();
        assert_eq!(rt.state_unload(&mut io, [Some(9), Some(11)], |_| Ok(())), Err(NvStatus::INVALID_ARGUMENT));
        assert_eq!(io.writes.len(), ops_before);
        let ready = rt.ready_nvenc_media(1, GP104_NVENC_CLASS).expect("ready token");
        assert!(rt.nvenc_media_contexts(1, ready).is_ok());

        // Failed NVENC1 BLCG clear latches nvenc_cg_loaded(1) and keeps PMC bit 11 out of reset.
        io.writes.clear();
        io.fail_w = vec![(0x1c_cf20, Some(0))];
        assert_eq!(rt.state_unload(&mut io, [Some(10), Some(11)], |_| Ok(())), Err(INVALID_STATE));
        assert!(!rt.is_loaded() && rt.needs_cleanup() && rt.nvenc_cg_loaded(1) && !rt.nvenc_cg_loaded(0) && !rt.nvdec_cg_loaded());
        assert_ne!(io.regs.get(&PMC_ENABLE).copied().unwrap_or(0) & (1 << 11), 0);
        assert_eq!(rt.alloc_nvenc_channel(1, GP104_NVENC_CLASS, GP104_NVENC_ALLOC_PARAM_BYTES), Err(INVALID_STATE));
        // Retry clears 0x1c_cf20 before resetting NVENC1 in PMC_ENABLE.
        io.fail_w.clear();
        io.writes.clear();
        rt.state_unload(&mut io, [Some(10), Some(11)], |_| Ok(())).unwrap();
        assert!(!rt.needs_cleanup() && !rt.nvenc_cg_loaded(1));
        let blcg_pos = io.writes.iter().position(|w| *w == (0x1c_cf20, 0)).unwrap();
        let pmc_pos = io.writes.iter().position(|w| w.0 == PMC_ENABLE && (w.1 & (1 << 11)) == 0).unwrap();
        assert!(blcg_pos < pmc_pos);
        assert_eq!((io.regs.get(&0x8_5320), io.regs.get(&0x1c_8f20), io.regs.get(&0x1c_cf20)), (Some(&0), Some(&0), Some(&0)));

        // Reload and verify reverse unload order (NVENC1 -> NVENC0 -> NVDEC0).
        rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])).unwrap();
        io.writes.clear();
        rt.state_unload(&mut io, [Some(10), Some(11)], |_| Ok(())).unwrap();
        let i1 = io.writes.iter().position(|w| *w == (0x1c_cf20, 0)).unwrap();
        let i0 = io.writes.iter().position(|w| *w == (0x1c_8f20, 0)).unwrap();
        let id = io.writes.iter().position(|w| *w == (0x8_5320, 0)).unwrap();
        assert!(i1 < i0 && i0 < id);
    }

    #[test]
    fn runtime_nvenc_alloc_requires_registered_owner_class() {
        let s = seg();
        let mut io = MockIo::gp104(0);
        let mut rt: Gp104VideoRuntime<Vec<u32>> = Gp104VideoRuntime::new();
        let suppressed = [GP104_NVENC_CLASS];
        let nv0 = Gp104NvencSlotConfig { suppressed_classes: &suppressed, ..slot(10, 0x10_0000, &s) };
        let cfg = Gp104VideoLoadConfig { enable_nvdec: false, nvdec_ls_mode: false, nvdec_scrubbing: false, cg_inputs: CG_IN, nvenc: [Some(nv0), Some(slot(11, 0x20_0000, &s))] };
        rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])).unwrap();

        // NVENC0 suppresses the class: invalid parameter size still returns INVALID_ARGUMENT first,
        // then the valid-sized request is rejected with INVALID_CLASS before incrementing alloc_count.
        assert_eq!(rt.alloc_nvenc_channel(0, 0, 0), Err(NvStatus::INVALID_ARGUMENT));
        assert_eq!(rt.alloc_nvenc_channel(0, GP104_NVENC_CLASS, GP104_NVENC_ALLOC_PARAM_BYTES), Err(INVALID_CLASS));
        assert_eq!(rt.nvenc(0).map(Gp104NvencEngine::alloc_count), Some(0));
        assert_eq!(rt.alloc_nvenc_channel(1, GP104_NVENC_CLASS, GP104_NVENC_ALLOC_PARAM_BYTES), Ok(1));
        assert_eq!(rt.free_nvenc_channel(1), Ok(0));
        rt.state_unload(&mut io, [Some(10), Some(11)], |_| Ok(())).unwrap();
        assert!(!rt.needs_cleanup());
    }

    #[test]
    fn runtime_partial_fuse_ls_gate_and_rollback_symmetry() {
        let s = seg();
        let mut io = MockIo::gp104(0x1); // fuse enables only NVENC1
        let cfg = Gp104VideoLoadConfig { enable_nvdec: true, nvdec_ls_mode: true, nvdec_scrubbing: false, cg_inputs: CG_IN, nvenc: [Some(slot(10, 0x10_0000, &s)), Some(slot(11, 0x20_0000, &s))] };
        let mut rt: Gp104VideoRuntime<Vec<u32>> = Gp104VideoRuntime::new();

        // LSMODE verification is deferred to `alloc_nvdec_channel` regardless of `nvdec_scrubbing`.
        io.regs.insert(0x8_4240, 0);
        io.reads.clear();
        for scrubbing in [false, true] {
            let load_cfg = Gp104VideoLoadConfig { nvdec_scrubbing: scrubbing, ..cfg };
            rt.state_load(&mut io, load_cfg, classes(), |_, n| Some(vec![0; n])).unwrap();
            assert!(rt.is_loaded() && rt.nvdec_cg_loaded() && rt.nvenc_cg_loaded(1));
            rt.state_unload(&mut io, [None, Some(11)], |_| Ok(())).unwrap();
            assert!(!rt.needs_cleanup());
        }
        assert!(!io.reads.contains(&0x8_4240));
        io.regs.insert(0x8_4240, FALCON_SCTL_LSMODE);

        // NVENC1 SLCG fault rolls back BOTH NVDEC0 (0x8_5320) and NVENC1 (0x1c_cf20) BLCG.
        io.fail_w = vec![(0x1c_c134, None)];
        assert_eq!(rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])), Err(INVALID_STATE));
        assert!(!rt.is_loaded() && !rt.needs_cleanup());
        assert_eq!((io.regs.get(&0x8_5320), io.regs.get(&0x1c_cf20)), (Some(&0), Some(&0)));

        // When SLCG and BLCG clear both fail while hold_reset succeeds, preserve
        // nvenc_cg_loaded(1) and keep the engine in reset after recovery attempt fails.
        io.fail_w = vec![(0x1c_c134, None), (0x1c_cf20, Some(0))];
        io.writes.clear();
        assert_eq!(rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])), Err(INVALID_STATE));
        assert!(!rt.is_loaded() && rt.needs_cleanup() && rt.nvenc_cg_loaded(1) && !rt.nvdec_cg_loaded());
        assert_eq!(rt.nvenc(1).and_then(Gp104NvencEngine::active_reset_bit), None);
        assert_eq!(io.regs.get(&PMC_ENABLE).copied().unwrap_or(0) & (1 << 11), 0);
        assert_eq!(io.regs.get(&0x1c_cf20), Some(&0xc042));
        assert!(io.writes.contains(&(0x1c_cf20, 0xc042)));
        // Retrying unload after faults clear recovers without manually modifying PMC_ENABLE:
        // release reset, clear BLCG, then re-assert reset.
        io.fail_w.clear();
        io.writes.clear();
        rt.state_unload(&mut io, [None, Some(11)], |_| Ok(())).unwrap();
        assert!(!rt.needs_cleanup() && !rt.nvenc_cg_loaded(1));
        let rel_pos = io.writes.iter().position(|w| w.0 == PMC_ENABLE && (w.1 & (1 << 11)) != 0).unwrap();
        let blcg_pos = io.writes.iter().position(|w| *w == (0x1c_cf20, 0)).unwrap();
        let hold_pos = io.writes.iter().position(|w| w.0 == PMC_ENABLE && (w.1 & (1 << 11)) == 0).unwrap();
        assert!(rel_pos < blcg_pos && blcg_pos < hold_pos);
        assert_eq!(io.regs.get(&0x1c_cf20), Some(&0));
        assert_eq!(io.regs.get(&PMC_ENABLE).copied().unwrap_or(0) & (1 << 11), 0);

        // Sticky PMC_ENABLE keeps cleanup latched; retry unload clears PMC and BLCG.
        io.sticky_pmc = 1 << 11;
        io.fail_w = vec![(0x1c_c134, None)];
        assert_eq!(rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])), Err(INVALID_STATE));
        assert!(!rt.is_loaded() && rt.needs_cleanup());
        assert_eq!(rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])), Err(NvStatus::STATE_IN_USE));
        io.sticky_pmc = 0;
        io.fail_w.clear();
        rt.state_unload(&mut io, [None, Some(11)], |_| Ok(())).unwrap();
        assert!(!rt.needs_cleanup() && !rt.nvenc_cg_loaded(1) && !rt.nvdec_cg_loaded());
        assert_eq!((io.regs.get(&0x8_5320), io.regs.get(&0x1c_cf20)), (Some(&0), Some(&0)));

        // If PMC_ENABLE reads back as a PRI fault, keep BLCG latched and skip BLCG writes.
        // Once readable again (even if 0 / in reset), retry recovers cleanly without manual edits.
        io.sticky_pmc = 1 << 11;
        io.fail_w = vec![(0x1c_c134, None), (0x1c_cf20, Some(0))];
        assert_eq!(rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])), Err(INVALID_STATE));
        assert!(rt.needs_cleanup() && rt.nvenc_cg_loaded(1));
        io.sticky_pmc = 0;
        io.fail_w.clear();
        io.regs.insert(PMC_ENABLE, 0xbadf_5044);
        io.writes.clear();
        assert_eq!(rt.state_unload(&mut io, [None, Some(11)], |_| Ok(())), Err(INVALID_STATE));
        assert!(rt.needs_cleanup() && rt.nvenc_cg_loaded(1));
        assert!(!io.writes.iter().any(|w| w.0 == 0x1c_cf20));
        io.regs.insert(PMC_ENABLE, 0);
        io.writes.clear();
        rt.state_unload(&mut io, [None, Some(11)], |_| Ok(())).unwrap();
        assert!(!rt.needs_cleanup() && !rt.nvenc_cg_loaded(1));
        assert_eq!(io.regs.get(&0x1c_cf20), Some(&0));
        assert_eq!(io.regs.get(&PMC_ENABLE).copied().unwrap_or(0) & (1 << 11), 0);
    }

    #[test]
    fn runtime_nvdec_channel_lifecycle_blcg_defer_and_pri_fault() {
        let mut io = MockIo::gp104(0x3); // fuse disables both NVENC instances
        let mut rt: Gp104VideoRuntime<Vec<u32>> = Gp104VideoRuntime::new();
        let cfg = Gp104VideoLoadConfig { enable_nvdec: true, nvdec_ls_mode: true, nvdec_scrubbing: false, cg_inputs: CG_IN, nvenc: [None, None] };

        // A PRI fault on FALCON_SCTL does not block state_load; alloc_nvdec_channel fails closed
        // after lazy ACR bootstrap before touching ITFEN or CPUCTL.
        let alloc_cfg = nv_rs_core::gpu::nvdec_gp104::Gp104NvdecAllocConfig { class_id: GP104_NVDEC_CLASS, bootvec: 0, max_polls: 4, delay_us: 1 };
        io.regs.insert(0x8_4240, 0xbadf_5044);
        io.reads.clear();
        let pres = rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])).unwrap();
        assert!(!pres.any_present() && rt.is_loaded() && rt.nvdec_cg_loaded());
        assert!(!io.reads.contains(&0x8_4240));
        io.writes.clear();
        let (mut pri_booted, mut pri_torn_down) = (false, false);
        assert_eq!(
            rt.alloc_nvdec_channel(&mut io, |_| {}, alloc_cfg, |_| { pri_booted = true; Ok(()) }),
            Err(INVALID_STATE)
        );
        assert!(pri_booted && rt.nvdec().map(Gp104NvdecEngine::alloc_count) == Some(0));
        assert!(!io.writes.iter().any(|&(r, _)| matches!(r, 0x8_4048 | 0x8_4100)));
        rt.state_unload(&mut io, [None, None], |_| { pri_torn_down = true; Ok(()) }).unwrap();
        assert!(!rt.needs_cleanup() && !rt.nvdec_cg_loaded() && pri_torn_down);

        io.regs.insert(0x8_4240, FALCON_SCTL_LSMODE);
        io.regs.insert(0x8_4000 + DMACTL, 1);
        io.regs.insert(0x8_4000 + CPUCTL, 0);
        io.regs.insert(0x8_4000 + FALCON_IDLESTATE, 0);
        let pres = rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])).unwrap();
        assert!(!pres.any_present() && rt.is_loaded() && rt.nvdec_cg_loaded());

        let (mut acr_booted, mut acr_torn_down) = (false, false);
        assert_eq!(rt.alloc_nvdec_channel(&mut io, |_| {}, alloc_cfg, |_| { acr_booted = true; Ok(()) }), Ok(1));
        assert!(acr_booted);
        assert_eq!(rt.state_unload(&mut io, [None, None], |_| { acr_torn_down = true; Ok(()) }), Err(NvStatus::STATE_IN_USE));
        assert!(!acr_torn_down);
        assert_eq!(rt.free_nvdec_channel(GP104_NVDEC_CLASS), Ok(0));

        io.fail_w = vec![(0x8_5320, Some(0))];
        assert_eq!(rt.state_unload(&mut io, [None, None], |_| { acr_torn_down = true; Ok(()) }), Err(INVALID_STATE));
        assert!(!rt.is_loaded() && rt.needs_cleanup() && rt.nvdec_cg_loaded() && !acr_torn_down);

        io.fail_w.clear();
        rt.state_unload(&mut io, [None, None], |_| { acr_torn_down = true; Ok(()) }).unwrap();
        assert!(!rt.needs_cleanup() && !rt.nvdec_cg_loaded() && acr_torn_down);
    }

    #[test]
    fn runtime_nvdec_cold_load_defers_lsmode_until_acr_bootstrap() {
        let s = seg();
        let mut io = MockIo::gp104(0);
        io.regs.insert(0x8_4240, 0); // cold boot: LSMODE clear before ACR bootstrap
        io.regs.insert(0x8_4000 + DMACTL, 1);
        io.regs.insert(0x8_4000 + CPUCTL, 0);
        io.regs.insert(0x8_4000 + FALCON_IDLESTATE, 0);
        let cfg = Gp104VideoLoadConfig {
            enable_nvdec: true,
            nvdec_ls_mode: true,
            nvdec_scrubbing: false,
            cg_inputs: CG_IN,
            nvenc: [Some(slot(10, 0x10_0000, &s)), Some(slot(11, 0x20_0000, &s))],
        };
        let alloc_cfg = nv_rs_core::gpu::nvdec_gp104::Gp104NvdecAllocConfig {
            class_id: GP104_NVDEC_CLASS,
            bootvec: 0,
            max_polls: 4,
            delay_us: 1,
        };
        let mut rt: Gp104VideoRuntime<Vec<u32>> = Gp104VideoRuntime::new();

        // Cold load succeeds with LSMODE clear and brings up both NVENC instances.
        let pres = rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])).unwrap();
        assert!(pres.nvenc0 && pres.nvenc1 && rt.is_loaded());
        assert!(rt.nvdec_cg_loaded() && rt.nvenc_cg_loaded(0) && rt.nvenc_cg_loaded(1));
        assert!(!io.reads.contains(&0x8_4240));

        // If ACR bootstrap leaves LSMODE clear, alloc_nvdec_channel still fails closed.
        io.writes.clear();
        assert_eq!(
            rt.alloc_nvdec_channel(&mut io, |_| {}, alloc_cfg, |_| Ok(())),
            Err(INVALID_STATE)
        );
        assert_eq!(rt.nvdec().map(Gp104NvdecEngine::alloc_count), Some(0));
        assert!(!io.writes.iter().any(|&(r, _)| matches!(r, 0x8_4048 | 0x8_4100)));
        rt.state_unload(&mut io, [Some(10), Some(11)], |_| Ok(())).unwrap();

        // When ACR bootstrap establishes LSMODE, cold load -> alloc -> teardown (clearing LSMODE)
        // -> reload -> alloc succeeds cleanly.
        let mut boots = 0u32;
        let mut teardowns = 0u32;
        for _ in 0..2 {
            assert_eq!(io.regs.get(&0x8_4240).copied(), Some(0));
            io.reads.clear();
            rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])).unwrap();
            assert!(!io.reads.contains(&0x8_4240));
            assert_eq!(
                rt.alloc_nvdec_channel(&mut io, |_| {}, alloc_cfg, |m| {
                    boots += 1;
                    m.regs.insert(0x8_4240, FALCON_SCTL_LSMODE);
                    Ok(())
                }),
                Ok(1)
            );
            assert_eq!(rt.free_nvdec_channel(GP104_NVDEC_CLASS), Ok(0));
            rt.state_unload(&mut io, [Some(10), Some(11)], |m| {
                teardowns += 1;
                m.regs.insert(0x8_4240, 0);
                Ok(())
            })
            .unwrap();
            assert!(!rt.needs_cleanup());
        }
        assert_eq!((boots, teardowns), (2, 2));
    }

    #[test]
    fn runtime_reset_bit_retained_and_blcg_reset_recovery() {
        let s = seg();
        let mut io = MockIo::gp104(0x1); // fuse enables only NVENC1
        let cfg = Gp104VideoLoadConfig {
            enable_nvdec: false,
            nvdec_ls_mode: false,
            nvdec_scrubbing: false,
            cg_inputs: CG_IN,
            nvenc: [None, Some(slot(11, 0x20_0000, &s))],
        };
        let mut rt: Gp104VideoRuntime<Vec<u32>> = Gp104VideoRuntime::new();

        // SLCG and BLCG clear fail while hold_reset succeeds: engine.active_reset_bit() is None,
        // NVENC1 is in reset, and the runtime retains bit 11 with the pending BLCG latch.
        io.fail_w = vec![(0x1c_c134, None), (0x1c_cf20, Some(0))];
        assert_eq!(rt.state_load(&mut io, cfg, classes(), |_, n| Some(vec![0; n])), Err(INVALID_STATE));
        assert!(rt.needs_cleanup() && rt.nvenc_cg_loaded(1));
        assert_eq!(rt.nvenc(1).and_then(Gp104NvencEngine::active_reset_bit), None);
        assert_eq!(io.regs.get(&PMC_ENABLE).copied().unwrap_or(0) & (1 << 11), 0);

        // Mismatched or missing reset bit is rejected BEFORE any MMIO even when active_reset_bit is None.
        io.reads.clear();
        io.writes.clear();
        assert_eq!(rt.state_unload(&mut io, [None, Some(10)], |_| Ok(())), Err(NvStatus::INVALID_ARGUMENT));
        assert_eq!(rt.state_unload(&mut io, [None, None], |_| Ok(())), Err(NvStatus::INVALID_ARGUMENT));
        assert!(io.reads.is_empty() && io.writes.is_empty());

        // Recovery releases reset and clears BLCG, then fails re-asserting reset: BLCG latch clears
        // while engine and retained reset bit stay latched so retry finishes hold_reset.
        io.fail_w = vec![(PMC_ENABLE, Some(0))];
        io.writes.clear();
        assert_eq!(rt.state_unload(&mut io, [None, Some(11)], |_| Ok(())), Err(INVALID_STATE));
        assert!(!rt.nvenc_cg_loaded(1) && rt.nvenc(1).is_some() && rt.needs_cleanup());
        assert_eq!(io.regs.get(&0x1c_cf20), Some(&0));
        let rel_pos = io.writes.iter().position(|w| w.0 == PMC_ENABLE && (w.1 & (1 << 11)) != 0).unwrap();
        let blcg_pos = io.writes.iter().position(|w| *w == (0x1c_cf20, 0)).unwrap();
        assert!(rel_pos < blcg_pos);

        // Retained reset bit is still enforced before MMIO while only hold_reset remains pending.
        io.reads.clear();
        io.writes.clear();
        assert_eq!(rt.state_unload(&mut io, [None, Some(10)], |_| Ok(())), Err(NvStatus::INVALID_ARGUMENT));
        assert!(io.reads.is_empty() && io.writes.is_empty());

        // Retry completes hold_reset cleanly and clears all retained state.
        io.fail_w.clear();
        io.writes.clear();
        rt.state_unload(&mut io, [None, Some(11)], |_| Ok(())).unwrap();
        assert!(!rt.needs_cleanup() && rt.nvenc(1).is_none() && !rt.nvenc_cg_loaded(1));
        assert_eq!(io.regs.get(&PMC_ENABLE).copied().unwrap_or(0) & (1 << 11), 0);
    }
}
