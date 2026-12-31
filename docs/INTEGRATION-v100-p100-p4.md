# Integration branch: v100-p100-p4

Status note for the `v100-p100-p4` branch, written 2026-12-31 against upstream
master `9f761388d`. The branch is a staging integration of the P100/V100/P4
LLM-optimisation work (fleet card LLM-14); it is not a pull request and is not
meant to be merged as one. Upstream takes single-topic PRs (AGENTS.md §3); the
extraction list at the bottom is how this branch's remaining work reaches
master.

## What the branch is

- Merge-base with master: `2cd2eff53`. Tip: `cf0f32d65`. 80 commits, 46 files
  differ from master.
- The tree is the configuration the P100 CUDA work was hardware-tested in on
  the fleet's Tesla P100 (see the #5142 and #5140 pull requests and the V100
  field report, #5184).
- Branch tip is also mirrored at `nas/v100-p100-p4` (same sha).

## Authors

| Author | Commits |
| --- | --- |
| dcr000 <103566699+dcr000@users.noreply.github.com> | 53 |
| zansatsu0 <22949388+zansatsu0@users.noreply.github.com> | 16 |
| paulsmitz <76525214+paulsmitz1@users.noreply.github.com> | 8 |
| her2604d <her2604d@users.noreply.github.com> | 2 |
| Dino Vitale <chaotikdino@gmail.com> | 1 |

Original authorship is preserved on every commit; this note adds no code.

## What already reached master

These branch subjects are in master's history (verified by exact subject,
2026-12-31):

- `gpu/gp100_secure_boot: load FECS and GPCCS through the PMU's firmware and
  start them`
- `gpu/gp100_acr: read GP100's ACR firmware and prepare its images`
- `gpu/gp100_gr_init: PGRAPH setup before the context controllers start`
- `gpu/gr_golden: GP100 golden-context programming`

Related upstream work that supersedes parts of the branch: #5110 (pure CILP
compute-preemption helpers), #5145 (CILP group state and the `0x20801210`
handler), #3121 (signed-graphics-start firmware check), #5058 and #5030 (the
shared Falcon IMEM/DMEM loops the cluster's firmware paths now assume).

## What is in open pull requests

- #5142 `gp100-cuda-channels` — CUDA channels on a Tesla P100. An independent
  rework for current master (62 files); it does not carry this branch's
  commit history, so the two will be reconciled at merge time, not by merge.
- #5140 `gp100-open-loop-clock` — P100 core clock in open loop at boot voltage.
- #5082, #5085 — the VM multi-GPU work (shared group, PCI hole size); the
  branch tip's `vm:` commits are their earlier forms.
- #4964 — uvm replayable-fault confirmation; the branch tip's `uvm:` commit is
  its earlier form.
- #5159 — pre-GSP GV100 dma-buf export resolution.

## What is unique to the branch (extraction list)

Master evolved the shared files independently while this branch grew
(`gv100_irq_service.rs` gained ~3.2k lines upstream; `pascal_cilp.rs` was
reworked by #5110/#5145), so the branch cannot be merged mechanically. The
remaining unique work, in extraction order (each item to be re-implemented on
current master as its own single-topic PR):

1. Secure-boot safety fixes: compare the voltage in every wait and leave the
   MMU alone under a running PMU; keep the unload pending while the ACR may
   still run; no unload image and no MMU write while something may still run;
   refuse a card whose PFIFO is in use; reset the PMU even when it hides its
   registers; watch the second voltage regulator.
2. Signed-graphics-start kernel integration: the opt-in GR start parameter and
   interface, firmware from `gp100.fw`, FECS/GPCCS start before the runtime and
   release after it, no second firmware start after a fault, voltage compare
   while the card is in use, unload retry accounting, PMU queue notes.
3. CILP save integration: saving CUDA contexts at instruction level, counting
   finished CILP saves from 0 at each start, noting the group whose preempt
   timed out, clearing a finished CILP save at FECS.
4. Pascal pre-Volta RAMFC, CCSR runlist bind and GP106 routing; caller-owned
   BAR1 identity maps in degraded Pascal USERD mode; in-flight BAR1 identity
   token tracking until fd publication.
5. UVM CE routing: reserve the CE hardware TSG ID range (32..160) and disjoint
   CE CCSR channel blocks; route CE TSGs by UVM engine type with the active
   NVLink mask; share `ce_all_caps_for_arch` direction flags; fail PTOP
   discovery closed (pr1607); leave copy engines without a PCE out of the PTOP
   table; preserve RM CE capability bits and restore tuning on activation
   error.
6. GP100 engine lifecycle: MSI-only interrupts for a GP100 that runs channels,
   stall-interrupt arming before sources are enabled and again after a poll,
   single wait for a hung preempt at teardown, channel-hardware reset for a
   GP100 that does not drain, image-pointer retention for a context that did
   not stop, retired-channel retention until its group left the engine, the
   compute preemption mode a client asks for, MMU fault records of a GP100.
7. Golden-context details: two seconds for GP100's FECS and GR, context-switch
   reset without the clock overrides, CILP in the cloned-context header,
   `0x2080121b` from stock-numbered Pascal SM order.
8. `gp100.fw` records: graphics firmware records and the WPR image made from
   them, the 580.178.04 ACR load image, Pascal PMU command-queue heads.
9. Misc: the kernel stack-limit fit for the legacy activation, `drm.ko.xz`
   preload order in the VM runner.

## The other tracks

- P4 (GP104): `p4/combined-claude` (fork, `806168a23`) is the separate P4
  integration; the GP104 feature work also lands through #5156, #5158, #5164,
  #5144 and #5121.
- V100: #5159 (dma-buf), #5182 (interrupt-driven UVM replayable faults, by
  tbbuck, touches the same IRQ-service area as extraction item 6) and the
  field report #5184.

## Provenance

The optimisations on this branch carry the learnings from the SCREAM and 404
efforts (preemption and fault-handling discipline from SCREAM; multi-GPU VFIO
guest layout from 404) applied to the P100, V100 and P4. The commits do not
cite the source projects; the mapping is by function: the items above are the
P100/V100 realisations of those learnings, and the P4 side follows the same
patterns through the GP104 work listed above.