# Guinness Launcher

## 0.6.0-beta.2

- Bound CPU texture uploads by the D3D12 footprint, including an unpadded final row. Reuse footprint queries across array layers of the same mip.
- Remove unused adaptive-distance and live controller paths. Refresh overlay pace text when its settings change.
- Share sampler table mirroring code while preserving the original heap lookup rules.
- Keep translated texture SRVs and UAVs in the original tables by default to reduce transient descriptor demand when many draw calls are recorded together.
- Sanitize invalid Ray Reconstruction material inputs and retain more history on ordinary reflections when the title does not provide its own reactive mask.
- Release idle shared and readback heaps. Under RAM pressure retain fewer upload arenas, inactive shadow copies and released texture mips.

## 0.6.0-beta.1

- Release empty fixed-tile and general VRAM heaps after an idle grace period, including before the card runs short of memory.
- Keep fewer released texture mips when the local memory budget has little headroom. Live textures and their requested mip levels are preserved.
- Reduce idle CPU read and snapshot buffer ceilings from 192 MiB combined to 72 MiB.
- Move existing pipeline requests forward without queuing a duplicate.
- Increase sharpening on coherent mid-contrast detail and reduce it at high-contrast edges and isolated pixels in the DLSS RCAS pass.

## 0.5.0-rc.3

Use the Beta channel to upgrade from RC 1 or RC 2. A stable 0.5.0 installation requires a manual switch to RC 3.

- Submit ordered command-list ranges with one final queue fence. Preserve execution boundaries and use the final completion value for deferred writes and coalesced uploads.
- Replace global pipeline completion notifications with per-pipeline publication. Ordinary gameplay draws poll briefly on first request and check once on later binds.
- Remove the timed foliage and geometry waits. Retain the existing early pipeline requests, mandatory culling synchronization and safeguards for persistent writes.

## 0.5.0-rc.2

- Keep depth-copy descriptors valid until GPU completion and correct mip selection and border taps for explicit texture gathers.
- Pair lanes for the single-wave visibility shader on 32-lane hardware and preserve ballot results across both halves.
- Match reflection guides to the surface frame, handle packed normal data and reuse the gloss sample in Ray Reconstruction.
- Recycle command metadata across threads within the existing pool budget. Reduce repeated object pins, scheduler allocations and unused vertex-slot scans.

## 0.5.0-rc.1

- Limit admission to the released mip cache during streaming bursts. Scale retention with available RAM and GPU headroom.
- Release idle staging arenas, read buffers and CPU snapshots under RAM pressure.
- Reduce command recording work for mip copies, compute detiling, pipeline holds and upload views.
- Sharpen coherent mid-contrast details in the existing DLSS RCAS pass.
- Include idle mip usage and RAM pressure in the five-second memory summary.

## 0.4.2-beta.2

- Retry unresolved descriptors and prevent incomplete mip generations from propagating through copies or the texture cache.
- Order GPU buffer snapshots with scoped barriers and retire displaced views outside descriptor locks.
- Batch copy preparation, reuse upload and planning storage, and request geometry pipelines earlier during recording.

## 0.4.2-beta.1

- Reduce host-GPU fence waits and tighten completion handling so the CPU blocks less on GPU fences.
- Cut command-submission overhead: fewer allocations and fewer tiny submission groups, batched root-state updates under one lock, and optimized pipeline binding.
- Draw ordering, render resolution and VRAM targets are unchanged. In-game verification still outstanding.


## 0.4.1

- Trees and grass follow the draw distance with the same scale as everything else. No separate tree distance and no forced tree quality.

## 0.4.0-beta.6

- Same package as the 0.4 release candidate, numbered so the existing launcher beta channel lists it.
- Grass and tree detail follow the same draw distance as the rest of the world.

## 0.4.0-beta.5

- Package the translator rewrite for in-game testing. Replay storage, submission planning and shader dataflow from this branch are included.

## 0.4.0-beta.4

- Rework submission-batch scheduling and indirect-command validation.
- Prepare foliage graphics pipelines earlier and allow a bounded worker wait when a foliage pipeline is still compiling.

## 0.4.0-beta.3

- Rework texture-upgrade pacing, RAM cache budgeting and VRAM retirement.
- Treat pending zero occlusion results conservatively and log indirect draw failures in release builds.

## 0.4.0-beta.2

- Reuse the DXGI memory budget sample for up to 50 ms across frame boundaries.
- Allow two bounded texture-preparation workers on systems with at least 16 logical processors.
- Begin parallel preparation of medium texture bursts earlier.

## 0.4.0-beta.1

- Add an opt-in beta update channel for numbered GitHub prereleases.

## 0.3.1

Combines all fixes from the 0.3.1, 0.3.2 and 0.3.3 hotfixes, plus follow-up fixes for geometry and pavement. See RELEASE_NOTES.md for details and measured performance.

- Correct 12-byte geometry views near the start of loose buffers, now including the shared GPU heap. Treat incomplete occlusion draws conservatively and give pending world geometry a short worker wait once per frame. Request the highest tree tier unless set manually.
- Lower the default parallax occlusion quality to reduce dark pavement seams. Use the translated cloud density pass, preserve mip selection for point and prefiltered views, sharpen glossy highlights under the Ray Reconstruction fallback mask, cap default motion blur at 8 and raise water quality and reflection defaults. Explicit settings take priority.
- Use DXGI queue readiness for base frames with a bounded wait. Skip redundant Ray Reconstruction mask work and reduce repeated work in descriptor lookups, texture streaming and sampler setup.
- Cache decoded BCPack blocks in spare RAM (up to 2 GiB), balanced against available RAM and commit headroom. Favor recently reused blocks and retire unused GPU textures in small batches. The experimental RAM compression from the 0.3.2 hotfix was removed again.
- Show and log game private memory, available RAM and commit headroom alongside VRAM.
- Known issue: not all geometry loads in yet, and some objects can still disappear.

## 0.3.0

- Synchronize DLSS-G presentation on supported displays by default. Keep consecutive color guides separate and reset history on camera cuts and layout changes.
- Reuse frequently requested BCPack data in RAM and shorten retention of released textures under VRAM pressure.
- Extend default world detail distance by 20% and ease speed-dependent texture prefetching. Stagger distant shadow work when updates are spaced apart.
- Reduce allocation and scheduling overhead during texture bursts. Record base frame rates and slow-frame averages separately from generated frames.

## 0.2.4

- Transition depth and motion textures for frame generation using the current command list layouts. Clear previous camera motion on DLSS-G history resets.
- Avoid stacking automatic negative mip bias on top of existing compensation. Apply 16x filtering to eligible trilinear samplers even when their maximum was already set to 16.
- Limit sharpened highlights and dark edges to the local color range.

## 0.2.3

- Keep scalar shader buffer reads on NVIDIA while investigating a driver crash during command recording.
- Adjust texture upgrades to available VRAM and recent texture processing time. Restore throughput gradually after a spike.
- Start parallel texture creation at 16 pending textures under memory pressure. Include mip processing time and the adaptive limit in hitch logs.

## 0.2.2

- Keep five recording workers when async compute is active, including when a launcher requests more. Prioritize command lists that block submission and limit cached lists to 48 per queue type.
- Combine adjacent shader buffer reads when the address and view bias cannot wrap. Restore per-thread compiler settings after translation failures.
- Use unpromoted bindings for two NVIDIA sun-tile compute shaders. Protect live descriptor updates and refresh promoted buffer snapshots after GPU writes.
- Retire private GPU constant buffers with their command lists. Start at 256 KiB and retain at most 32 MiB of idle constant buffers. Keep the existing dedicated uploaded-buffer path.
- Reduce optional on-card scratch and copy allocations on small budgets. Refresh texture upgrade limits as pressure changes, without changing resolution, texture quality settings or sharpening.
- Use fast-bcpack for texture decoding, reuse storage buffers and batch cache writes. Process complete mip updates in submission order and batch GPU conversions with disjoint output ranges.
- Before the first world tick, allow up to three seconds for submitted storage reads and queued CPU texture conversions. Later streaming and GPU submission still run normally.

Selected translation, streaming and memory changes are adapted from [VODKA v0.7.3](https://github.com/skuza-oss/vodka/tree/8ae22b02f19c15bf0da60a8f0d4fb076004e88f7). No in-game performance results are claimed.

## 0.2.1

- Keep the title's built-in five render-recording workers by default so its async-compute queue can stay active.
- Avoid adding three game workers alongside eight high-priority translator workers on 16-thread CPUs. Explicit worker settings still take precedence; extra workers remain available when async compute is disabled.

## 0.2.0

- Remove the 4 MiB direct-slab allocator and restore the established uploaded-buffer allocation path.
- Restore the VRAM-pressure gate for ahead-of-frame mip creation and cap submissions at 24 texture-copy regions, deferring the rest in order.
- Retain the full upscaler mip bias, 0.25 default RCAS sharpening, and 16x anisotropic filtering for mip-filtered samplers.

## 0.1.2

- Stay inside 90% of the DXGI budget by reclaiming off-screen copies and empty heap space, without lowering draw distance or nearby mips while there is room.
- Keep the previous complete texture when a partial update fails, and pair single-wave particle shaders on 32-lane GPUs (VODKA 0.7.1).

## 0.1.1

- Hold draw distance at 1.25, stream nearby textures on the finest mip, and keep the VRAM target at 90% of the DXGI budget so the card does not trim and reload every frame.
- Update the nearest sun-shadow cascades every frame, soften the shadow filter, and fix square patches of sunlight.
- Aim for 55 fps by easing back only far draw distance and far shadow updates.
- Pick the sharpest DLSS preset the installed DLL supports, and update the launcher from GitHub.

## 0.1.0

- Fixed flickering black squares on sunlit railings, docks and foliage by preserving the shadow flags for each tile.
- Updated the engine to the VODKA v0.7.0 foundation while retaining Whiskey’s launcher and signed updates.
- Kept translated shaders available on disk write failures, corrected masked pipeline fallback and expanded pipeline preloading.
- Added a link to [Spotify Radio v2.0.1](https://github.com/alexguale0508/LARP-SpotifyRadio/releases/tag/v2.0.1) in PC Setup. This optional add-on is distributed separately.

## 0.1.0

- Verify new releases against the publisher key and archive checksum before installation.
- First Whiskey preview for Windows x64 with the Bourbon launcher and @frizzynero creator credit.
- Includes the native UHD lighting dispatch correction, shader replacement set and hardware ray tracing support from the playtested renderer.
- The release ships source and a separate archive of performance research. Frame drops in gunfights and texture flicker near trees remain open.

Earlier version numbers belong to the upstream project. See the historical changelog in the research archive.
