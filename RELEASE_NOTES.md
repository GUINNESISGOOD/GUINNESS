# Guinness v0.2.3

This hotfix targets frame-time spikes during texture streaming and a crash reported on an RTX 5080. Graphics settings and the launcher interface are unchanged.

Download **GuinnessLauncher-v0.2.3-win64.zip** and extract the complete package. Shader translations may rebuild on the first launch.

## Changes by commit

### 6f88d6e - NVIDIA shader compatibility

NVIDIA GPUs now use individual reads for scalar shader buffer loads. This disables the grouped reads introduced in v0.2.2 on those GPUs while we investigate a driver crash during command recording. The crash dump did not identify a specific shader.

### c162a1e - Frame pacing and diagnostics

- Reduce new texture upgrades in steps as VRAM headroom shrinks. Account for texture heap growth between memory samples.
- If mip processing takes at least 3 ms in a frame, halve the adaptive limit down to a floor of four. At 8 ms, set it to four immediately. After four consecutive frames below 1.5 ms, raise it by two, up to 40. Memory pressure can impose a lower limit.
- Add `mip_ms` and `stream_limit` to hitch logs. Report the dominant recorded interval instead of prioritizing even a brief wait for command translation.

### d491340 - Parallel texture creation

Under memory pressure, use existing worker threads when at least 16 required textures are pending, down from 64. Keep GPU copy order intact. The normal threshold remains 64.

## Validation

Build only. The crash workaround and its effect on frame rates and 1% lows still need in-game verification.
