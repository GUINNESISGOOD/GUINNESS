# Guinness v0.1.2

Full image quality inside 90% of the DXGI budget. On a 16 GB card that budget is about 13.6 GB, so the target is about 12.3 GB. The previous run sat at 14.0 GB used and 1.4 GB shared, which means Windows was paging video memory into RAM.

## Memory

- Off-screen kept textures on sparse heaps are dropped while use is over the target. Shown textures are not moved. Empty spare heaps were already released after a short idle.
- Past the DXGI budget, off-screen copies are freed in larger steps. Anything still in view, including textures from the last two seconds, stays.
- Draw distance is 1.5 again. The finest mips past 80 m are allowed while there is room. They are capped only while VRAM pressure is on, and they come back when pressure drops.
- Sun shadow quality stays the game's own setting. Ultra is still in F10.
- Ctrl+F9 writes `logs/vram-report-<time>.txt` with the live pools, the unnamed gap, and what that gap is (driver, DLSS, swap chain, descriptor heaps, pipeline blobs).
- F9 keeps the category bars, adds how many MB were reclaimed off-screen this session, and warns when local use is over the budget.

The unnamed 3.1 GB is not a list of layer resources with duplicate contents. It is DXGI use minus every pool this layer accounts, so it cannot be hashed or streamed from here.

## VODKA 0.7.1

- Single-wave compute shaders that keep several group-memory counters, including particle emitters, are paired per lane on 32-lane GPUs. A divergent barrier inside a per-lane region is refused instead of risking a GPU hang. From skuza-oss/vodka `0585b408`. Thanks to brunofgmag, lysergia25, christopear and Yahiake.
- A partial or failed texture update no longer replaces a complete 2D or 3D texture. From the same release.

Radeon-only fixes, the Linux launcher and Frame Warp were not taken.

## Known issues

- Alias-pool copies, title-memory mirrors, bind scratch and ray-tracing scratch are still sized by the existing allocators. Shrinking them live can drop lighting or a frame, so they were left as they are.
- The first launch after this update rebuilds translated shaders once, because the particle pairing changes the shader output. The pipeline cache on disk can still be reused.

Credits: Skuza, VODKA, frizzynero, brunofgmag, lysergia25, christopear, Yahiake. GPL-3.0.
