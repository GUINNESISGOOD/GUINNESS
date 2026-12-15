# Guinness 0.4.2 Beta 1

This is a **prerelease** and a preparation step for the big **0.5** release. Enable the **Beta update channel** in launcher settings to receive it.

## Performance

- Reduce host-GPU fence waits and narrow synchronization in the fence, host and residency paths, so the CPU spends less time blocked on GPU fences.
- Cut command-submission overhead: fewer allocations and fewer tiny submission groups in submission prep, batched consecutive root-state updates under one lock, and optimized pipeline binding and root-state invalidation.
- Remove skipped-sleep accounting overhead in the Reflex path.

## Unchanged

- Draw ordering, render resolution and VRAM targets are the same as 0.4.1.
- Trees and grass keep the single shared draw distance from 0.4.1.

## Notes

This beta targets the CPU/submission bottleneck seen in the 0.4.1 logs (long per-frame fence waits with roughly 10k draws per frame). Its effect on FPS requires in-game verification. Groundwork for the larger 0.5 release.