# Guinness v0.3.2

Extract the complete GuinnessLauncher-v0.3.2-win64.zip package.

- Give glossy highlights more current-frame weight when Ray Reconstruction uses its fallback mask. A mask supplied by the game still takes priority.
- Cap the default motion blur length at 8 and raise water quality, lighting and wave simulation to at least High. Explicit settings take priority. Draw distance is unchanged.
- Experiment with lossless compression for decoded BCPack data in RAM. A single background worker tries level 1 zlib on blocks from 64 KiB to 1 MiB. Only blocks saving at least 25% are stored compressed.
- Check the zlib stream and decoded length before reuse. Fall back to the disk cache on decode failure. The original game files and GPU texture formats are unchanged.
- Adjust cache limits using available physical memory and commit headroom. Report compression savings and decoded hits in the log. Show game and available system RAM separately in the overlay.

## Changes by commit

- [62e912d](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/62e912d21d93d903297e4d6d245894a2d2d3642c) Reduce temporal smearing on glossy highlights in the fallback reconstruction mask.
- [5d1102f](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/5d1102f40cd1d707299b92f77e2612988ed5bfdf) Limit long default motion trails and raise low water lighting and wave settings.
- [2203092](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/220309266567479e8382aff0c57bfc2b247d2548) Compress reusable BCPack blocks losslessly on a bounded background worker.
- [1b1d3ac](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/1b1d3ac52ab86d1e0d62b1495364d764ab40fb58) Retain a small return cache near the memory watermark and check commit headroom.
- [a512624](https://github.com/GUINNESS-IS-GOOD/GUINNESS/commit/a512624506fbe50e4f184552e41712b973354230) Distinguish process private memory from available system RAM in the performance overlay.

## Validation

Build only. The changes target haze on reflective surfaces and moving vehicles. Their visual impact remains unverified. Cache compression trades CPU time for RAM capacity. No FPS or VRAM improvement is claimed.
