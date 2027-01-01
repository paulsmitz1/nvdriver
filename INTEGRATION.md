# integration/all

Throwaway branch on paulsmitz1/nvdriver: upstream `master` plus every open PR we work on (ours and the
others' V100/P100/P4 PRs we build on), joined with `git merge --no-ff`, so the whole stack is built and
tested together on V100, P100 and P4. It is rebuilt from scratch whenever master or an included PR head
moves; it is not a pull request and is not meant to be merged. Every commit keeps its author; the only
commits of this branch are the merges, the integration fix commit(s) and this file.

Order: the bases first (#5014 with our review fixes, #5015, #5011), then the others' PRs, then ours.
PRs stacked on others come after their bases.

## Included (merge order, head)

| # | PR | Author | Head |
|---|---|---|---|
| 1 | #5014 (fork/fix/5014-review) | notjpeg | ed6fcc2ca |
| 2 | #5015 | h4rm0n1c | 685a504a5 |
| 3 | #5011 | notjpeg (Dino Vitale) | 244ba4c63 |
| 4 | #4999 | notjpeg | 4ca5adc5d |
| 5 | #5002 | notjpeg | 0558c9402 |
| 6 | #5109 | notjpeg | a89215fc8 |
| 7 | #5050 | notjpeg | aa0654a46 |
| 8 | #5108 | notjpeg | 99c6ed6f8 |
| 9 | #5249 | Rewindiam | 98fbccb57 |
| 10 | #4067 | JoshyDo | b62096ee6 |
| 11 | #4282 | JoshyDo | c3ce0bfb1 |
| 12 | #4314 | JoshyDo | 784a64fd8 |
| 13 | #4331 | JoshyDo | 619befcf0 |
| 14 | #3989 | tbbuck | d732d1bae |
| 15 | #5148 | zansatsu0 | 8ece15317 |
| 16 | #5459 | Stshm | d947b2d1b |
| 17 | #2074 (fork/rebase/2074) | riony | 2d41e47fc |
| 18 | #5121 | LabDennis | 0c15cb3a8 |
| 19 | #5126 | LabDennis | 8706da596 |
| 20 | #5218 | LabDennis | 3506b40d5 |
| 21 | #5253 | LabDennis | 07bd91e33 |
| 22 | #5271 | forkymcforkface | 2e0fb5860 |
| 23 | #5361 | forkymcforkface | 967414540 |
| 24 | #5420 | forkymcforkface | 36333497c |
| 25 | #5470 | forkymcforkface | 81499db88 |
| 26 | #5473 | forkymcforkface | bf98637af |
| 27 | #5476 | forkymcforkface | 419b0d256 |
| 28 | #5485 | forkymcforkface | 5f877607d |
| 29 | #5493 | forkymcforkface | 1acf72cb9 |
| 30 | #5494 | forkymcforkface | 4f269fc4d |
| 31 | #5490 | paulsmitz1 | 73c287afb |
| 32 | #5142 | paulsmitz1 | 20cdc65c5 |
| 33 | #5140 | paulsmitz1 | cbed1a3ea |
| 34 | #5484 | paulsmitz1 | 7e7ff28eb |
| 35 | #4964 | paulsmitz1 | 5edf0c37b |
| 36 | #5201 | paulsmitz1 | dea5a3a9c |
| 37 | #5082 | paulsmitz1 | d92a13240 |
| 38 | #5085 | paulsmitz1 | c6b035a7d |
| 39 | #5479 | paulsmitz1 | 9a3eed25e |
| 40 | #5487 | paulsmitz1 | 9debeda8a |
| 41 | #5488 | paulsmitz1 | 0469eee85 |
| 42 | #5489 (reverted) | paulsmitz1 | 9eeb72ad6 |
| 43 | #5491 | paulsmitz1 | 3cbdd14c7 |
| 44 | #5492 | paulsmitz1 | d11e9c546 |

#5489 was merged and then reverted (see Left out). After these merges origin/master d24c40747 was merged
in; it contains #5490, #5485, #5493, #5494, #5487 and #5479, which are upstream now (their entries above
were their PR heads; the next rebuild starts from the new master and drops them).

## Conflicts and how they were resolved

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
- #5142 (ours, CUDA channels on P100). #5142 carries its own replayed copies of #5014, #5015 and #5011 (no shared history with their current heads), so a plain merge gave 24 files in conflict with both versions of the same fixes. Merged instead as a three-way merge with base b8ed3f3c2 (the last commit of #5142's replay of those PRs, 3 commits behind master), so only #5142's own commits are applied on top of the current #5014/#5015/#5011. The merge commit still has the #5142 head as its second parent. Resolutions (rule: where #5142 and the current #5015/#5011 fixed the same thing in two ways, the PR that owns the code wins; #5142's own features are kept):
  - `gp100_pfifo_intr.rs`(+tests), `rmapi_engine.rs` PFIFO-source state: kept #5015's `PfifoSources` {On, Unchanged, Partly} and `pfifo_sources` field; dropped #5142's parallel `PfifoEnable`/`pfifo_saved` version of the same fix. #5142's intent kept: its failed-rollback test now expects `PfifoSources::Partly`; a removed PCI slot resets `pfifo_sources` (its `pfifo_saved = false` in the device-removed reset), and its removed-slot test checks `pfifo_sources`.
  - `host_events.rs`: PRI-fault checks from #5015 (`is_pri_fault_word` already covers `u32::MAX`); #5142's `unmask_hw(owner_arm, stall_armed)` and the arm result rule (`rc == 0 || no_stall || hw != 0`) kept. #5142's `binds_alone` dropped together with its switch-timeout poll condition in `rmapi_engine.rs` (#5015's `irq_handle`/GP100|GP102 condition kept). Removed a second, identical `alone_gp104` that both sides had added.
  - `host_events_tests.rs`: #5142's new tests (missing stall source vs failed stall enable, PRI fault words in `top`) kept; `arm_excludes_the_top_half_quarantine_from_the_enable_window` from #5015 (the top_lock contention version); GP104 test expects `alone(..) == None` (#5015's `Option` return).
  - `gv100_irq_service.rs`: #5011/#5015 versions of the MMU-fault mask loop (PFIFO budget) and test names.
  - `rmapi_engine.rs`: #5011's `drop_pascal_mmu_faults_of_exclusive` (returns bool) and the channel-start settle; kept #5142's golden-context save in `activate_legacy` after master's `global_cb_va`/`global_cb_size` reset; `activate_legacy(.., None)` in the tests (the new `graphics` argument of #5142); both sides' tests kept; #5142's copy of `pascal_gp102_rc_recover_preempt_timeout_resets_gr0_and_protects_other_clients` was identical to the one already there and is not added twice.
  - `docs/INSTALL.md` P100 state: #5142's text (CUDA runs with `gp100_signed_gr=1`). `gpu_owner.c` bounded stop sleep: #5142's (never `msleep(0)`). `tests/offline/test_gpu_owner_host.py`, `test_pci_adapter_kernel.py`, `test_runtime_owner_trace.c`: #5142's direct-open and lock-count checks plus #5015's jiffies mocks. `tests/kernel-unit/ffi.c`: #5015's top-lock holder probe. `rmapi_node.rs`, `gp100_board_ids.rs`, `test_rmapi_gr_interrupt.py`: current (#5015/master) side.
- #5140: module list union only in src/nvidia/src/gpu.rs.
- #5484 (ours, P100 open-loop wiring): its branch contains an older merge of #5142 (56eb5a8a6), which conflicts in 21 files with the #5142 merged here. Merged as a three-way merge with base 56eb5a8a6, so only its own commit 7e7ff28eb is applied: no conflicts. (Overlap with fork/gp100-raise-core-clock is for the P100 owner; see DUPLICATION.md.)
- #5085 on #5082: `tools/vm/run_vfio_guest.py` self-check: both add a block numbered 4b; the one merged second (#5085, PCI hole floor) is renumbered 4c, as the #5082/#5085 owner asked (applied by git rerere from the recorded resolution).
- #5487 (ours, P4 NVML): `docs/STOCK_DIVERGENCES.md`: #5271 and #5487 each add a section at the same place; kept both, #5271's first.
- #5488 (ours, V100 BAR1 P2P): `src/nvidia/Makefile` exported-symbol list of `nv-rust.o_binary`: union of both lists (#5488 adds `rmapi_set_v100_bar1_p2p`).
- #5489 (ours, P4 MCLK check): `adapter_start.rs`: kept #5489's `gp104_mclk_check_start` before #5014's signed-GR `log_running`/no-compute log branch. `docs/STOCK_DIVERGENCES.md`: #5201 and #5489 add sections at the same place; kept both.

## Integration-only fixes (commits on this branch)

- e83813370 and its follow-ups 147510c8c, 84436a938 ("integration: ..."), signed off as paulsmitz:
  - `gpu.rs`: `pub mod gp100_nonstall` came back through a module-list union after #5015 deleted the file; removed.
  - `rmapi_engine.rs`: #5014's review branch checks and tests `channels_closed`, which #5142 removes; the check and the test `a_runtime_with_closed_channels_offers_no_engine` are dropped (SD-262 is lifted by #5142).
  - `rmapi_node.rs`: #5142 moved the legacy activation locals further down; the first, unused set is dropped. No nested `unsafe` in the GV100 BAR1 check.
  - `adapter_start.rs`: `gp102_events_started` (left unused by #5015) dropped.
  - `gpu_tests.rs`: #5487's `current_pstate` passes `&mut [u8; 4]` to a `&mut Vec<u8>` control (a bug in the PR head; its owner has the same fix locally, e526cff86).
  - Kernel object gate (`check_kernel_module.py`, run by `make modules`): the joined PRs made memcpy calls and frames over 1024 bytes that no single PR has. `SignedState` (#5014 + #5484's open-loop `Clocks`) is moved in and out of its heap slot with `copy_words_u64_volatile` and retired without an `Option<SignedGr>` move; out-of-line helpers for #5271's GP104 OBJMC load (`gp104_mc_load`), #5253's golden GR install (`install_gp104_golden_gr`), #5002's empty ECC sample and LTC poll, and #5249's GP100 `0x20800147` arm. Largest frame now 1016 bytes, no memcpy/memset.

## Left out

- #5489 (ours, P4 MCLK P0 check): merged, then reverted in this branch. Its head alone fails `make modules`: `check_kernel_module.py` finds `memset` (via GOTPCREL) in `gp104_mclk_preflight`/`gp104_mclk_parse_table` (zeroed `Gp104ClockTable` and the VBIOS parser's table on the stack). Comes back when its head passes the gate.
- #5469 (Rewindiam, gp100 board power cap governor): left out. It adds `src/nvidia/src/gpu/gp100_power_cap.rs`(+tests), and #5108 (notjpeg, merged earlier here) adds a different module with the same path and purpose, so the two cannot both be in one tree. #5469 also carries its own pre-merge copy of #5468's `gp100_power_sensor.rs` (b1b8db200), which conflicts with the merged #5468 in master (add/add in 14 places). Needs: rebase on master (drop b1b8db200) and agree with #5108 on one `gp100_power_cap` module.
- #5250 (Rewindiam): not tried. Superseded by its own split (#5468 merged, #5469).
- #5018 (notjpeg, P100 board-power sensor): not tried. master has #5468's `gp100_power_sensor.rs` at the same path.
- #5259 (tolgaguensal-lab, "Pascal bar1 identity map", 100 files, empty template body): not tried; #5257 by the same author is the scoped version and is used instead.
- #3979 (tbbuck, qualify the live rail before boosting past 1290 MHz): left out. Its base is 331 commits behind master, and master has since rewritten the same code in `src/nvidia/src/gpu/gv100_p0_boost.rs` (#5031 "above 1290 MHz the rail follows the V/F curve of the card", #5173 clock_order): 15 conflict hunks in that file. #5031 looks like it covers much of the same goal, so a sensible merge needs the author to rebase and say what is left on top of #5031. Our #5479 (boost) is in this tree instead.
- #3993 (tbbuck, keep stall interrupt recovery pending after partial rearm): left out. Base is 360 commits behind master; master moved the GV100 block out of `src/nvidia/kernel/ga10x_events.rs` (the PR edits ~870 lines there) and reworked the stall/PFIFO servicer in `rmapi_engine.rs` (7 hunks) and `gv100_irq_service.rs` (7 hunks). About 1400 conflict lines in the IRQ core; resolving them without the author risks a wrong IRQ path. Needs a rebase by the author.
- #5257 (tolgaguensal-lab, Pascal BAR1 identity map around USERD, KMS buffers inside it): left out. Master rewrote the USERD BAR1 span it edits (`rmapi_engine.rs`, now `UserdSpan` with a Maxwell page-table path) and `kernel-open/nvidia-modeset/nvidia_rs_modeset.c` moved (4 hunks), about 450 conflict lines. The KMS half is display, which is outside this branch's LLM/ffmpeg scope. Needs a rebase by the author on the new `UserdSpan`.
