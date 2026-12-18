# Guinness 0.6.0 Beta 2 (Unstable)

- Bound CPU texture uploads by the D3D12 footprint, including an unpadded final row. Reuse footprint queries across array layers of the same mip.
- Remove unused adaptive-distance and live controller paths. Refresh overlay pace text when its settings change.
- Share sampler table mirroring code while preserving the original heap lookup rules.
- Keep translated texture SRVs and UAVs in the original tables by default to reduce transient descriptor demand when many draw calls are recorded together.
- Sanitize invalid Ray Reconstruction material inputs and retain more history on ordinary reflections when the title does not provide its own reactive mask.
- Release idle shared and readback heaps. Under RAM pressure retain fewer upload arenas, inactive shadow copies and released texture mips.
