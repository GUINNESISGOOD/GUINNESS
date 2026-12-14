# Guinness v0.3.0

Extract the complete GuinnessLauncher-v0.3.0-win64.zip package.

- Synchronize DLSS-G presentation on supported displays by default. Keep consecutive color guides separate and reset history on camera cuts and layout changes.
- Reuse frequently requested BCPack data in RAM and shorten retention of released textures under VRAM pressure.
- Extend default world detail distance by 20% and ease speed-dependent texture prefetching. Stagger distant shadow work when updates are spaced apart.
- Reduce allocation and scheduling overhead during texture bursts. Record base frame rates and slow-frame averages separately from generated frames.

## Changes by commit

### Frame generation

- [afe545f](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/afe545f7288bdab5e2313d2fcd6ab502d073d818) Synchronize supported DLSS-G presents and exclude tearing flags during interpolation.
- [fed0132](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/fed0132ea7f8387913d2c2f90ffd64fd6b0e3814) Invalidate interpolation history across resolution, depth convention and multiplier changes.
- [488f160](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/488f1608e43db620eb5f192b23fd99d829bada9e) Reject stale camera motion after teleports, camera cuts and abrupt zooms.
- [8acf8d8](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/8acf8d8284619c44b49f79cecafc8d9cbc5e4a17) Validate depth and motion extents and reject nonfinite guide data before GPU copies.
- [ae96a32](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/ae96a327864fdf2e93cce14884c0f25bc0a879d7) Keep discontinuous frames out of DLSS-G stall recovery and discard stale warp output.
- [2fd5cda](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/2fd5cda523d48f6ea0a90ec3a4a35906e0f95d0c) Alternate native and stretched DLSS-G color guides and reject incomplete frame sets.
- [41e4bef](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/41e4bef6e6bde2de2832ce4f9fc0384cd7e41189) Keep depth and velocity guides out of the reuse pool through the following tag fence.
- [7d209f1](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/7d209f107931f3d2d3bc20a785c22e5640639ca3) Release color history and guide leases through graphics retirement on resize and FG shutdown.
- [4006998](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/4006998d8e181a78be94c1ee5f158abb92caa2ac) Validate single-sample guide layouts and reuse their descriptions for copy allocation.

### Memory and texture reuse

- [5bc31df](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/5bc31df0f9fbb8062de66da82fd2d94d2a96faf2) Retain verified BCPack blocks in a bounded nonblocking RAM cache for repeat views.
- [48b353c](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/48b353cad1a030b30e06f2ae8f85f65ec52f52a8) Filter one-pass scenery out of RAM through bounded second-touch admission.
- [2e4a9f5](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/2e4a9f59e97a4a9118cdeebf9a85f6c7c4c16257) Resize the decoded cache with available physical memory and shed blocks under pressure.
- [ec4de46](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/ec4de46fec3974c0949433916aa1bd6c71bd0a4d) Charge unsampled texture heap growth and a full block against speculative mip headroom.
- [d22e89f](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/d22e89fae6d62590927601646f742e3be353ff31) Scale idle texture retirement to DXGI debt while preserving active handles.
- [4d5f64f](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/4d5f64fcb5d6f65be86e7e412ed27b9468cce6cb) Reduce idle scratch and constant pool retention as memory pressure rises.
- [2a5962f](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/2a5962f02c919ae98f3dd1072dfdf96c8e5631d3) Shorten the released texture grace window near budget and bound protected excess.
- [f5183a0](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/f5183a0b787117ff15f1c6ce6b137f0b8def3780) Seed reuse history on initial decode and report RAM returns separately from disk reads.

### Translation and frame timing

- [3b6ff62](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/3b6ff6219b5d6d32e2589e36834e54157e3b35f5) Recycle bounded mip submission storage without carrying resource references between batches.
- [27c39b4](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/27c39b4164aa12109f07546f8707f27eaa6d05e2) Size transition and resource tables once for bursts of streamed texture copies.
- [40fda12](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/40fda12d992d4aea97d25c41fa654a26c80e8660) Report base FPS and reciprocal slowest one and tenth percent frame times independently of FG.
- [df859c5](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/df859c5b503dcb9e59b45ac39534d2dc95d5df05) Dispatch medium texture bursts earlier and transfer ownership directly to preparation workers.
- [fa5069a](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/fa5069acdf52a05205b777c24650562518e3fcca) Index fragmented heap candidates once to shorten exclusive texture maintenance.
- [9531e89](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/9531e893d70865215525c1cf9808843a122cbd2b) Reuse resolved detile dispatches and skip sorting ordered scratch ranges.

### World detail and streaming

- [e3006cc](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/e3006ccf15418427c86547b7efd8bb8ce71fcbbc) Track texture downgrade hysteresis by frame and destination band instead of call count.
- [37da760](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/37da7609e84e6e2cc69a34e0c317412e7d8332c3) Shard streaming owner state and limit stale entry cleanup to a single bucket.
- [2a5ddc5](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/2a5ddc52b56785f449938ee802319c476ea1f449) Extend world object detail by default and honor captured and explicit distance settings.
- [ea67c8e](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/ea67c8e8a92e1c7ba817cd62bb6cd6eea806b611) Align small-object culling and grass detail with the extended world radius.
- [f72e880](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/f72e880afaa5b203e85f3e2adad1408400e3f56c) Prefetch finer texture bands proportionally to travel speed on supported builds.
- [f537502](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/f5375025f7b4deffbc951981c96b083e4b892ba5) Ease streaming thresholds across speed changes and accelerate withdrawal under pressure.
- [db66968](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/db66968eb85ee774306eb8588e53b88f2685641f) Warm both far shadow cascades and stagger their refresh at reduced update cadences.

## Limits and validation

The RAM cache holds eligible decoded blocks up to 256 MiB, depending on available memory. Live GPU resources remain protected. Separate frame generation guides require additional VRAM. Synchronized presentation can limit base FPS at high generation multipliers.

The game still controls when it submits trees and shadow casters. These changes do not add a per-tree fade. Build only. In-game performance, motion quality and 8 GB operation remain unverified.
