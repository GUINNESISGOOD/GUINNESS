# Guinness 0.3.1 consolidated update

This release brings together the 0.3.1, 0.3.2 and 0.3.3 hotfixes and adds two follow-up changes for geometry and ground surfaces.

## Geometry and surfaces

- Reserve leading space in the shared GPU heap so 12-byte geometry views can align even near the start of the buffer. This extends the loose-buffer fix from 0.3.3.
- Use the lowest default parallax occlusion quality to reduce dark seams on pavement. An explicit setting still takes priority.
- Keep the existing world draw distance and default tree tier.

## Included hotfixes

### 0.3.1

- Use the translated volumetric cloud density pass on fresh and upgraded installs. [Commit e290d77](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/e290d77787adf1c07849b107953e6c68d0f89837)
- Preserve mip selection for point transitions and deliberately prefiltered views. [Commit 20fd026](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/20fd026442a08ce1c64fa85560478159ddb69c10)
- Request the highest defined tree tier without overriding manual tree settings. [Commit dd0053b](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/dd0053bb134886d3fa83bf7288b5f39af9763fce)
- Cache decoded blocks on first use with spare RAM and trim incrementally up to 2 GiB. [Commit f282595](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/f2825951e97b2256383b0ebd1f9cfa2d6c541829)
- Read command list identity once per promoted descriptor cache key. [Commit 76a3101](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/76a31010978c3f16594f0d4b47497e429b5c6d78)
- Compute the streaming distance multiplier once per frame instead of per texture. [Commit e95a243](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/e95a243636afa710f4c30330a422d32e0837b926)
- Cache automatic sampler bias when the render ratio changes. [Commit 5dd37b6](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/5dd37b6be889e07ab635fcf0e586aa66df0d265c)

### 0.3.2

- Reduce temporal smearing on glossy highlights in the fallback reconstruction mask. [Commit 62e912d](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/62e912d21d93d903297e4d6d245894a2d2d3642c)
- Limit long default motion trails and raise low water lighting and wave settings. [Commit 5d1102f](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/5d1102f40cd1d707299b92f77e2612988ed5bfdf)
- Compress reusable BCPack blocks losslessly on a bounded background worker. [Commit 2203092](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/220309266567479e8382aff0c57bfc2b247d2548)
- Retain a small return cache near the memory watermark and check commit headroom. [Commit 1b1d3ac](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/1b1d3ac52ab86d1e0d62b1495364d764ab40fb58)
- Distinguish process private memory from available system RAM in the performance overlay. [Commit a512624](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/a512624506fbe50e4f184552e41712b973354230)

### 0.3.3

- Remove experimental RAM compression and return cached texture blocks directly. [Commit 64b3cd3](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/64b3cd367dd6562dd3ef246144f885b7e95d8a0a)
- Place loose windows after their alignment reserve so early float3 views retain valid geometry. [Commit 6d5bedb](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/6d5bedbf4c654d27274d5540da598de09230fc07)
- Avoid hiding objects when only part of an occlusion proxy reached the GPU. [Commit 76ee332](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/76ee332af27706575f2018097e833e43e282fa7d)
- Give pending world geometry one bounded worker completion opportunity per frame. [Commit 2dc5166](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/2dc5166d6c2ca25c1a153783236206cf17463ac4)
- Balance the decoded archive and texture caches against shared RAM and commit headroom. [Commit d8abd2c](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/d8abd2cb8f3338c4d625b9770f7d4968c92c39bc)
- Give previously reused texture blocks a second chance before reading from disk again. [Commit 2525488](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/25254881ba14bcd2142e33dbd4c4e62923c07a65)
- Age released GPU textures in small batches while preserving live and recently used views. [Commit 14d5e85](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/14d5e8577957c0c2832adb4a5bb2c9e303453dee)
- Use bounded DXGI queue pacing at frame origin while preserving generator pacing and poll deadlines. [Commit b01e690](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/b01e690b1b4e897442f200cfaa8ab97561a8515e)
- Raise low-resolution water reflection pairs together while preserving manual settings. [Commit 2adf49f](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/2adf49f4fbee5673b57e9836a4085d151db754cf)
- Skip redundant reconstruction mask work when the game supplies its own mask. [Commit 188617b](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/188617b723e8bdcb5e43c42ee89fab3cddca6e52)
- Record private RAM and system headroom alongside each video memory sample. [Commit b2bbe1f](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/b2bbe1f28cfc3e2b832f17376904a20329b85094)
- Keep float3 alias grids on GPU-mapped windows and charge their full allocation to placement. [Commit 9a39b7c](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/9a39b7c3a4db3e5e5005ae58eebb36086bb0ee46)

The lossless RAM compression experiment from 0.3.2 was removed in 0.3.3. The consolidated build uses the uncompressed cache.

## Upgrading from 0.3.2 or 0.3.3

Download the ZIP and extract the complete package. Launchers installed from those releases compare version numbers and require a one-time manual installation of this consolidated release.

## Validation

The palm-tree and pavement changes still need in-game verification.
