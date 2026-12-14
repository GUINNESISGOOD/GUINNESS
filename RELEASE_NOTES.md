# Guinness v0.2.1

## Performance and frame pacing

- Keep the game's built-in five render-recording workers by default. This preserves the game's async-compute queue and avoids running eight game workers alongside eight high-priority translator workers on 16-thread CPUs.
- Explicit worker settings still take precedence. Extra recording workers remain available when async compute is disabled.

## Stability and memory

- Removed the 4 MiB direct-slab allocator for small uploaded buffers. These buffers use the established allocation and ownership path from v0.1.2, including the existing shared heap allocator where applicable.
- Restored the v0.1.2 VRAM-pressure gate for ahead-of-frame mip creation. When the streaming budget does not allow an upgrade, texture creation stays on the normal drain path.
- Capped each mip submission at 24 texture-copy regions. Multi-region uploads and copies split only between regions; deferred work stays in queue order and retains the resources it needs. Each submission records the required texture state transitions for its batch.

## Image quality

- Kept the full `log2(render width / output width)` upscaler mip bias.
- Kept RCAS sharpening at 0.25 by default; the existing sharpening control still overrides it.
- Kept 16x anisotropic filtering for samplers that already use mip filtering.

## Memory policy

- The default target remains 90% of the DXGI video-memory budget. Existing cache trimming and placement policies continue to manage other pools; this build adds no menu options or new runtime toggles.

## Credits

- VODKA 0.7.1 particle lane pairing and partial-texture update fix: brunofgmag, lysergia25, christopear, and Yahiake.
- Foundation: Skuza, VODKA, frizzynero, and Whiskey. GPL-3.0-or-later.
