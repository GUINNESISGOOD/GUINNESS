# Guinness 0.4.0 Beta 2

Enable **Beta update channel** in the launcher settings to receive this prerelease. The stable channel continues to receive Beta 1.

## GPU memory budgeting

- Reuse a DXGI memory-budget reading for up to 50 ms across frames. This avoids repeating the driver query solely because a new frame began.
- Carry placement accounting across the same sampling window and continue to charge texture-heap growth against available headroom.

## Texture streaming and submission

- Split speculative texture creation across two background workers on machines with at least 16 logical processors. Smaller systems use one worker.
- Preserve the combined queue capacity. If one worker queue is full, try the other without blocking the submitting thread.
- Start required parallel preparation at 24 pending operations and textures instead of 32 when memory pressure is low. The existing threshold of 12 under pressure is retained.
- Keep texture copy and publication order intact. Existing budget guards and inline preparation still apply.

## Validation and feedback

The Windows package was built and its SHA-256 verified. In-game performance, image quality and stability still need gameplay verification. This beta covers preparation and budgeting. A full command-translation rewrite and new image-quality changes are outside this build.

For a useful comparison, use the same scene and graphics settings on both betas. Compare base FPS, 1% lows, and the logged mip preparation time during the same camera movement or route.
