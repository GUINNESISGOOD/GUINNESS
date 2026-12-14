# Guinness v0.2.0

A speed and sharpness update. It stays plug-and-play: no new menu options. World draw distance stays at the game's own scale. Grass and trees stay at 1.5.

## Frame time

- Mip textures are created on the ahead thread again. The previous build skipped that whenever VRAM pressure was on, so every `CreateResource` landed in `mips_send` (hundreds of milliseconds, and zero textures made ahead).
- One frame records at most 24 mip copies. The rest stay queued for the next frame, so a mip drain cannot take the whole frame.
- Small uploaded buffers (up to 48 KB) share 4 MB slabs instead of each taking a 64 KB committed buffer. From thelucyyferr/whiskey `directslab.rs` (GPL-3.0).

## Sharpness

- The upscaler mip bias is `log2(render width / output width)` again, with the −0.5 clamp removed. At DLSS Quality that is about −0.58 from 1440p and about −1.0 from a half-resolution render.
- RCAS sharpening after DLSS defaults to 0.25. It does not run on the HUD. The existing sharpening slider still overrides it.
- Samplers that already mip-filter use 16x anisotropic filtering.

## Memory

- New texture heaps stay 16 MB. Title-memory copies still stop entering VRAM after 400 MB. New bind scratch still stays off the card after 256 MB.
- The alias pool stays the packed size of the targets that share it. Making it smaller broke lighting at 4K, so it is not cut below that high-water mark.

## Credits

- Small-buffer slabs: thelucyyferr/whiskey.
- Particle lane pairing and keeping a complete texture when an update fails: skuza-oss/vodka 0.7.1 (brunofgmag, lysergia25, christopear, Yahiake).
- Foundation: Skuza, VODKA, frizzynero. GPL-3.0.

## Known issues

- Prep time still grows with the draw count. A bind cache across draws was not added; a wrong skip drops objects.
- The alias pool at 4K is still about 1.9 GB. That is the packed render-target set, not unused slack.
- Present was left on the graphics queue. A separate present queue can remove the device if the swap chain is written from the wrong queue.
- Replacement shaders from other forks were not copied. They would change the picture, and that cannot be checked without playing.
- The first launch after the particle pairing rebuilds translated shaders once. The pipeline cache on disk can be reused.
