# Guinness 0.5.0

Guinness 0.5.0 is available on the stable channel. This build carries forward RC 2 rendering and the corrected Guinness update feed. Existing settings are preserved.

## Changes since 0.4.1

### Launcher

- Show a GitHub update check error when the request fails or the anonymous API limit is reached.

### Streaming and memory

- Retry unresolved texture views and prevent incomplete mip chains from entering the cache or being copied to new generations.
- Limit idle mip retention during streaming bursts and adapt it to available system RAM and GPU memory.
- Reclaim idle upload arenas, read buffers and CPU snapshots under memory pressure.
- Report idle mip usage and RAM pressure in the five-second memory summary.

### Rendering and command recording

- Reduce redundant fence waits and pipeline binds. Request geometry pipelines earlier and batch copy preparation.
- Reuse upload and planning storage and keep GPU buffer snapshots ordered with scoped barriers.
- Enhance coherent mid-contrast details in the existing DLSS RCAS pass while retaining HDR highlight bounds and noise damping.

### Textures and visibility

- Keep depth-copy descriptors alive until the GPU has finished with the command list. A busy queue can use a separate descriptor heap when all pooled slots are in use.
- Respect explicit mip limits and static sampler border colors for four-texel gathers, including offset gathers. This affects depth pyramid lookups near the edges of the screen.
- Include the console's secondary mip bias before applying the existing upscaler compensation.
- Prefer paired execution for the single-wave visibility shader on 32-lane GPUs. Preserve ballot results and lane selection across the two halves of a 64-lane wave. Retain the normal translation path if pairing is unavailable.

### Reflections and fine detail

- Only use reflection hit distances from the same frame as the surface guides. Reject incompatible texture shapes and keep invalid values out of the half-precision output.
- Include the high byte when checking for empty packed normals. Read gloss from the normal sample when the title packs them together.
- Use a direct pixel mapping for exact half-resolution reflection guides. Keep the general mapping for odd or nonstandard sizes.

### Frame preparation

- Share reusable command metadata between translation and recording threads within the existing 8 MiB shared pool budget.
- Skip repeated object pins across alternating binds and reuse storage for retained references.
- Handle a single pending command list without a rank table. Larger submissions reuse their queue index when the submitting thread helps workers finish translation.
- Visit only active vertex slots while retaining empty gaps in the binding range. Draw and submission order remain unchanged.

### Scope and validation

Resolution, draw distance, sharpening controls, frame generation settings and VRAM targets remain unchanged. The shader translator changed, so the first run may rebuild cached shaders.

Build and packaging checks only. The effect on visible artifacts, frame pacing and memory use has not yet been verified in gameplay.

Adapted from LarpCity's [depth descriptor lifetime](https://git.larpcity.xyz/larpcity/larp/commit/1429039b1b01dd33500af7e40c52eb4850b285a4), [texture gather](https://git.larpcity.xyz/larpcity/larp/commit/b824b0d2785870d23d189304f8a7558cfaf850b6), [sampler bias](https://git.larpcity.xyz/larpcity/larp/commit/5467467fc97bff06d5ba0dc604cf9bf16681df8c) and [wave pairing](https://git.larpcity.xyz/larpcity/larp/commit/38d35b8a0e28322736db6bfba945636b6bb77969) changes.
