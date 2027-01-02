# integration/all

Throwaway branch on paulsmitz1/nvdriver: upstream `master` plus every open PR we work on (ours and the
others' V100/P100/P4 PRs we build on), joined with `git merge --no-ff`, so the whole stack is built and
tested together on V100, P100 and P4. It is rebuilt from scratch whenever master or an included PR head
moves; it is not a pull request and is not meant to be merged. Every commit keeps its author; the only
commits of this branch are the merges, the integration fix commits and this file.

Order: the bases first (#5014, #5015, #5011), then the others' PRs, then ours. PRs stacked on others come
after their bases. A PR that carries its own copy of a PR below it is merged three-way from that copy
(see Conflicts), so only its own commits land.

Round 11 (this head): rebuilt on origin/master 485641e81 with the PR heads of 2027-01-02 11:25Z, h4rm0n1c/nvdriver#3
(our fork/p100/5015-host-nonstall) on top of #5015, and our new #5619 (the P4 CUDA start, the freeze exception) last.
Round 10 (47f737cf1) was on master 486df3bd5 with the heads of 10:05Z. Round 9 (a9e4dc425) was on master
2b17db70d with the heads of 09:25Z. Round 8 (6acbb260e) was on master
be13fee54 with the heads of 08:35Z. Round 7 (7e5200771, master 7b9cf25f1,
#5142's rebase 4eb08cf46) was tested on node2 but not pushed: round 8 was ready within the hour. Round 6
(b241fb978) was on master 3f876a447 with the heads of 06:45Z. Round 5 (e6035b9a4) was on master
f0421b787 with the heads of 05:45Z. Round 4 (740ae0dfd)
was on master fa80e4fd4 with the heads of 04:10Z, round 3 (e3ea5f641) on master 4f7204197 with those of 02:20Z.

## Included (merge order, head)

| # | PR | Author | Head | How |
|---|---|---|---|---|
| 1 | #5014 (fork/p100/5014-fixes-2 = notjpeg/nvdriver#2) | notjpeg (our CodeRabbit fixes on top) | 69d5bf8d4 | the #5014 head d5c22e971 + 4 fixes (rebased in round 10, as asked in round 4) |
| 2 | #5015 | h4rm0n1c | 5e3e564ba |  |
| 2b | h4rm0n1c/nvdriver#3 (fork/p100/5015-host-nonstall) | paulsmitz1 | ec71258f3 | one commit on #5015 2c99a4f05 (a PR to the #5015 branch); merged after #5015 |
| 3 | #5011 | notjpeg | d59d15cb4 |  |
| 4 | #4999 | notjpeg | 4ca5adc5d |  |
| 5 | #5002 | notjpeg | 0558c9402 |  |
| 6 | #5109 | notjpeg | a89215fc8 |  |
| 7 | #5050 | notjpeg | 03d7e7a78 |  |
| 8 | #5108 | notjpeg | 99c6ed6f8 |  |
| 9 | #5249 | Rewindiam | 98fbccb57 |  |
| 10 | #4067 | JoshyDo | b62096ee6 |  |
| 11 | #4282 | JoshyDo | c3ce0bfb1 |  |
| 12 | #4314 | JoshyDo | 784a64fd8 |  |
| 13 | #4331 | JoshyDo | 619befcf0 |  |
| 14 | #3989 (draft) | tbbuck | d732d1bae |  |
| 16 | #2074 (fork/rebase/2074) | riony | b41a35392 | our newer rebase; the upstream head is 2d41e47fc (our round-2 rebase) |
| 17 | #5121 | LabDennis | 0c15cb3a8 |  |
| 18 | #5126 | LabDennis | 8706da596 |  |
| 19 | #5218 | LabDennis | 78eaf8713 |  |
| 20 | #5253 | LabDennis | 1e20918ca |  |
| 21 | #5271 | forkymcforkface | 6392a7c78 |  |
| 23 | #5142 | paulsmitz1 | 5c35b11ba | three-way, base 03426f983 (the end of its replay, after its rebase) |
| 24 | #5140 | paulsmitz1 | 3515ac8ff |  |
| 25 | #5484 | paulsmitz1 | 14157f676 | three-way, synthetic base d6ba58197 |
| 26 | #4964 | paulsmitz1 | 8b08f9561 |  |
| 27 | #5201 | paulsmitz1 | 4b4ab74d0 |  |
| 28 | #5082 | paulsmitz1 | 47dc21995 |  |
| 29 | #5085 | paulsmitz1 | 68008a627 |  |
| 30 | #5507 (draft) | paulsmitz1 | 359f1bcb3 |  |
| 31 | #5509 (draft) | paulsmitz1 | 482e93b80 |  |
| 32 | #5510 (draft) | paulsmitz1 | f58a4f063 | three-way, base 23c20b6d8 |
| 33 | #5514 (draft) | paulsmitz1 | b0bc05e34 | three-way, base f58a4f063 (the #5510 head) |
| 34 | #5516 (draft) | paulsmitz1 | 8b3d86350 | three-way, base 56c6644d0 |
| 35 | #5619 | paulsmitz1 | c41e6e0e8 | on master 1b7e95cbf; its FECS host interrupt commit is #5142's, which is in already |

Dropped because they are in master now: since round 11 #5361 (2f7745ca9); since round 9 #5459 (ac210360f); since round 4 #5420, #5476 and #5499; since round 2 #5148 (8414bddda), #5470
(0f2325637), #5473 (289f30e51), #5489 (eb6a99783), #5491 (26bc6d4a4). Dropped in round 2: #5479, #5485, #5487, #5488, #5490, #5492, #5493, #5494.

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

Round 3 (e3ea5f641; the same merges in round 4). The round-1/2 resolutions were replayed by git rerere where the code had not moved. What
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
  the module's closing brace between them, fixed in round 3's a60a3eb40 and now in the rerere record).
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

Round 4 (740ae0dfd). Every merge of round 3 replayed: the plain merges by git rerere, the three-way merges
(#5142, #5484, #5510, #5514, #5516) with the same bases and each conflicting file carried from its round-3 merge
commit (`carry3.sh` in the notes: `git merge-file` of the round-3 result, the round-3 first parent and this round's
first parent). New conflicts:
- #5014 (fork/p100/5014-fixes-2) on master fa80e4fd4: `src/nvidia/Makefile` export list, master adds
  `ga10x_idle_blockers`, `ga10x_not_back`, `ga10x_can_sleep` and `idle_observe`, #5014 adds `gp100_stop_reason`:
  union (`mkunion.py`). The same union in the carried Makefile of #5484 and #5516.
- #5361 (e85db8331), #5420 (116806ee0), #4964 (8b08f9561): merged as before (clean / recorded resolution).
The round-3 fix of the #2074 closing brace is in the rerere record now, so a60a3eb40 is not needed any more.
- #5510's three-way merge (base 23c20b6d8) brings `nv_rs_rmapi_gpu_misc_open_entry` of its own master merges
  (#5490's first form) into `kernel-open/nvidia/rmapi_node.c`, next to master's, which #5502 (70c42b840) changed
  since; git keeps both (no textual conflict). Master's is kept (round 4 3b45390de, round 5 f8256bd28). Checked: every other file master
  changed since round 3 equals the round-3 file plus master's change.

Round 5 (this build). Replayed as round 4 (rerere, and `carry3.sh` from the round-4 merges, now with a second pass
that applies a PR's own new commits when its head moved). New:
- #5011 (new head d59d15cb4, rebased, plus "fail closed on a failed 0x259c ack, pause the MMU fault interrupt while
  recovery is full"): `gv100_irq_service.rs` constants as before (#5011 now puts `PFIFO_INTR_EN_0` first; one copy);
  `ServiceOutcome`: #5015's `mmu_fault_left` and #5011's new `pascal_mmu_paused`, both; `rmapi_engine.rs` IRQ thread:
  #5015's `request_pgraph_rc_poll` for `mmu_fault_left`, then #5011's `pascal_mmu_paused` handling; the two
  servicer calls as before. Both new fields switch off the MMU fault enable in `PFIFO_INTR_EN_0` and leave it to a
  poll to switch it on again: see INTEGRATION-CONFLICTS.md round 5.
- #2074 on master's #5420 (merged): `rmapi_engine.rs` quiescence `hw_clean` takes `!gp104_bar1_limit_pending` and
  `p2p_clean`; device-removed reset both; tests appended after master's, one closing brace (round-1 rules).
- #5142 (new head 248dc7cbf, one new commit "reset the TEX and L1C error registers of Maxwell and Pascal"): carried
  from round 4, then its new commit applied. Two hunks left: in `rmapi_engine.rs` the failed `0x259c`
  acknowledgement, where #5011's new head now returns the units itself (#5011's text kept, owner wins), and the
  device-removed reset (both). In `adapter_start.rs` the 200 ms `gp100_signed_gr::check_in_use` call: **the #5142
  merges since round 2 (d2024907d, e3ea5f641, 740ae0dfd) called it twice per tick** (#5014's copy and #5142's replay's
  copy at two places; no textual conflict). One call now, then #5499's `p4_clock.tick` (master).
- #5459 (12564a6dd) and #5271 (019f80a76): new heads, settled by the recorded resolutions; #5459's new DBI call
  needed d7b11646e in the PMU startup budget test.

Round 6 (this build, master 3f876a447). Replayed as round 5: plain merges with `nvdriver-integration-merge.sh`
(rerere), the five three-way merges with `carry3.sh` from the round-5 merges (#5142 ab0e42ebf, #5484 6ec915252,
#5510 8995ba8d4, #5514 06bbbd2be, #5516 16f0ad552), then the integration fixes cherry-picked from round 5. New:
- h4rm0n1c/nvdriver#3 (fork/p100/5015-host-nonstall ec71258f3, the GP100 record takes PFIFO bit 31 on the non-stall
  tree): merged right after #5015's new head 5e3e564ba; clean (its base is #5015 2c99a4f05, so only its commit lands).
- #5015's new head (7a6130c94 "enable nothing after a failed unmask, borrow entries shared only") meets #5142 in
  `host_events.rs` `unmask_mode` and in `host_events_tests.rs`:
  - `unmask_mode`: #5015's rule wins (after a failed stall unmask nothing is enabled and the arm fails), with
    #5142's two additions kept: without a healthy stall source (`UNMASK_NO_HEALTHY_STALL`) the non-stall sources
    alone decide, and a successful stall-only arm with mask 0 still publishes delivery (`unmask_hw(.., stall_armed)`).
    `e.inner` is an `AtomicPtr` now, so `e.inner().is_some()`.
  - tests: the `HostEvents` entries are shared-only now (`ENTRIES` without `.0`, `top_slot` returns
    `&'static HostEvents`, `inner`/`inner_ctx`/`owner` are atomics, `ctx_of(e)`). #5142's
    `a_missing_stall_source_and_a_failed_stall_enable_are_different_arm_results`, its four `top_*` tests and the two
    faulted-read tests, and #5484's `top_keeps_a_pmc_bit_that_a_sibling_acknowledged` and
    `an_empty_nonstall_status_rearms_the_msi_only_when_no_thread_is_woken` were ported to that API (static
    `IrqCallbacks`, `inner.store`). The `Some(true)` comparisons of round 5's 9017c8ab7 are in these merges now.
    The three `(-5, ..)` rows of #5142's arm table now expect `-5` with nothing enabled (#5015's rule).
- `adapter_start.rs`: the #5142 carry again gave two `gp100_signed_gr::check_in_use` calls per 200 ms tick (master's
  `p4_clock.tick` moved above the #5014 call). One call, after `p4_clock.tick`, in the #5142 merge itself.
- #5459 (new head a60339c6e, DBI admission now before NVDEC): `tests/offline/test_pmu_startup_budget.py` conflicts
  with master's new extract (`runtime_prepare_ce_and_video`): master's extract, starting at the NVDEC block as #5459
  does. Its `v100_dbi_startup(..)` call after the CE/video start is still dropped from the extract (67cb10a18/d7b11646e
  replayed). d1dfbdc72 (the host mock fields) is not needed any more: #5459's head adds them.
- #5271 2041edf3b, #5361 a676b879e: settled by the recorded resolutions / clean.
- #5142 is still 248dc7cbf (its rebase has not landed); it goes in with the same three-way base when it does.

Round 7 (this build, master 7b9cf25f1). Replayed as round 6. New:
- #5142 rebased (4eb08cf46 on master 31af5415d): the same 40 own commits after its replay of #5014/#5015/#5011
  (`git range-diff b038f15dd..248dc7cbf 03426f983..4eb08cf46`: 37 equal, 4 adapted to master in
  `rmapi_engine.rs`: 43b3c3c47, 92159f4f5, 66d55c08d, 5bc03fba7), with the TEX/L1C reset 33e8a29ec, and one new commit 4eb08cf46 (the GP104 BAR1 test passes `None`
  as `graphics`; the LS PMU board-power start moves out of line into `start_pmu_i2c_session` for the 1 KiB frame).
  Three-way with base 03426f983, the last replay commit. `carry3.sh` now takes `REBASED_FROM=<old base>` so its
  second pass sees only the PR's own changes; where that does not apply cleanly the hunks were settled by hand:
  - `adapter_start.rs`: #5142's `start_pmu_i2c_session` is used, and #5253's `attach_gp104_golden_handoff_for_boot`
    stays on its `Ok(Some(session))`; #5271's `TrackingMcIo` and the new helper both kept.
  - `rmapi_engine.rs`: master's moves (`pci_ptr`, the GP104 BAR1 test, a test that moved) taken once; the
    quiescence check keeps the integration form (`p2p_clean`, no `pfifo_restore_clean`: #5142's replayed PFIFO save
    stays out, #5015's side wins, round-1 rule); the GP104 BAR1 test with #5142's `None`.
  - one `gp100_signed_gr::check_in_use` per tick (checked).
- #5459 c78bd905f (two new commits: no HBM NDIV override on a DBI-selected V100, fixture stub), #5271 dbc9dfedd,
  #5361 5d16a4c9d: recorded resolutions / clean.
- #5484's host_events tests: ported to #5015's shared entries in a fix commit now (round 6 had it in the merge),
  because the carry takes those tests from the PR head when they merge without a textual conflict.

Round 8 (this build, master be13fee54). Replayed as round 7. New:
- master's #5582 (afb57641b, back off repeated `RetryableIoError` polls) meets #5015 in `rmapi_engine.rs` and
  `rmapi_node.rs`: master rewrote `serve_for_msi_owner` and `service_gpu_interrupts` (the GP102 MSI-owner path and
  the GP100 `gp100_events` service) to `plan_poll_for_outcome`/`apply_poll_schedule`; #5015 deletes both (its
  `host_events` path replaces them). Kept master's new `plan_poll_for_outcome`, dropped the two functions as #5015
  does. Then #5011 and #2074 (their tests appended after master's new backoff tests, one closing brace; the
  servicer calls and the quiescence check by the round-1/5 rules) and git rerere recorded the new forms.
- #5142 (5c35b11ba, two new commits: clear a FECS host interrupt at `FECS_HOST_INT_STATUS`, and a test of it on the
  P100's Xid 31 storm): its new `gv100_irq_service.rs` `ServiceOutcome` fields next to #5011's `pascal_mmu_paused`.
  **Found while carrying: since round 5 (e6035b9a4) the `rmapi_engine.rs` half of #5142's 33e8a29ec (TEX/L1C reset:
  the mock's `gr_tex_error`/`gr_tex_word` and the test `a_tex_error_of_a_gp100_does_not_quarantine_the_graphics_interrupt`)
  was missing from the joined tree; the driver half in `gv100_irq_service.rs` was in.** Round 8 has all of it
  (checked: every function #5142 adds is in the tree, except the two left out on purpose since round 2,
  `the_poll_reports_a_switch_timeout_while_pfifo_is_quarantined` and the replayed `PfifoEnable`'s `read_saved`).
- #5459 0b6a79930 ("refuse the V100 DBI trial unless live HBM NDIV is stock"), #5361 971bb831a (rebased, one commit):
  recorded resolutions / clean.

Round 9 (this build, master 2b17db70d). Replayed as round 8, no new conflict: every plain merge by rerere, the
five three-way merges carried from round 8, the fix list cherry-picked. New heads: #5271 2a5fb0e89 and #5361
b26f69e75 (both master merges of the same commits). Checked: one `check_in_use` per tick; every function #5142
adds is in the tree (the two round-2 exceptions aside).

Round 10 (this build, master 486df3bd5). New:
- #5014 from the rebased fork/p100/5014-fixes-2 69d5bf8d4 (#5014's head d5c22e971 + 4 fixes, among them 69d5bf8d4
  "fail the PGRAPH setup on a register access that failed": `secure_boot::graphics::init_pgraph` wraps
  `gp100_gr_init::init` and reports the first failed access; `RegsGoldenIo` is private to `pmu_bringup.rs` now).
  Merges clean on master. In the #5142 carry three hunks met it:
  - `gp100_signed_gr.rs`: #5142 keeps the `Topology` that `gp100_gr_init::init` returns (for its golden image),
    #5014's `init_pgraph` dropped it. `init_pgraph` now returns the `Topology` (`Result<Topology, Error>`; its two
    tests compare with `Err(..)` and are unchanged), and #5142's start stores it: `*topology.get() =
    secure_boot::graphics::init_pgraph(guard, ..)?`. The same in the #5484 carry.
  - `docs/INSTALL.md`: #5014's new text (default `gp100_signed_gr=0`, and the new paragraph on the unload with
    `gp100_signed_gr=1`); it covers #5142's "without `gp100_signed_gr=1`" wording.
  - `adapter_start.rs`: #5014's doc of `poll_and_publish_board_power::<FIRST>`; `tests/offline/test_gpu_owner_host.py`
    mock fields of both.
- #5459 is in master (squash ac210360f): dropped. The budget-test extract keeps the round-6 form (git rerere
  replayed it in the #5014/#3989 merges, where master's #5459 test meets the PRs' older one); 67cb10a18/d7b11646e
  still apply.
- #5271 6392a7c78 (a master merge): clean. fork/p100/5014-fixes-2 is a new head for the watcher too.
- 7b276b08c (#5489's MCLK snapshot on the heap) is not picked any more: #5014's 97ceefced now returns the snapshot
  as `Heap<Snapshot>` itself, and the integration wrapper around it gave a `Heap<Heap<..>>` (E0308 in the first
  build of this round, bc754e40c).

Round 11 (this build, master 485641e81). Replayed as round 10 with `notes/round.sh` (the whole round in one script:
the merges, the five carries, the two #5142 checks, a new check that compares each carried merge with the last
round's file by file, and the fix list). New:
- #5361 is in master (squash 2f7745ca9): dropped. Master's #5601 (d87c79b46) moved the VFE 3.x constants into
  `gpu/vfe_table.rs`; #5050's `gp100_pmu_tables.rs` still imports them from `gp100_perf_tables` (E0603/E0408): fix
  b2857fff6.
- The round-10 change to #5014's `init_pgraph` (returns the `Topology` for #5142's golden image) was part of the
  round-10 #5142 merge, in `gp100_secure_boot/graphics.rs`, a file that does not conflict there. The carry takes
  only the conflicting files from the earlier merge, so round 11's first build lost it (E0308 in
  `gp100_signed_gr.rs`). Now its own fix commit a4e16e88c. The new check in round.sh finds this kind of loss.
- #5619 (ours, c41e6e0e8: the P4 CUDA start: the parked PMU poll takes the RM node lock, FECS host interrupt, FECS
  check after the PMU session, locked PMU reset through `NV_PMC_ENABLE`), merged last. Its FECS host interrupt
  commit a9acb4c9e is #5142's 8d8a3088c; every line it adds to `gv100_irq_service.rs` and `rmapi_engine.rs` is in
  the tree already, so both files keep the tree's side (#5142's, with the SD-5265d sentence, the TEX/L1C note and
  #5011's/#5015's `ServiceOutcome` fields). Its test `gp104_fecs_check_waits_for_the_pmu_session_only_with_its_firmware`
  looks for `gp104_pmu_i2c::Session::start(` inside `boot_maxwell_pascal_pre_gsp_inner`; #5142 (4eb08cf46) moved
  that call into `start_pmu_i2c_session`, so the test now looks for that call (fix a89154e9d).
- The first build (23bcd4f4f, on master 1b7e95cbf) was rebuilt at once on 485641e81 (#5616, one GV100 NVLink
  file), so tests/offline compares with the same master.

## Integration-only fixes (commits on this branch, signed off as paulsmitz)

- b2857fff6 (round 11): #5050's `gp100_pmu_tables.rs` imports the VFE constants from `vfe_table` (master #5601).
- a4e16e88c (round 11; round 10 had it in the #5142 merge): `init_pgraph` returns the `Topology`.
- a89154e9d (round 11): #5619's FECS-check test looks for #5142's `start_pmu_i2c_session(` call.

- 691894402: rustfmt of the #4999/#5002 ECC reply in `nvml_ctrl.rs` (#5499's head is formatted now).
- abe601089: `rmapi_engine.rs` drops #5014's `channels_closed` check and its test (#5142 removes the field);
  `rmapi_node.rs` drops the first, unused set of legacy activation locals and a nested `unsafe`;
  `adapter_start.rs` drops `gp102_events_started`. (#5253's new head installs the golden GR out of line itself.)
- f55496071: kernel-object gate (`check_kernel_module.py`): #5271's GP104 OBJMC load (`gp104_mc_load`), #5002's
  empty ECC sample and LTC poll, and #5249's GP100 `0x20800147` arm (`gp100_engine_partnerlist_control`) out of
  line. Round 2's `install_gp104_golden_gr` is dropped: #5253's new `attach_gp104_golden_handoff_for_boot` does it.
  #5420's GP104 BAR1 test passes #5142's `graphics` argument as `None`.
- 7b276b08c (rounds 2-9; not needed since round 10, #5014's 97ceefced does it): #5489's MCLK snapshot (master now) on the heap (`on_heap_if`). #5499's new head keeps its P4 clock on
  the heap itself (`P4ClockSlot`), so round 2's P4 half is gone and `P4Clock::stop` keeps #5499's `mut self`.
- 3a49c1b14: `a_pascal_poll_keeps_a_pfifo_error_until_it_can_report_it` (#5015's test) binds a kernel-unit IRQ
  slot instead of the mock PCI pointer (#5011 quiesces that handle; round-2 bisect).
- d1dfbdc72 (rounds 2-5; not needed since round 6, #5459's head has it): `test_gpu_owner_host.py`'s `struct pci_dev` mock gets `subsystem_vendor`, `subsystem_device` and
  `pci_name()` for #5459's V100 DBI check. (#5484 reads `retire_with` in its own test now.)
- 67cb10a18: `test_pmu_startup_budget.py` drops #5459's `v100_dbi_workaround` block from the extract it compiles.
- d7b11646e (round 5): the same extract also drops #5459's new `v100_dbi_startup(..)` form of that call (its head
  12564a6dd); the test failed with E0425 otherwise.
- 574250e0d (new): no `pub mod gp100_nonstall;` in `src/nvidia/src/gpu.rs`. The module-list union of the #5015
  merge put it back, but #5015 deletes the file; nothing compiled.
- (round 3 a60a3eb40, now in the #2074 merge itself): one closing brace of `rmapi_engine.rs`'s `mod tests` after the #2074 tests (my #2074 resolution
  left the module's brace between the #5011 and #2074 tests).
- 9932e4958 (new): one set of `nv_rs_idle_pstate` / `nv_rs_idle_pstate_delay_s` in `tests/kernel-unit/ffi.c` (#5499 has plain stubs, #5510 a fixture):
  #5510's fixture, not also the plain stubs (round-2 rule; the three-way merge left both).
- 0bbd2a806 (round 8): no `service_gpu_interrupts` in `rmapi_node.rs`. #5015 deletes it; #5142's replay brings
  it back with no caller, and it calls master's `poll_for_outcome`, which #5582 removed (E0425).
- 9fcdd525b (round 7; round 6 had it in the #5484 merge): #5484's two host_events tests bind static `IrqCallbacks`
  with `inner.store` and compare `top()` with `Some(true)`, for #5015's shared-only entries.
- 3a2167bd2 (round 6): #5142's shared GR/LCE bit acknowledgement in `host_events.rs` `top()` shifts by the loaded
  `gr_bit`, not `self.gr_bit` (an `AtomicU32` since #5015's new head; E0277).
- f8256bd28 (round 4): one `nv_rs_rmapi_gpu_misc_open_entry` in `rmapi_node.c`, master's (see Round 4 above).
- 9017c8ab7 (round 5; in round 6 part of the #5142 and #5484 merges, see above): #5015's new head makes `HostEvents::top` return `Option<bool>` (`None`: the status does not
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

## Handover (round 11, 2027-01-02 ~12:30Z, for the next integration agent)

How a round goes (all from this worktree, /Volumes/StudioWorktrees/Worktrees/nvdriver-integration; the volume is ~97%
full, so no new worktrees):
1. Heads: `nvdriver-integration-notes/watch.log` (watcher pid 70877, leave it; it compares against
   `heads-built.txt` with `gh`, it does not fetch the PR refs). Fetch every included PR each round with
   `git fetch origin pull/<n>/head:refs/pr/<n> -f` (the local refs/pr/* are only as new as the last fetch; round 11
   found refs/pr/5011, 5253 and 5484 hours old), and `git fetch fork p100/5014-fixes-2 p100/5015-host-nonstall
   rebase/2074`.
2. `notes/round.sh integration/all-r<N> origin/master` does the whole build: the plain merges in the table order
   (`../nvdriver-integration-merge.sh`, rerere), the five three-way carries (`notes/carry3.sh`), the checks (one
   `gp100_signed_gr::check_in_use(lease, signed_gr)` per tick; every function #5142 adds is in the tree, except
   `the_poll_reports_a_switch_timeout_while_pfifo_is_quarantined` and `read_saved`; each carried merge compared
   with the last round's file by file, `CHECK ...` lines), #5619, and the fix list (`git cherry-pick -x`). It stops at
   the first conflict: resolve, `git commit --no-edit`, and run the rest of the script by hand. A PR that was
   rebased needs `REBASED_FROM=<its old three-way base>` for its carry (round 7: #5142 b038f15dd). After the round,
   set PREV_* in round.sh to this round's merges and FIXES to this round's fix commits.
3. `notes/ship.sh HEAD node2-run-kf.sh` (with nohup: its `ssh -f` keeps the caller waiting). Results in
   c6400-node2:/tmp/nvdriver-ci/logs/integration/full-<sha>/summary (kunit, fmt, clippy, libtest, modules + the
   kernel-object gate, offline; ~30 min). tests/offline is compared by name with master:
   `offline-base.sh master-<sha> <tar>` on node2 (copy it and `git archive origin/master` there first); the ~102
   environment failures (38 + 64).
4. INTEGRATION.md commit on top (the Studio idle sweep commits untracked files here as "WIP autosave" without a
   sign-off; commit it soon, or amend such a commit), push `git push --force-with-lease=integration/all:<old> fork
   HEAD:integration/all` (at most once an hour, `notes/push.log`), then `notes/queue-update.py <sha> <master> <time>`
   for the QUEUE.md blocks (at most every 2 h, `notes/last-hw-queue.txt`), and `heads-built.txt` updated.
