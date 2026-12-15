# Guinness v0.3.1

Extract the complete GuinnessLauncher-v0.3.1-win64.zip package.

- Request Ultra tree quality by default while respecting explicit settings. World distance remains at 1.2x by default.
- Use the translated cloud density shader to investigate visible blocks. Preserve the original mip choice for point transitions and restricted or prefiltered samplers in automatic soft mode.
- Cache decoded BCPack blocks on first use when at least 8 GiB of physical memory is available. The cache can grow to 2 GiB with at least 20 GiB available and shrinks under pressure.
- Reduce repeated calculations in descriptor lookups, texture streaming and sampler setup.

## Changes by commit

- [e290d77](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/e290d77787adf1c07849b107953e6c68d0f89837) Use the translated volumetric cloud density pass on fresh and upgraded installs.
- [20fd026](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/20fd026442a08ce1c64fa85560478159ddb69c10) Preserve mip selection for point transitions and deliberately prefiltered views.
- [dd0053b](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/dd0053bb134886d3fa83bf7288b5f39af9763fce) Request the highest defined tree tier without overriding manual tree settings.
- [f282595](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/f2825951e97b2256383b0ebd1f9cfa2d6c541829) Cache decoded blocks on first use with spare RAM and trim incrementally up to 2 GiB.
- [76a3101](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/76a31010978c3f16594f0d4b47497e429b5c6d78) Read command list identity once per promoted descriptor cache key.
- [e95a243](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/e95a243636afa710f4c30330a422d32e0837b926) Compute the streaming distance multiplier once per frame instead of per texture.
- [5dd37b6](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/5dd37b6be889e07ab635fcf0e586aa66df0d265c) Cache automatic sampler bias when the render ratio changes.

## Validation

Build only. Tree visibility still depends on game submissions. Higher tree detail and the translated cloud shader can cost GPU time. The RAM cache covers eligible file-backed BCPack requests. Visual fixes and frame rate changes await in-game verification.
