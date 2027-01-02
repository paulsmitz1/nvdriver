# integration/all

Throwaway branch on paulsmitz1/nvdriver: upstream `master` plus every open PR we work on (ours and the
others' V100/P100/P4 PRs we build on), joined with `git merge --no-ff`, so the whole stack is built and
tested together on V100, P100 and P4. It is rebuilt from scratch whenever master or an included PR head
moves; it is not a pull request and is not meant to be merged. Every commit keeps its author; the only
commits of this branch are the merges, the integration fix commits and this file.

Order: the bases first (#5014, #5015, #5011), then the others' PRs, then ours. PRs stacked on others come
after their bases. A PR that carries its own copy of a PR below it is merged three-way from that copy
(see Conflicts), so only its own commits land.

Round 2 (this head): rebuilt on origin/master 8fbbd9302 with the PR heads of 2027-01-01 22:39Z.

## Included (merge order, head)

| # | PR | Author | Head | How |
|---|---|---|---|---|
| 1 | #5014 | notjpeg (our review fixes on top) | 81b3da4b3 | contains fork/fix/5014-review ed6fcc2ca |
| 2 | #5015 | h4rm0n1c | 5b46c7579 | |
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
| 15 | #5148 | zansatsu0 | d749abf5a | |
| 16 | #5459 | Stshm | d947b2d1b | |
| 17 | #2074 (fork/rebase/2074) | riony | 2d41e47fc | our rebase; the upstream head is 2c0ef657a |
| 18 | #5121 | LabDennis | 0c15cb3a8 | |
| 19 | #5126 | LabDennis | 8706da596 | |
| 20 | #5218 | LabDennis | 3506b40d5 | |
| 21 | #5253 | LabDennis | 07bd91e33 | |
| 22 | #5271 | forkymcforkface | 0400c64a4 | |
| 23 | #5361 | forkymcforkface | 45cfc11e4 | |
| 24 | #5420 | forkymcforkface | 56366ff85 | |
| 25 | #5470 | forkymcforkface | fe03ef73d | |
| 26 | #5473 | forkymcforkface | 1106499f9 | |
| 27 | #5476 | forkymcforkface | a4d191a9b | |
| 28 | #5142 | paulsmitz1 | 2fdd99cbb | three-way, base c0a86e0dc |
| 29 | #5140 | paulsmitz1 | cbed1a3ea | |
| 30 | #5484 | paulsmitz1 | 30d0f04c7 | three-way, base c4054bdef |
| 31 | #4964 | paulsmitz1 | 42a139589 | |
| 32 | #5201 | paulsmitz1 | 712db95b3 | |
| 33 | #5082 | paulsmitz1 | c11512971 | |
| 34 | #5085 | paulsmitz1 | 3338d0519 | |
| 35 | #5489 | paulsmitz1 | 8d941626c | back in: its head passes the kernel-object gate now |
| 36 | #5491 | paulsmitz1 | 73fa44645 | |
| 37 | #5499 (new) | paulsmitz1 | 1d39850d2 | |
| 38 | #5507 (new, draft) | paulsmitz1 | 359f1bcb3 | |
| 39 | #5509 (new, draft) | paulsmitz1 | 482e93b80 | |
| 40 | #5510 (new, draft) | paulsmitz1 | f58a4f063 | three-way, base 23c20b6d8 |
| 41 | #5514 (new, draft) | paulsmitz1 | b0bc05e34 | three-way, base f58a4f063 (the #5510 head) |
| 42 | #5516 (new, draft) | paulsmitz1 | 620bf96cd | three-way, base 56c6644d0 |

Dropped since round 1 because they are in master now: #5479, #5485, #5487, #5488, #5490, #5492, #5493, #5494.

Not included:
- `local/*` branches: none is marked works-locally in hw-results/UPSTREAM-PLAN.md yet. local/p100-hbm
  bbe3b66a3 is parked with its hardware run pending; local/p100-p2p 554429770 is the same piece as #5516,
  hardware pending; local/p100-idle and local/v100-docs have no commits.
- #5483 (licence switch to MITNC-1.1): built on top of this branch as `integration/license-check`; see
  hw-results/LICENSE-IMPACT.md.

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

Round 2 (this build). The round-1 resolutions above were replayed by git rerere where the code had not moved.

- #5142 (ours, CUDA channels on P100), head 2fdd99cbb. It still carries its own replay of #5014/#5015/#5011 (up to c0a86e0dc, on master 6a0a1beb6), so a plain merge conflicts in 16 files (~80 hunks) with their current heads. Merged three-way with base c0a86e0dc, so only #5142's own commits (3110ebe2d..2fdd99cbb) are applied on top of the current #5014 (81b3da4b3), #5015 (5b46c7579) and #5011 (244ba4c63). The merge commit 21f11ece6 keeps the #5142 head as its second parent. Each file took the round-1 resolution (7ebaa413a) carried onto the new heads in two `git merge-file` passes: round-1 base to the current others, then the old #5142 head 20cdc65c5 to 2fdd99cbb. 15 of the 16 files came out with no hunk left, with every round-1 rule above intact. `rmapi_engine.rs` kept 4 hunks, all settled with the owner winning:
  - `arm_pgraph_irq_capturing` standalone bind: #5015's `host_events::alone` with its `Option` result (`Some(0)` binds, `Some(_)` asks for the retry, `None` not applicable). #5142's new ed7f318db (retry a failed standalone arm, with `chip.events_on()`) does the same a second way and is not taken.
  - Switch-timeout poll (`report_switch_timeout` doc and condition): #5015's condition (a bound handle on GP100/GP102). #5142's new 69dd227bd (report whenever PFIFO is not live in the IRQ service, also in a chained service that quarantined PFIFO) and its test `the_poll_reports_a_switch_timeout_while_pfifo_is_quarantined` are left out. It is an improvement for the #5015 owner to take or reject; see INTEGRATION-CONFLICTS.md.
  - Channel-start MMU cleanup: #5011's `settled` form (`u32::MAX` means `0x259c` did not read). #5142's own feature around it is kept (e9c117ed1: the start returns `BUSY_RETRY` while the drop is unconfirmed, and a failed `0x259c` acknowledgement leaves the units pending), with its test `a_channel_start_waits_while_its_pascal_fault_cleanup_is_unconfirmed`.
- #5484 (ours, P100 core clock), head 30d0f04c7. The branch merged #5142 at c4054bdef under itself, and its last commit 30d0f04c7 is a master merge that also changes code (authored and signed off as "Joshua"). Merged three-way with base c4054bdef, so only #5484's own changes land:
  - `host_events.rs` `top()`: #5484's shared-PMC-bit fix (acknowledged bits, `faulted`) fixes what #5142's 2fdd99cbb already fixes; the #5015/#5142 code is kept. #5484's test `top_keeps_a_pmc_bit_that_a_sibling_acknowledged` is kept.
  - `rmapi_engine.rs`: #5484's `unconfirmed_blocks`/`retry_unconfirmed_blocks` duplicates #5011's `retained_blocks`/`take_retained_block`; #5011's is kept.
  - `src/nvidia/Makefile`: both sides have the same export list; #5484's line has a stray `>` in front of the `$(OBJCOPY)` recipe (a bug in the PR head). The integration side is kept.
  - `docs/STOCK_DIVERGENCES.md`: #5484's SD-5484 wording; #5271's SD-5271 section kept. `gpu.rs`: no `gp100_nonstall` (deleted by #5015).
  - Kept as merged: #5484's `gp100_signed_gr::retire_after_failure` / `retire_failed_signed_slot` and its `test_flash_inforom_activation.py` check.
- #5499 (ours, P4 core clock): `docs/MODULE_PARAMETERS.md` both entries; `tests/kernel-unit/ffi.c` union of the fixture stubs (no second `nv_rs_p100_hbm_ndiv`).
- #5510 (ours, P100 idle), head f58a4f063, stacked on an older #5484 (23c20b6d8) plus master merges. Three-way with base 23c20b6d8. The conflicts are where #5510's master merge met #5507's later edit of the same SD-5487b / `reads_pcfg_mirror` code: #5507's side kept. `ffi.c`: #5510's `idle_pstate` fixture replaces #5499's plain `idle_pstate` stubs (same defaults).
- #5514 (ours, P100 boost), head b0bc05e34, stacked on #5510: three-way with base f58a4f063. No conflict.
- #5516 (ours, P100 BAR1 P2P), head 620bf96cd, on 23c20b6d8 plus its own merge of #5488 (90da8213d; master has the squashed ce27eeca9). Three-way with base 56c6644d0 (that merge), so only its three own commits land. `src/nvidia/Makefile`: export list union (adds `rmapi_set_gp100_bar1_p2p`). `rmapi_engine.rs` device-removed reset: both sides (#2074/#5420 fields and #5516's `gp100_peer_window = None`).
- #4964, #5201, #5082, #5085, #5489, #5491, #5507, #5509: clean, or by the recorded resolutions.

## Integration-only fixes (commits on this branch, signed off as paulsmitz)

- 4914273a3: rustfmt of #5499's `gp104_open_loop_tests.rs` (its head fails `cargo fmt --check` alone) and of the #4999/#5002 ECC reply in `nvml_ctrl.rs`.
- a2031a830 (from round 1's e83813370): `rmapi_engine.rs` drops #5014's `channels_closed` check and its test (#5142 removes the field); `rmapi_node.rs` drops the first, unused set of legacy activation locals and a nested `unsafe`; `adapter_start.rs` drops `gp102_events_started` and the nested `unsafe` around #5253's install.
- a2f8bd6f8: kernel-object gate (`check_kernel_module.py`, run by `make modules`): `boot_maxwell_pascal_pre_gsp_inner` was 1256 bytes and the subdevice control dispatcher 1064. As in round 1, #5271's GP104 OBJMC load (`gp104_mc_load`), #5253's golden GR install (`install_gp104_golden_gr`), #5002's empty ECC sample and LTC poll, and #5249's GP100 `0x20800147` arm (`gp100_engine_partnerlist_control`) are out of line. Round 1's `SignedState` memcpy workarounds are no longer needed (#5484 keeps the signed state on the heap). Tests: #5484's `a_release_that_works_at_the_second_try_is_no_error` calls the new 5-argument `release` with `false` (a bug in the #5484 head); #5420's GP104 BAR1 test passes #5142's new `graphics` argument as `None`.
- a26c45c04: #5489's MCLK snapshot and #5499's `P4Clock` on the heap (`on_heap_if`): both live across the runtime loop and took `boot_maxwell_pascal_pre_gsp_inner` to 1160 bytes. `P4Clock::stop` takes `&mut self`. The gate passes.
- 976ca9c0e: `a_pascal_poll_keeps_a_pfifo_error_until_it_can_report_it` (#5015's test) binds a kernel-unit IRQ slot instead of the mock PCI pointer. With #5011 the poll quiesces that handle around the MMU fault units, and the fixture aborts on a pointer that is not one of its IRQ slots (`as_test_irq`). Bisected on c6400-node2: master+#5014+#5015 passes, +#5011 aborts. A fixture problem of the combination, not a driver bug.
- ce05c33ae: offline tests the PR heads leave behind: `test_gp100_open_loop_teardown.py` reads #5484's new `retire_with` (the #5484 head fails this test too); `test_gpu_owner_host.py`'s `struct pci_dev` mock gets `subsystem_vendor`, `subsystem_device` and `pci_name()`, which #5459's V100 DBI check uses.
- 5ec6ae7e5: `test_pmu_startup_budget.py` extracts the runtime start between `runtime_prepare_ce_and_video` and the energy sample and compiles it alone; in the joined tree #5459's `v100_dbi_workaround` call lands in that extract and needs `main_ctx_size`/`tick_aux` from the full function (E0425). The extract drops that block. (#5459's head alone passes this test.)

## Linux checks (c6400-node2, no KCFLAGS)

fmt, clippy (`--workspace --all-targets -D warnings`), `cargo test --workspace --lib`, `make modules` (with the kernel-object gate), the full `tools/test_kernel_unit.sh` and `tests/offline`, all on c6400-node2 under /tmp. The results for each head are in hw-results/INTEGRATION-CONFLICTS.md ("Linux set" lines), because this file is part of the head it would describe.

## Left out

- #5469 (Rewindiam, gp100 board power cap governor): left out. It adds `src/nvidia/src/gpu/gp100_power_cap.rs`(+tests), and #5108 (notjpeg, merged earlier here) adds a different module with the same path and purpose, so the two cannot both be in one tree. #5469 also carries its own pre-merge copy of #5468's `gp100_power_sensor.rs` (b1b8db200), which conflicts with the merged #5468 in master (add/add in 14 places). Needs: rebase on master (drop b1b8db200) and agree with #5108 on one `gp100_power_cap` module.
- #5250 (Rewindiam): not tried. Superseded by its own split (#5468 merged, #5469).
- #5018 (notjpeg, P100 board-power sensor): not tried. master has #5468's `gp100_power_sensor.rs` at the same path.
- #5259 (tolgaguensal-lab, "Pascal bar1 identity map", 100 files, empty template body): not tried; #5257 by the same author is the scoped version and is used instead.
- #3979 (tbbuck, qualify the live rail before boosting past 1290 MHz): left out. Its base is 331 commits behind master, and master has since rewritten the same code in `src/nvidia/src/gpu/gv100_p0_boost.rs` (#5031 "above 1290 MHz the rail follows the V/F curve of the card", #5173 clock_order): 15 conflict hunks in that file. #5031 looks like it covers much of the same goal, so a sensible merge needs the author to rebase and say what is left on top of #5031. Our #5479 (boost) is in this tree instead.
- #3993 (tbbuck, keep stall interrupt recovery pending after partial rearm): left out. Base is 360 commits behind master; master moved the GV100 block out of `src/nvidia/kernel/ga10x_events.rs` (the PR edits ~870 lines there) and reworked the stall/PFIFO servicer in `rmapi_engine.rs` (7 hunks) and `gv100_irq_service.rs` (7 hunks). About 1400 conflict lines in the IRQ core; resolving them without the author risks a wrong IRQ path. Needs a rebase by the author.
- #5257 (tolgaguensal-lab, Pascal BAR1 identity map around USERD, KMS buffers inside it): left out. Master rewrote the USERD BAR1 span it edits (`rmapi_engine.rs`, now `UserdSpan` with a Maxwell page-table path) and `kernel-open/nvidia-modeset/nvidia_rs_modeset.c` moved (4 hunks), about 450 conflict lines. The KMS half is display, which is outside this branch's LLM/ffmpeg scope. Needs a rebase by the author on the new `UserdSpan`.
