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

## Reconciliation map: where the branch's work goes

Master evolved the shared files independently while this branch grew
(`gv100_irq_service.rs` gained ~3.2k lines upstream; `pascal_cilp.rs` was
reworked by #5110/#5145; `pascal_sm_order.rs` and the `0x2080121b` handler
reached master on their own), so the branch cannot be merged mechanically,
and it should not be: upstream takes single-topic PRs. #5142 (62 files)
carries most of the remaining cluster. Item by item:

1. Secure-boot safety fixes (voltage compare in every wait, MMU quiescent
   under a running PMU, unload pending while the ACR may run, no unload image
   or MMU write while something may run, PFIFO-in-use refusal, PMU reset when
   registers hide, second voltage regulator): inside #5142's file scope
   (`gp100_secure_boot.rs`, `card_tests.rs`, `voltage.rs`). Reconcile there;
   do not extract separately until #5142 merges.
2. Signed-graphics-start kernel integration (opt-in GR start, firmware from
   `gp100.fw`, FECS/GPCCS start order, no second start after a fault, unload
   retry accounting, PMU queue notes): #5142 carries `gp100_signed_gr.rs`.
3. CILP save integration (instruction-level CUDA context saves, save counting,
   timed-out-preempt group note, FECS clear): the helpers are in master
   (#5110/#5145); the caller integration is inside #5142's scope
   (`rmapi_engine.rs`, `gv100_irq_service.rs`, `gr_golden` area).
4. Pascal pre-Volta RAMFC, CCSR runlist bind, GP106 routing, BAR1 identity
   in-flight tracking: #5142 touches `rmapi_node.c`, `channel_image.rs`,
   `fifo.rs`, `legacy_hal.rs`. Reconcile there.
5. UVM CE routing (TSG ID range 32..160, disjoint CE CCSR blocks, engine-type
   routing with NVLink mask, `ce_all_caps_for_arch`, pr1607 fail-closed,
   PCE-less CE exclusion, capability-bit preservation): #5142 touches
   `interface_dispatch.rs`, `rmapi_node.rs`, `legacy_hal.rs`,
   `providers/kernel_ce.rs`. Reconcile there.
6. GP100 engine lifecycle (MSI-only interrupts, stall-interrupt arming, single
   hung-preempt wait, non-draining channel reset, image-pointer retention,
   retired-channel retention, compute preemption mode, MMU fault records):
   #5142's scope.
7. Golden-context details (two seconds for FECS/GR, ctxsw reset without clock
   overrides, CILP in the cloned-context header): #5142's scope; the
   `0x2080121b` SM-order part is already in master.
8. `gp100.fw` records, WPR image, ACR load image, PMU queue heads: the ACR
   read and the PMU queue polling are in master (#3228); the branch's
   `wpr_blob.rs`/`pmu_fbq.rs` variants are older than master's — superseded,
   keep as reference only.
9. Standalone follow-ups: none left.
   - The `drm.ko.xz` preload fix (`stock_drm_preload_line`, commit
     `50ab7652c` on this branch) is superseded by master #4976, which stages
     a host-resolved compressed `drm.ko` (xz/zst/gz) decompressed into
     `/kmods` — the same effect, host-side, with tests.
   - The kernel stack-limit fit for the legacy activation (`dfec129a1`): its
     `channel.rs` hunk is inside #5142's scope; revisit after #5142 merges.

The branch stays as the hardware-tested reference tree for the reconciliation
above; nothing on it should be force-pushed or rebased while #5142 is open.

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