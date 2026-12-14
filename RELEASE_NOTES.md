# Guinness v0.2.2

This release focuses on frame pacing, shader translation and texture streaming. Resolution, filtering and sharpening settings are unchanged.

Download **GuinnessLauncher-v0.2.2-win64.zip** and extract the complete package. Keep the launcher, engine and shader files together. The first launch may rebuild the shader cache.

## Changes by commit

### Rendering and shaders

- `bcaed4a` Prioritize command lists blocking submission and limit cached lists to 48 per queue type.
- `e6f42f3` Keep five render-recording workers while async compute is active, even if a higher worker count is requested.
- `6d3f2fa` Disable binding promotion for two NVIDIA sun-tile shaders to address incorrect lighting tiles.
- `db5b6f8` Synchronize descriptor updates with the cleanup of idle views.
- `cd5081d` Invalidate cached buffer snapshots when the GPU writes to the same memory.
- `3e8b132` Restore compiler settings when a shader translation fails.
- `94cdeab` Combine up to four adjacent shader reads when address arithmetic and view offsets permit it.

### Texture loading and memory

- `943c583` Decode compressed textures with fast-bcpack and handle legacy control data.
- `dcbf93e` Keep mip updates in submission order instead of splitting them after 24 copies. Batch GPU conversions when their output ranges are separate.
- `d926d66` Reuse storage buffers and combine writes to the decoded texture cache.
- `ef7d51d` Allow up to three seconds for submitted reads and CPU texture conversion before the first world tick. GPU uploads and ongoing streaming can still continue during play.
- `ee33e43` Start private GPU constant buffers at 256 KiB and retain at most 32 MiB of idle buffers.
- `b4be61d` Reduce optional on-card allocations on smaller VRAM budgets.
- `0ff53df` Reassess texture upgrade limits as memory pressure changes.

Selected changes are adapted from [VODKA v0.7.3](https://github.com/skuza-oss/vodka/releases/tag/v0.7.3).

## Validation

Build only. Gameplay, frame rates, texture stability and performance on 8 GB cards have not been verified for this release.
