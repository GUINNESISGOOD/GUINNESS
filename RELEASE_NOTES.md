# Guinness 0.5.0 RC 1

This release candidate is available through the launcher's **Beta update channel**. The stable channel stays on the stable release.

## Changes since 0.4.2 Beta 2

### Streaming and memory

- Close a gap that let the cache of released textures grow past its intended ceiling when many handles were released in one frame. Once the cleanup allowance runs out, excess entries no longer enter the cache.
- Scale idle texture retention down as the GPU approaches its target. Keep a small reserve for quick camera turns when there is room. Active texture levels and the DXGI target are unchanged.
- Share a short-lived Windows memory sample across streaming workers. Use both free physical RAM and commit headroom, with separate thresholds for entering and leaving pressure mode.
- Reclaim large idle read buffers and CPU snapshots first. Allow an inactive upload queue to release its last arena after five seconds of inactivity under RAM pressure, only once all pieces have been submitted and completed.
- Release upload resources outside producer locks. A busy queue no longer prevents cleanup on other queues.
- Keep ordinary texture retirement active every frame and space out optional heap fragmentation scans when live relocation is disabled.

### CPU and GPU command recording

- Record ordered texture copies from contiguous spans of the original operation list. Split batches before a resource changes between copy source and destination.
- Retain each shared upload and GPU scratch resource once per drain, before taking duplicate references. Keep the reservation alive through GPU completion.
- Bind the compute pipeline and root signature once per detiling batch. Constants and resource addresses still update per dispatch.
- Combine pipeline name tracking and lifetime tracking on the first bind per command list. Remove redundant upload range scans during descriptor resolution.

### Image quality

- The DLSS RCAS pass now adds local contrast to coherent mid-contrast features. Flat areas, isolated bright pixels and high-contrast silhouettes receive less extra sharpening.
- Keep the existing noise damping, HDR highlight bounds, alpha and sharpening control. No extra full-screen pass or render target is needed. CAS and FSR are unchanged.

### Diagnostics and scope

The five-second memory summary now reports RAM pressure and idle mip cache size alongside frame timing. No new settings, resolution changes, draw-distance reductions or changes to frame generation are required.

Build-only validation. Gameplay, shader appearance, memory savings and FPS changes have not been measured on this candidate.
