# Guinness 0.4.2 Beta 2

Opt in through the **Beta update channel** in launcher settings. Stable installations stay on the stable channel.

## Texture and buffer correctness

- Track failed mip copies across submission boundaries. A texture that inherits missing levels cannot replace the last published version or supply a cache hit.
- Retry unresolved buffer views on subsequent binds. A temporary placeholder or failed padded allocation no longer counts as a successful resolution.
- Recheck staged descriptor tables after texture writes. Retire displaced view references outside the descriptor lock.
- Preserve raw buffer access for compatible 32-bit data and order GPU buffer snapshots with scoped barriers before and after the copy.

## Frame preparation

- Batch compatible upload work by preparation phase while retaining destination dependencies, queue ordering and submission checks.
- Share upload chunks across small writes and reuse temporary planning storage to reduce repeated allocations.
- Request eligible depth-tested geometry pipelines during command recording, alongside mesh pipelines. This gives compilation workers more time before the draw needs its pipeline.

## Scope and validation

This build adapts selected descriptor, barrier, upload and mip changes from [VODKA v0.7.6](https://github.com/skuza-oss/vodka/releases/tag/v0.7.6) (17b0a51, 7e11294, b3fd722, 3f1f5ef, 19c68e6) to the Guinness renderer.

Draw order, render resolution, VRAM targets and user-selected Reflex settings are unchanged. No new settings are required. This is a build-only prerelease. Gameplay, remaining visual artifacts and frame-rate changes have not been verified.
