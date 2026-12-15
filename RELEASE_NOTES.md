# Guinness Launcher v0.3.1

This release combines every fix from the 0.3.1, 0.3.2 and 0.3.3 hotfixes into one update, plus follow-up fixes for geometry and pavement.

Extract the complete GuinnessLauncher-v0.3.1-win64.zip package.

## Changes

### Geometry and visibility

- Correct 12-byte geometry views near the start of loose buffers in RAM and GPU memory. The fix now also covers the shared GPU heap. [6d5bedb](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/6d5bedbf4c654d27274d5540da598de09230fc07), [9a39b7c](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/9a39b7c3a4db3e5e5005ae58eebb36086bb0ee46), [96e64f4](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/96e64f4e66d4ff5f7f2a12db85373af34e560fe5)
- Avoid hiding objects when only part of an occlusion proxy has reached the GPU. [76ee332](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/76ee332af27706575f2018097e833e43e282fa7d)
- Give pending world geometry one bounded worker completion opportunity per frame. [2dc5166](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/2dc5166d6c2ca25c1a153783236206cf17463ac4)
- Request the highest defined tree tier without overriding manual tree settings. [dd0053b](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/dd0053bb134886d3fa83bf7288b5f39af9763fce)

### Image quality

- Use the lowest default parallax occlusion quality to reduce dark seams on pavement. An explicit setting still takes priority. [96e64f4](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/96e64f4e66d4ff5f7f2a12db85373af34e560fe5)
- Use the translated volumetric cloud density pass on fresh and upgraded installs. [e290d77](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/e290d77787adf1c07849b107953e6c68d0f89837)
- Preserve mip selection for point transitions and deliberately prefiltered views. [20fd026](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/20fd026442a08ce1c64fa85560478159ddb69c10)
- Give glossy highlights more current-frame weight when Ray Reconstruction uses its fallback mask. [62e912d](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/62e912d21d93d903297e4d6d245894a2d2d3642c)
- Cap the default motion blur length at 8 and raise water quality, lighting and wave simulation to at least High. Explicit settings take priority. [5d1102f](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/5d1102f40cd1d707299b92f77e2612988ed5bfdf)
- Raise standard 256x128 and 512x256 water reflection pairs to 1024x512 unless overridden. [2adf49f](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/2adf49f4fbee5673b57e9836a4085d151db754cf)

### Frame pacing and CPU time

- Use DXGI queue readiness for base frames on supported swap chains, with a bounded wait and a standard swap chain fallback. Frame generation pacing stays with the generator. [b01e690](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/b01e690b1b4e897442f200cfaa8ab97561a8515e)
- Skip redundant Ray Reconstruction mask work when the game supplies its own mask. [188617b](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/188617b723e8bdcb5e43c42ee89fab3cddca6e52)
- Reduce repeated work in descriptor lookups, texture streaming and sampler setup. [76a3101](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/76a31010978c3f16594f0d4b47497e429b5c6d78), [e95a243](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/e95a243636afa710f4c30330a422d32e0837b926), [5dd37b6](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/5dd37b6be889e07ab635fcf0e586aa66df0d265c)

### Memory and streaming

- Cache decoded BCPack blocks in spare RAM on first use, trimmed incrementally up to 2 GiB. [f282595](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/f2825951e97b2256383b0ebd1f9cfa2d6c541829)
- Balance the decoded archive and texture caches against available RAM and commit headroom. [1b1d3ac](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/1b1d3ac52ab86d1e0d62b1495364d764ab40fb58), [d8abd2c](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/d8abd2cb8f3338c4d625b9770f7d4968c92c39bc)
- Give recently reused texture blocks a second chance before reading from disk again. [2525488](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/25254881ba14bcd2142e33dbd4c4e62923c07a65)
- Retire released GPU textures in small batches while protecting live and recently used views. [14d5e85](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/14d5e8577957c0c2832adb4a5bb2c9e303453dee)
- The experimental lossless RAM compression from the 0.3.2 hotfix has been removed again. The cache stores blocks uncompressed. [2203092](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/220309266567479e8382aff0c57bfc2b247d2548), [64b3cd3](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/64b3cd367dd6562dd3ef246144f885b7e95d8a0a)

### Overlay and logging

- Show game private memory and available system RAM separately in the performance overlay. [a512624](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/a512624506fbe50e4f184552e41712b973354230)
- Log private RAM, available RAM and commit headroom alongside each VRAM sample. [b2bbe1f](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/b2bbe1f28cfc3e2b832f17376904a20329b85094)

## Measured performance

| Stat | 0.3.1 | 0.3.2 | Difference |
|---|---:|---:|---:|
| Base FPS | 44.57 | 43.06 | -3.4% |
| Average 1% lows | 37.23 | 36.87 | -1.0% |
| Average VRAM | 10.16 GiB | 10.39 GiB | +0.23 GiB |
| Peak VRAM | 10.37 GiB | 11.04 GiB | +0.67 GiB |
| Draw calls/frame | 6,393 | 7,445 | +16.5% |
| Peak RAM texture cache | 76.95 MiB | 5.98 MiB | -92.2% |
| Analysed playtime | 142 s | 263 s | |

Measured on a PC with an RTX 5080 and a Ryzen 7 9850X3D.

## Known issues

- Not all geometry loads in yet: some objects can still disappear. The fix for rejected buffers with 12-byte elements now also covers shared GPU memory, and the default parallax occlusion strength is lowered to reduce black tile edges.
- Launchers on the 0.3.2 or 0.3.3 hotfix compare version numbers and will not offer this release automatically. Download the ZIP and extract the complete package once by hand.

Credits: Skuza, VODKA, frizzynero — for making the foundation of this launcher
