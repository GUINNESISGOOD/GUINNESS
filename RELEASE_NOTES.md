# Guinness 0.5.0 RC 3

Opt in through the launcher's Beta update channel. The launcher ranks RC 3 above RC 2 and RC 1. A previously installed stable 0.5.0 ranks above all three candidates and requires a manual installation to switch back.

## Changes since RC 2

- Submit ordered command-list ranges with one final queue fence. Preserve execution boundaries and use the final completion value for deferred writes and coalesced uploads.
- Replace global pipeline completion notifications with per-pipeline publication. Ordinary gameplay draws poll briefly on first request and check once on later binds.
- Remove the timed foliage and geometry waits. Retain the existing early pipeline requests, mandatory culling synchronization and safeguards for persistent writes.

## Trade-offs

The shared fence can delay consumers that previously waited only for an early group. A cold pipeline may miss its first draw while workers compile it. Watch for temporary missing foliage, especially on first load. No changes to render resolution, draw distance or VRAM targets.

Build and packaging checks only. Frame pacing, visual behavior and GPU synchronization have not been verified in gameplay.
