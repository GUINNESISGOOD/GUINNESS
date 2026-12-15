# Guinness Launcher v0.3.3

Guinness Launcher is a community build based on [Whiskey](https://github.com/nerofrizzy/Whiskey) and [VODKA](https://github.com/skuza-oss/vodka), licensed under GPL-3.0-or-later. It runs Xbox Series game files on Windows PCs with NVIDIA RTX graphics.

## v0.3.3

- Correct 12-byte geometry views near the beginning of loose buffers in RAM and GPU memory. Treat incomplete occlusion draws conservatively and give pending world geometry a short worker wait once per frame. Tree detail and draw distance remain unchanged.
- Use DXGI queue readiness for base frames on supported swap chains with a bounded wait and a standard swap chain fallback. Leave frame generation pacing to the generator.
- Remove experimental RAM compression. Balance archive and texture caches against available physical and commit memory. Favor recently reused blocks when reading from disk and retire unused GPU textures in small batches.
- Raise standard 256x128 and 512x256 water reflection pairs to 1024x512 unless overridden. Skip redundant Ray Reconstruction mask generation when the game provides a mask.
- Log private RAM, available RAM and commit headroom alongside VRAM samples.

## v0.3.2

- Give glossy highlights more current-frame weight when Ray Reconstruction uses its fallback mask. A mask supplied by the game still takes priority.
- Cap the default motion blur length at 8 and raise water quality, lighting and wave simulation to at least High. Explicit settings take priority. Draw distance is unchanged.
- Experiment with lossless compression for decoded BCPack data in RAM. A single background worker tries level 1 zlib on blocks from 64 KiB to 1 MiB. Only blocks saving at least 25% are stored compressed.
- Check the zlib stream and decoded length before reuse. Fall back to the disk cache on decode failure. The original game files and GPU texture formats are unchanged.
- Adjust cache limits using available physical memory and commit headroom. Report compression savings and decoded hits in the log. Show game and available system RAM separately in the overlay.

## v0.3.1

- Request Ultra tree quality by default while respecting explicit settings. World distance remains at 1.2x by default.
- Use the translated cloud density shader to investigate visible blocks. Preserve the original mip choice for point transitions and restricted or prefiltered samplers in automatic soft mode.
- Cache decoded BCPack blocks on first use when at least 8 GiB of physical memory is available. The cache can grow to 2 GiB with at least 20 GiB available and shrinks under pressure.
- Reduce repeated calculations in descriptor lookups, texture streaming and sampler setup.

## v0.3.0

- Synchronize DLSS-G presentation on supported displays by default. Keep consecutive color guides separate and reset history on camera cuts and layout changes.
- Reuse frequently requested BCPack data in RAM and shorten retention of released textures under VRAM pressure.
- Extend default world detail distance by 20% and ease speed-dependent texture prefetching. Stagger distant shadow work when updates are spaced apart.
- Reduce allocation and scheduling overhead during texture bursts. Record base frame rates and slow-frame averages separately from generated frames.

## v0.2.4

- Transition depth and motion textures for frame generation using the current command list layouts. Clear previous camera motion on DLSS-G history resets.
- Avoid stacking automatic negative mip bias on top of existing compensation. Apply 16x filtering to eligible trilinear samplers even when their maximum was already set to 16.
- Limit sharpened highlights and dark edges to the local color range.

## v0.2.3

- Keep scalar shader buffer reads on NVIDIA while investigating a driver crash during command recording.
- Adjust texture upgrades to available VRAM and recent texture processing time. Restore throughput gradually after a spike.
- Start parallel texture creation at 16 pending textures under memory pressure. Include mip processing time and the adaptive limit in hitch logs.

## v0.2.2

- Prioritizes command lists needed for the next submission. With async compute active, recording stays at five workers even if a higher count is requested.
- Groups compatible shader reads, refreshes GPU-written buffer views and keeps related texture copies together. Reduces idle buffer retention and adjusts texture upgrades to the current VRAM budget.
- Allows up to three seconds for pending storage reads and CPU texture conversion before the first world tick. Streaming continues during gameplay.
- Keeps graphics settings unchanged. The first launch may rebuild cached shaders.

## v0.2.1

- Keeps the game's built-in five render-recording workers by default so its async-compute queue stays available and the translator has CPU headroom. Explicit worker settings remain supported.

## v0.2.0

- Keeps the default VRAM target at 90% of the DXGI budget. Mip textures are prepared ahead only while the existing streaming budget allows it; otherwise they are created by the normal drain path.
- Records at most 24 texture-copy regions per submission. Remaining regions keep their resources and queue order for a later submission.
- Uses the established uploaded-buffer allocation path, including the existing shared heap allocator where applicable.
- Retains the full `log2(render width / output width)` upscaler mip bias, 0.25 default RCAS sharpening, and 16x anisotropic filtering for mip-filtered samplers.

## Install

1. Download `GuinnessLauncher-v0.3.3-win64.zip` from [Releases](https://github.com/GUINNESS-IS-GOOD/GUINNESS/releases).
2. Extract the archive to a folder such as `C:\Games\Guinness`.
3. Keep the launcher, engine, updater, shader files, licenses, and README together.
4. Start `guinness-launcher.exe` and select your game folder. Required runtimes are downloaded when needed.

The launcher starts the `guinness.exe` beside it. Saves, settings, logs, and shader caches use Guinness's own data folders. The Whiskey updater is disabled for this build; Guinness updates are offered by its own launcher.

## In game

- **F9** shows the build label, frame timing, VRAM use and budget, render and output sizes, and upscaler state.
- **F10** opens the existing graphics controls.

No additional setup options are required. You need your own game files. NVIDIA RTX graphics are recommended.

## Credits

The foundation comes from Skuza and VODKA, with work from frizzynero and Whiskey. Guinness also includes upstream VODKA 0.7.1 particle fixes credited in the release notes. Source code is included in this repository under GPL-3.0-or-later.
