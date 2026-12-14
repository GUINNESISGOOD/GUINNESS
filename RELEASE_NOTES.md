# Guinness v0.1.1

Steadier frames at 3840x2160 with DLSS Quality, and the same build on a 12 GB laptop. The previous 95% VRAM target sat on the DXGI budget and trimmed textures that were loaded again a moment later. That showed up as a hitch every half second and a flickering picture.

## Memory

- The VRAM target is 90% of the DXGI budget on every card. Textures use what is left under that line.
- Trim waits until use is over the target, then frees a small chunk toward the target minus 300 MB. Textures kept in the last two seconds stay. The trim is not a full cache dump on the submit thread.
- Texture upgrades are 40 a frame with room, 10 under light pressure, and none while the card is over the target. Mips are not loaded ahead of that cap.
- Beyond about 80 m the streamer does not ask for the finest mip. Anything inside about 30 m still does.
- Streamed geometry stays tile-mapped unless the card has at least 14 GiB and the DXGI budget is at least 15 GiB. The choice is logged once.
- Moving shown textures between heaps is off unless F10 **0.1.0 streaming** is on, or `LARP_COMPACT_TEXTURES=1`.
- Block-compressed textures are left in BC1/BC3/BC4/BC5/BC7. The 5 second log reports format conversion as 0 MB.

## Picture

- Draw distance defaults to 1.25 (F10 still goes from 1.0 to 2.0) and is held after the game resets it.
- If the base frame rate stays under the target (default 55), or VRAM pressure is 1 or higher, far draw distance steps down toward 1.0. Nearby textures and near shadows are not reduced.
- Sun shadow quality is the game's own again. Ultra is still in F10. The nearest two cascades still update every frame.
- The automatic DLSS mip bias is clamped to -0.5. RCAS sharpening defaults to off. Both stay adjustable in F10.
- DLSS preset stays Auto (sharpest): M or L on a DLSS 4.5 DLL, otherwise K.

## Launcher

- F9 shows used / target / budget and the pressure level. Every 5 seconds the log prints those figures, memory by category, trimmed MB, the longest frame and its cause.
- F10 **0.1.0 streaming** restores the previous target, cache dumps and heap compaction for comparison.
- The launcher credits sit on the bottom bar. Updates from GitHub are unchanged.

Credits stay with Skuza, VODKA and frizzynero. GPL-3.0.

## Known issues

- The 1% lows are still poor: frequent hitches can drop the 1% low into single digits.
- The base frame rate can drop at times, especially when VRAM use goes over the target (memory pressure 2).

## Next: 0.1.2

Version 0.1.2 will try to optimize VRAM use without real compromises: reclaiming wasted and duplicated memory so full quality fits inside the budget, instead of lowering quality.
