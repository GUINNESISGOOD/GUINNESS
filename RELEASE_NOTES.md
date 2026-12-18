# Guinness 0.6.0 Beta 1 (Unstable)

Opt in through the Beta channel. This build begins the memory work for 0.6.0.

- Release empty fixed-tile and general VRAM heaps after an idle grace period, including before the card runs short of memory.
- Keep fewer released texture mips when the local memory budget has little headroom. Live textures and their requested mip levels are preserved.
- Reduce idle CPU read and snapshot buffer ceilings from 192 MiB combined to 72 MiB.
- Move existing pipeline requests forward without queuing a duplicate.
- Increase sharpening on coherent mid-contrast detail and reduce it at high-contrast edges and isolated pixels in the DLSS RCAS pass.

This beta is based on 0.5.0 RC 3 and includes the stable launcher's update error reporting fix.

The 0.6.0 targets are 30% less VRAM and 25% less game RAM on matched gameplay runs. The cache ceilings above describe idle buffers only. Overall savings and the effect on visible shimmer are pending gameplay verification. Compare the same route, resolution, upscaler settings and camera movement after warming both builds.
