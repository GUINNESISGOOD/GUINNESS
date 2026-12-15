# Guinness v0.3.3

Extract the complete GuinnessLauncher-v0.3.3-win64.zip package.

- Correct 12-byte geometry views near the beginning of loose buffers in RAM and GPU memory. Treat incomplete occlusion draws conservatively and give pending world geometry a short worker wait once per frame. Tree detail and draw distance remain unchanged.
- Use DXGI queue readiness for base frames on supported swap chains with a bounded wait and a standard swap chain fallback. Leave frame generation pacing to the generator.
- Remove experimental RAM compression. Balance archive and texture caches against available physical and commit memory. Favor recently reused blocks when reading from disk and retire unused GPU textures in small batches.
- Raise standard 256x128 and 512x256 water reflection pairs to 1024x512 unless overridden. Skip redundant Ray Reconstruction mask generation when the game provides a mask.
- Log private RAM, available RAM and commit headroom alongside VRAM samples.

## Changes by commit

- [64b3cd3](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/64b3cd367dd6562dd3ef246144f885b7e95d8a0a) Remove experimental RAM compression and return cached texture blocks directly.
- [6d5bedb](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/6d5bedbf4c654d27274d5540da598de09230fc07) Place loose windows after their alignment reserve so early float3 views retain valid geometry.
- [76ee332](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/76ee332af27706575f2018097e833e43e282fa7d) Avoid hiding objects when only part of an occlusion proxy reached the GPU.
- [2dc5166](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/2dc5166d6c2ca25c1a153783236206cf17463ac4) Give pending world geometry one bounded worker completion opportunity per frame.
- [d8abd2c](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/d8abd2cb8f3338c4d625b9770f7d4968c92c39bc) Balance the decoded archive and texture caches against shared RAM and commit headroom.
- [2525488](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/25254881ba14bcd2142e33dbd4c4e62923c07a65) Give previously reused texture blocks a second chance before reading from disk again.
- [14d5e85](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/14d5e8577957c0c2832adb4a5bb2c9e303453dee) Age released GPU textures in small batches while preserving live and recently used views.
- [b01e690](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/b01e690b1b4e897442f200cfaa8ab97561a8515e) Use bounded DXGI queue pacing at frame origin while preserving generator pacing and poll deadlines.
- [2adf49f](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/2adf49f4fbee5673b57e9836a4085d151db754cf) Raise low-resolution water reflection pairs together while preserving manual settings.
- [188617b](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/188617b723e8bdcb5e43c42ee89fab3cddca6e52) Skip redundant reconstruction mask work when the game supplies its own mask.
- [b2bbe1f](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/b2bbe1f28cfc3e2b832f17376904a20329b85094) Record private RAM and system headroom alongside each video memory sample.
- [9a39b7c](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/9a39b7c3a4db3e5e5005ae58eebb36086bb0ee46) Keep float3 alias grids on GPU-mapped windows and charge their full allocation to placement.

## Validation

Build only. The visibility changes target specific causes of missing geometry. The game controls visibility and streaming requests. Active resources remain protected even outside the camera view. No new frame rate cap is imposed. Visual stability, reflection quality and a 45 FPS average have not been verified in game.
