# integration/all

Throwaway branch on paulsmitz1/nvdriver: upstream `master` plus every open PR we work on (ours and the
others' V100/P100/P4 PRs we build on), joined with `git merge --no-ff`, so the whole stack is built and
tested together on V100, P100 and P4. It is rebuilt from scratch whenever master or an included PR head
moves; it is not a pull request and is not meant to be merged. Every commit keeps its author; the only
commits of this branch are the merges, the integration fix commits and this file.

Order: the bases first (#5014, #5015, #5011), then the others' PRs, then ours. PRs stacked on others come
after their bases. A PR that carries its own copy of a PR below it is merged three-way from that copy
(see Conflicts), so only its own commits land.

Round 3 (this head): rebuilt on origin/master 4f7204197 with the PR heads of 2027-01-02 02:20Z.

## Included (merge order, head)

| # | PR | Author | Head | How |
|---|---|---|---|---|
| 1 | #5014 (fork/p100/5014-fixes-2 = notjpeg/nvdriver#2) | notjpeg (our master merge and CodeRabbit fixes on top) | 6b2d2a363 | contains the #5014 head aae717cc5 |
| 2 | #5015 | h4rm0n1c | 2c99a4f05 | |
| 3 | #5011 | notjpeg | 244ba4c63 | |
| 4 | #4999 | notjpeg | 4ca5adc5d | |
| 5 | #5002 | notjpeg | 0558c9402 | |
| 6 | #5109 | notjpeg | a89215fc8 | |
| 7 | #5050 | notjpeg | 03d7e7a78 | |
| 8 | #5108 | notjpeg | 99c6ed6f8 | |
| 9 | #5249 | Rewindiam | 98fbccb57 | |
| 10 | #4067 | JoshyDo | b62096ee6 | |
| 11 | #4282 | JoshyDo | c3ce0bfb1 | |
| 12 | #4314 | JoshyDo | 784a64fd8 | |
| 13 | #4331 | JoshyDo | 619befcf0 | |
| 14 | #3989 (draft) | tbbuck | d732d1bae | |
| 15 | #5459 | Stshm | d947b2d1b | |
| 16 | #2074 (fork/rebase/2074) | riony | b41a35392 | our newer rebase; the upstream head is 2d41e47fc (our round-2 rebase) |
| 17 | #5121 | LabDennis | 0c15cb3a8 | |
| 18 | #5126 | LabDennis | 8706da596 | |
| 19 | #5218 | LabDennis | 78eaf8713 | |
| 20 | #5253 | LabDennis | 1e20918ca | |
| 21 | #5271 | forkymcforkface | f94156c79 | |
| 22 | #5361 | forkymcforkface | 547ec5cec | |
| 23 | #5420 | forkymcforkface | 56366ff85 | |
| 24 | #5476 | forkymcforkface | a4d191a9b | |
| 25 | #5142 | paulsmitz1 | 51b851e53 | three-way, base b038f15dd |
| 26 | #5140 | paulsmitz1 | 3515ac8ff | |
| 27 | #5484 | paulsmitz1 | 14157f676 | three-way, synthetic base d6ba58197 |
| 28 | #4964 | paulsmitz1 | 1d7dc7003 | |
| 29 | #5201 | paulsmitz1 | 4b4ab74d0 | |
| 30 | #5082 | paulsmitz1 | 47dc21995 | |
| 31 | #5085 | paulsmitz1 | 68008a627 | |
| 32 | #5499 | paulsmitz1 | 58a7f80ab | |
| 33 | #5507 (draft) | paulsmitz1 | 359f1bcb3 | |
| 34 | #5509 (draft) | paulsmitz1 | 482e93b80 | |
| 35 | #5510 (draft) | paulsmitz1 | f58a4f063 | three-way, base 23c20b6d8 |
| 36 | #5514 (draft) | paulsmitz1 | b0bc05e34 | three-way, base f58a4f063 (the #5510 head) |
| 37 | #5516 (draft) | paulsmitz1 | 8b3d86350 | three-way, base 56c6644d0 |

Dropped since round 2 because they are in master now: #5148 (8414bddda), #5470 (0f2325637), #5473 (289f30e51),
#5489 (eb6a99783), #5491 (26bc6d4a4). Dropped in round 2: #5479, #5485, #5487, #5488, #5490, #5492, #5493, #5494.

Not included:
- `local/*` branches: none is marked works-locally in hw-results/UPSTREAM-PLAN.md yet (as in round 2).
- #5483 (licence switch to MITNC-1.1): built on top of this branch as `integration/license-check`; see
  hw-results/LICENSE-IMPACT.md.
- New others' Pascal PRs since round 2, not tried yet: #5512 (morebrackets, SXM2 P100 P-state clocks), #5517
  (notjpeg, GP100 rail-target validation), #5518 (notjpeg, cold POST by default on 15f8).

## Conflicts and how they were resolved

Round 1 (kept):

- #5015 into (master + #5014): `src/nvidia/kernel/adapter_start.rs` 200 ms tick: #5015 removes the GP102 `recheck_parked_stall` (it replaces gp102_events/gp100_events with host_events); #5014 adds `gp100_signed_gr::check_in_use`. Kept #5014's check, dropped the GP102 recheck as #5015 intends. `src/nvidia/src/gpu.rs`: module list, kept `gp100_power_sensor` (master) and `gp100_pfifo_intr` (#5015), `gp100_nonstall` removed as #5015 does.
- #5011: `rmapi_engine.rs` (2 hunks) StormGuardedServicer: kept `leaving_pfifo(self.pfifo_left_by_irq())` from #5015 (it adds the MMU-fault bit when #5015 owns PFIFO) and added #5011's `.with_pascal_mmu_records(pascal_mmu_records)`. `gv100_irq_service.rs` constants: kept `PFIFO_INTR_EN_0` (#5015 `gp100_pfifo_intr` uses it) and #5011's `PFIFO_INTR_MMU_FAULT_ID`/`_RECORD`/`_STRIDE`; one doc comment for `PFIFO_INTR_0_MMU_FAULT`.
- #5002 on #4999 (both notjpeg, `0xc0e10101`): `nvml_ctrl.rs` `fb_c0e1_get_ecc_counts`: kept #4999's rule (header from hardware geometry, as stock `_nv044867rm` overwrites the caller header) and #5002's live LTC slices (2 slices when the LTC sample is valid, refused otherwise); the caller-room clamp of #5002 is dropped. `gpu_tests.rs`: header `[2,2,16]` on OK and untouched zeros on refusal, plus #5002's LTC slot checks. `docs/STOCK_DIVERGENCES.md` SD-148: #5002's text plus #4999's header-overwrite sentence. `adapter_start.rs`: kept `gp100_ltc_poll`, dropped `gp102_events_started` (removed by #5015). `gpu.rs`: added `gp100_ltc_ecc`, not `gp100_nonstall` (deleted by #5015).
- #5050: `gpu.rs` module list only (added `gp100_pmu_tables`).
- #5108: module list union only in src/nvidia/src/gpu.rs.
- #4331 on #4282 (JoshyDo): `tests/offline/test_mock_gv100_diff.py`, both add a test at the same place in `OracleReportTests`; kept both (4 passed locally).
- #3989 (tbbuck): `tests/offline/test_pmu_volt_rail_status.rs` test fixture: master keeps `retained_p0` (always retained), #3989 adds `p0_journal` (retained only with a fault reservation). The fixture now sets both, clears both, and `retained_gv100_p0` returns master's `retained_p0`; #3989's own assertions read `p0_journal` directly.
- #5148 (zansatsu0) on #5011: `gv100_irq_service.rs` tests: both append tests at the end of `mod tests` and git split the hunks mid-function. Kept #5011's Pascal MMU-record tests whole and appended #5148's 655 lines of PFIFO_SCHED_ERROR breaker tests after them; non-test code merged clean.
- #2074 (riony, fork/rebase/2074 = our rebase of it on master): `rmapi_engine.rs` tests only: #5011 and #2074 each add tests at the end of `mod tests`; kept both.
- #5218 on #5126 (LabDennis): `adapter_start.rs` tests: #5126 renamed the flush test and `prepare_gp100_runtime_flush` to `prepare_pascal_runtime_flush(chip, ..)`; #5218 replaced the same test with its retained-page test. Kept both tests; #5218's test now calls `prepare_pascal_runtime_flush(ChipId::Gp104, ..)` (its fixture is a GP104, 10de:1bb1, so no GP100 HBM baseline is read, as before).
- #5253 (LabDennis, GP104 golden GR handoff): `adapter_start.rs` runtime stop: took #5253's order (PMU I2C session stopped after `deactivate_runtime`, `retain_unstopped` when the engines did not retire) and dropped #5253's explicit `gp102_events::stop` / `gp100_events::stop` calls, because #5015 deletes those modules and stops the events through `host_events` with the IRQ owner; `stop_err` is the PMU stop result alone. `rmapi_node.rs`: took #5253's `with_rmapi_node_lock_from_api` and `install_legacy_golden_gr` as is.
- #5271 (forkymcforkface, GP104 OBJMC StateLoad): `adapter_start.rs`: #5271 moves the `pascal_ecc_mask` definition earlier; kept its move and #5002's `gp100_ltc_poll` next to the old place. At runtime stop: kept #5014's `retire_signed_slot` first, then #5271's GP104 MC engine restore (which checks `retired.is_ok()` after it).
- #5420 (forkymcforkface, GP104 dynamic BAR1) on #2074: `rmapi_engine.rs` quiescence checks and device-removed reset: kept both sides (#2074's `p2p_clean`/P2P cleanup counters and #5420's `gp104_bar1_limit_pending`/`gp104_dyn_bar1_prev_limit`).
- #5140: module list union only in src/nvidia/src/gpu.rs.
- #5085 on #5082: `tools/vm/run_vfio_guest.py` self-check: both add a block numbered 4b; the one merged second (#5085, PCI hole floor) is renumbered 4c, as the #5082/#5085 owner asked (applied by git rerere from the recorded resolution).
- #5489 (ours, P4 MCLK check): `adapter_start.rs`: kept #5489's `gp104_mclk_check_start` before #5014's signed-GR `log_running`/no-compute log branch. `docs/STOCK_DIVERGENCES.md`: #5201 and #5489 add sections at the same place; kept both.


Round 2 (kept where the code has not moved):

- #5142: three-way from the end of its own replay of #5014/#5015/#5011, so only its own commits land. The two
  #5142 commits that fix #5015's code a second way (retry of a failed standalone arm; switch-timeout poll whenever
  PFIFO is not live) stay out, #5015's side wins; e9c117ed1 (a channel start waits while its MMU cleanup is
  unconfirmed) is in.
- #5484: owners' code kept where #5484 fixes the same thing again (shared PMC bit: #5142; unconfirmed blocks:
  #5011's `retained_blocks`); `docs/STOCK_DIVERGENCES.md` SD-5484 from #5484, SD-5271 kept.
- #5499: `docs/MODULE_PARAMETERS.md` both entries; `ffi.c` union of the fixture stubs.
- #5510: #5507's side of SD-5487b / `reads_pcfg_mirror`; `ffi.c` #5510's `idle_pstate` fixture replaces the plain
  stubs.
- #5516: Makefile export list union (`rmapi_set_gp100_bar1_p2p`); device-removed reset keeps both sides.

Round 3 (this build). The round-1/2 resolutions were replayed by git rerere where the code had not moved. What
changed:

- #5014 comes from fork/p100/5014-fixes-2 (6b2d2a363, notjpeg/nvdriver#2: #5014's head aae717cc5 + a master
  merge + the last CodeRabbit fixes). Merged clean on master.
- #5011: the two `StormGuardedServicer` calls in `rmapi_engine.rs` take #5015's `leaving_pfifo(self.pfifo_left_by_irq())`
  and #5011's `.with_pascal_mmu_records(pascal_mmu_records)` (round-1 rule; master's `channel_intr_bit()` is
  #5015's base). `pci_ptr` (master) and #5011's `retain_block`/`take_retained_block`/`retained_block_clear` both
  kept. `gv100_irq_service.rs`: `PFIFO_INTR_EN_0` and #5011's fault-record constants, one doc comment for
  `PFIFO_INTR_0_MMU_FAULT`; tests: #5011's Pascal MMU-record tests, then master's #5148 PFIFO_SCHED_ERROR tests
  (#5148 is master now; same order as round 2).
- #2074: both sides append tests at the end of `rmapi_engine.rs`'s `mod tests`; kept both (the first build kept
  the module's closing brace between them, fixed in a60a3eb40 and in the rerere record).
- #5218 (new head 78eaf8713): round-1 rule, both tests kept; every `prepare_gp100_runtime_flush(` in #5218's test
  is #5126's `prepare_pascal_runtime_flush(ChipId::Gp104, ` (with its `ChipId` import).
- #5271: #5271's move of `pascal_ecc_mask` kept, #5002's `gp100_ltc_poll` at the old place; at the runtime stop
  #5014's `retire_signed_slot` first, then #5271's GP104 MC restore (round-1 rule).
- #5142 (head 51b851e53): the same 40 own commits as round 2's 2fdd99cbb (`git range-diff`: all equal), rebased on
  master eb6a99783 with its replay of #5014/#5015/#5011 in front. Three-way merge with base b038f15dd (the last
  replay commit), second parent the #5142 head. 17 files conflict; each took round 2's resolution (21f11ece6)
  carried onto the new heads (`git merge-file`: round-2 result, round-2 base 53341da20, this round's base). 14 came
  out with no hunk left. The other three:
  - `docs/INSTALL.md` P100 state: #5142's text ("CUDA runs on the PCIe 16 GB board with gp100_signed_gr=1 ...
    without it, and on the other boards ..."); it already covers #5014's new "16 GB board only" sentence.
  - `docs/STOCK_DIVERGENCES.md` signed-GR entry: #5142's channel text plus #5014's new "has attempted to retire
    the signed session. That attempt can fail ..." wording.
  - `host_events_tests.rs`: #5142's top-half tests and #5015's new `a_standalone_interrupt_with_nothing_pending_is_rearmed`, both.
  The merge has 27 files and +1736/-243 lines, round 2's had +1735/-242.
- #5484 (head 14157f676): it now merges #5142 2fdd99cbb, master 8fbbd9302 and eb6a99783, and Joshua's 537baf9c5
  under itself, on an older #5140 (cbed1a3ea). Three-way with a synthetic base d6ba58197 (kept as
  `refs/integration/base-5484` in the worktree): #5142 51b851e53 (the same commits as 2fdd99cbb, on eb6a99783)
  + master 0f2325637 (#5484's newest master) + #5140 cbed1a3ea; `gpu.rs` and `gv100_irq_service.rs` of the base
  are #5484's (there #5484 only moves #5142's tests, 146 lines out and the same 146 in). #5484's own change is then
  12 files, +734/-23. Conflicts, owners win:
  - `host_events.rs` and `rmapi_engine.rs`: the owners' code is kept whole. #5484 fixes three things that other
    PRs already fix: the shared GR/LCE PMC bit (#5142's 51b851e53), the re-arm of a standalone MSI that finds a
    healthy empty status (#5015's new c1650f1bf; #5484's 124dcda28 `top_read`), and unconfirmed instance blocks
    (#5011's `retained_blocks`; #5484's `unconfirmed_blocks`/`retry_unconfirmed_blocks` and its test
    `a_quarantined_instance_block_is_released_only_after_its_cleanup`). #5484's two host_events tests
    (`top_keeps_a_pmc_bit_that_a_sibling_acknowledged`, `an_empty_nonstall_status_rearms_the_msi_only_when_no_thread_is_woken`)
    are kept and pass on the owners' code.
  - `docs/STOCK_DIVERGENCES.md` SD-5140: #5140's new text (5 new commits on top of cbed1a3ea), and #5484's last
    sentence ("`gp100_gpc_ndiv` calls it from the runtime (SD-5484)").
  - Kept as merged: #5484's signed-GR `retire_with`/`after_failure`, `gp100_gpc_ndiv`, `Makefile` (the stray `>`
    of round 2 is gone), its tests.
- #5499 (new head 58a7f80ab): `kernel/gpu.rs` `KernelGpu` fields, initialiser and handoff `ptr::write`s: #5271's
  GP104 MC baseline fields and #5499's `p4_clock_retained`, both.
- #5510: three-way from 23c20b6d8; the 6 conflicting files took round 2's resolution (7d8afffa7) carried onto the
  new heads. Two doc hunks left, where #5484's new AER text ("while the link still accepts MMIO ... stays refused
  until the module is reloaded") meets #5510's idle sentence in `gp100_gpc_ndiv` (`docs/MODULE_PARAMETERS.md`)
  and in SD-5484: both sentences.
- #5514: three-way from f58a4f063. `docs/MODULE_PARAMETERS.md`: #5514's boost sentence with #5484's AER wording.
- #5516 (new head 8b3d86350, one new commit): three-way from 56c6644d0, round-2 rules (Makefile export union,
  device-removed reset both sides). The VRAM window `let`: #5516's `#[cfg(nv_rs_edu_guest)] let _ = video_last;`
  on the already-used `video_last`.
- #5015, #5002, #5050, #5108, #4331, #3989, #5253, #5420, #5140, #5085: settled by the recorded resolutions (rerere)
  and the module-list union. #4999, #5109, #5249, #4067, #4282, #4314, #5459, #5121, #5126, #5361, #5476, #4964,
  #5201, #5082, #5507, #5509: clean.

## Integration-only fixes (commits on this branch, signed off as paulsmitz)

- 1f221b56a: rustfmt of the #4999/#5002 ECC reply in `nvml_ctrl.rs` (#5499's head is formatted now).
- 03ba00349: `rmapi_engine.rs` drops #5014's `channels_closed` check and its test (#5142 removes the field);
  `rmapi_node.rs` drops the first, unused set of legacy activation locals and a nested `unsafe`;
  `adapter_start.rs` drops `gp102_events_started`. (#5253's new head installs the golden GR out of line itself.)
- c6913a3ee: kernel-object gate (`check_kernel_module.py`): #5271's GP104 OBJMC load (`gp104_mc_load`), #5002's
  empty ECC sample and LTC poll, and #5249's GP100 `0x20800147` arm (`gp100_engine_partnerlist_control`) out of
  line. Round 2's `install_gp104_golden_gr` is dropped: #5253's new `attach_gp104_golden_handoff_for_boot` does it.
  #5420's GP104 BAR1 test passes #5142's `graphics` argument as `None`.
- dcce1bf97: #5489's MCLK snapshot (master now) on the heap (`on_heap_if`). #5499's new head keeps its P4 clock on
  the heap itself (`P4ClockSlot`), so round 2's P4 half is gone and `P4Clock::stop` keeps #5499's `mut self`.
- 0543b1bfe: `a_pascal_poll_keeps_a_pfifo_error_until_it_can_report_it` (#5015's test) binds a kernel-unit IRQ
  slot instead of the mock PCI pointer (#5011 quiesces that handle; round-2 bisect).
- 8a96514e8: `test_gpu_owner_host.py`'s `struct pci_dev` mock gets `subsystem_vendor`, `subsystem_device` and
  `pci_name()` for #5459's V100 DBI check. (#5484 reads `retire_with` in its own test now.)
- 9ba653dc6: `test_pmu_startup_budget.py` drops #5459's `v100_dbi_workaround` block from the extract it compiles.
- a1369c2c8 (new): no `pub mod gp100_nonstall;` in `src/nvidia/src/gpu.rs`. The module-list union of the #5015
  merge put it back, but #5015 deletes the file; nothing compiled.
- a60a3eb40 (new): one closing brace of `rmapi_engine.rs`'s `mod tests` after the #2074 tests (my #2074 resolution
  left the module's brace between the #5011 and #2074 tests).
- d5669c54b (new): one set of `nv_rs_idle_pstate` / `nv_rs_idle_pstate_delay_s` in `tests/kernel-unit/ffi.c`:
  #5510's fixture, not also the plain stubs (round-2 rule; the three-way merge left both).
- 660ab1607 (new): #5015's new head makes `HostEvents::top` return `Option<bool>` (`None`: the status does not
  read). #5142's `top_shared_gr_and_ce_bit_is_not_masked_when_one_source_clears` and three
  `top_rejects_pri_fault_word_*` tests, and #5484's `top_keeps_a_pmc_bit_that_a_sibling_acknowledged`, still
  treat it as a bool; they compare with `Some(true)` now.

## Linux checks (c6400-node2, no KCFLAGS)

fmt, clippy (`--workspace --all-targets -D warnings`), `cargo test --workspace --lib`, `make modules` (with the kernel-object gate), the full `tools/test_kernel_unit.sh` and `tests/offline`, all on c6400-node2 under /tmp. The results for each head are in hw-results/INTEGRATION-CONFLICTS.md ("Linux set" lines), because this file is part of the head it would describe.

## Left out

- #5469 (Rewindiam, gp100 board power cap governor): left out. Its new head 79c8d7798 is rebased on master and no longer carries the copy of #5468, but it still adds `src/nvidia/src/gpu/gp100_power_cap.rs` (+tests), and #5108 (notjpeg, merged earlier here) adds a different module with the same path and purpose (add/add conflict in that file, plus `gpu.rs` and SD). Needs: agree with #5108 on one `gp100_power_cap` module.
- #5250 (Rewindiam): not tried. Superseded by its own split (#5468 merged, #5469).
- #5018 (notjpeg, P100 board-power sensor): not tried. master has #5468's `gp100_power_sensor.rs` at the same path.
- #5259 (tolgaguensal-lab, "Pascal bar1 identity map", 100 files, empty template body): not tried; #5257 by the same author is the scoped version and is used instead.
- #3979 (tbbuck, qualify the live rail before boosting past 1290 MHz): left out. Its base is 331 commits behind master, and master has since rewritten the same code in `src/nvidia/src/gpu/gv100_p0_boost.rs` (#5031 "above 1290 MHz the rail follows the V/F curve of the card", #5173 clock_order): 15 conflict hunks in that file. #5031 looks like it covers much of the same goal, so a sensible merge needs the author to rebase and say what is left on top of #5031. Our #5479 (boost) is in this tree instead.
- #3993 (tbbuck, keep stall interrupt recovery pending after partial rearm): left out. Base is 360 commits behind master; master moved the GV100 block out of `src/nvidia/kernel/ga10x_events.rs` (the PR edits ~870 lines there) and reworked the stall/PFIFO servicer in `rmapi_engine.rs` (7 hunks) and `gv100_irq_service.rs` (7 hunks). About 1400 conflict lines in the IRQ core; resolving them without the author risks a wrong IRQ path. Needs a rebase by the author.
- #5257 (tolgaguensal-lab, Pascal BAR1 identity map around USERD, KMS buffers inside it): left out. Master rewrote the USERD BAR1 span it edits (`rmapi_engine.rs`, now `UserdSpan` with a Maxwell page-table path) and `kernel-open/nvidia-modeset/nvidia_rs_modeset.c` moved (4 hunks), about 450 conflict lines. The KMS half is display, which is outside this branch's LLM/ffmpeg scope. Needs a rebase by the author on the new `UserdSpan`.
