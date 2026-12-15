# Guinness 0.4.0 Beta 3

Enable **Beta update channel** in launcher settings. This build is a prerelease. Beta 1 remains the default update channel.

## Texture streaming and frame time

- Replace the texture-upgrade controller with feedback from mip drain and command preparation time. A large mip spike reduces optional upgrades immediately. A filtered estimate and consecutive quiet frames govern recovery.
- Allow a texture upgrade when the pool has limited reusable space and DXGI reports sufficient room for a new allocation block.
- Preserve the existing upload, resource lifetime and descriptor publication order. The controller adds no frame-rate cap or launcher setting.

## RAM and VRAM

- Scale the decoded BCPack return cache with available physical RAM and commit headroom. It shrinks as headroom falls and grows gradually as memory becomes available.
- Share a single per-frame eviction allowance across repeated texture-release calls. Released textures are retired in bounded batches, with a larger allowance when VRAM reaches its reported budget.
- Preserve live textures, recent reuse protection and GPU retirement fences. Draw distance and rendering quality settings carry over from Beta 2.

## Object visibility

- A zero from an occlusion query that is still pending is treated as visible. A completed zero can still cull an object.
- Record reasons for skipped indirect draws in release builds, with rate limiting. This should help identify remaining causes of missing geometry.

## Results and validation

The Beta 1 log ends before the first full performance interval. Beta 2 recorded 36.51 base FPS and a mean interval 1% low of 25.78 FPS across 34 intervals with at least 4,000 draws per frame. A direct performance delta is unavailable.

The Windows package and SHA-256 are verified at release. The effects on gameplay, memory use and object visibility await capture on the same route. This beta replaces parts of streaming and visibility handling. The full command translator rewrite is still outstanding.
