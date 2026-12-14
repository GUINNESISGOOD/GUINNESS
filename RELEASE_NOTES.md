# Guinness v0.1.2

This build is the replacement 0.1.2. It is aimed at frame rate: Guinness should start and play at least as fast as Whiskey v0.1.1, without new menu options.

## Speed

- World draw distance is the game's own scale again (1.0). Only grass and trees stay at 1.5. The extra mip loads inside 30 m, the 80 m cap, and the driving lookahead are gone, so the streamer does the same work Whiskey did.
- The per-frame texture-upgrade write and the automatic draw-distance scaler no longer run on the game thread.
- The render-phase detour runs only when a profiler asks for it.
- Reflex sleeps only when the GPU is the bottleneck (more than 12 ms and at least half the frame). A CPU-bound frame does not take that sleep.
- During play, a pipeline that is not ready is skipped for that frame and finished by a worker. One-time pipelines and the startup load still wait, so hair and the sky are not lost. Pipelines used in earlier sessions are still preloaded from the drawn-pipeline list.
- Title fence waits no longer print a log line every few thousand wakes.

## Memory

- New texture heaps are 16 MB, so an empty tail cannot hold as much free space as a 64 MB block.
- Title-memory copies stop being placed in VRAM once that pool is over 400 MB. Further copies stay in system memory.
- New bind scratch stays off the card once card scratch passes 256 MB.
- Use above the DXGI budget still drops off-screen textures first. F9 warns when that happens.
- Every 5 seconds the log prints guest frame time, fence-wait time, Reflex sleep, GPU time, and the unaccounted remainder. F9 shows the last frame and GPU times. Nothing in that path runs string work on every draw while F9 is closed, except the atomics the 5 second line reads.

## From VODKA 0.7.1

- 32-lane particle shaders keep their own group-memory counters. A divergent barrier in a per-lane region is refused. From skuza-oss/vodka `0585b408` (brunofgmag, lysergia25, christopear, Yahiake).
- A partial texture update does not replace a complete texture.

Radeon-only changes, the Linux launcher, and Frame Warp are not in this build.

## Known issues

- The alias pool is still the packed size of the resources that share it (about 1.9 GB at 4K). Cutting it smaller broke lighting. It is not a fixed 4 GB allocation.
- Command-list preparation was not rewritten. A blind bind cache can drop draws. Prep still grows with the draw count.
- The first launch rebuilds translated shaders once because of the particle pairing. The pipeline cache on disk can be reused.

Credits: Skuza, VODKA, frizzynero, brunofgmag, lysergia25, christopear, Yahiake. GPL-3.0.
