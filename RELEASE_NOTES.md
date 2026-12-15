# Guinness 0.4.0 Beta 4

Enable **Beta update channel** in launcher settings. This release is a prerelease. Beta 1 remains the default update channel.

## Command translation

- Index recordings in a submission before locking the worker queue. Promote required recordings in a single queue pass while preserving the chosen scheduling order and original GPU submission order.
- Use indexed batch membership when the submitter looks for work it can translate locally. This removes repeated nested scans of the batch and the ready queue.
- Inline storage for small enhanced-barrier batches avoids a heap allocation in command replay.
- Validate indirect argument and count spans against the original guest buffers before resolving host mirrors. Log malformed input and skipped host commands separately. Ignore zero-count indirect calls.

## Foliage and visibility

- Identify known foliage graphics stages by shader program name at pipeline creation. Queue their compilation earlier, including under lazy loading.
- Reserve a short worker wait of up to 2 ms per frame for a first-use foliage pipeline during gameplay. Driver compilation stays on the workers.
- Record missing or disabled pipelines as a cause of skipped indirect commands in release logs.
- Carry over Beta 3's memory controls and the existing draw distance and visual quality settings.

## Baseline measurements from the two previous runs

Only log intervals with at least 4,000 draws per frame are included.

| Metric | Beta 2 | Beta 3 |
| --- | ---: | ---: |
| Intervals | 34 | 26 |
| Base FPS | 36.51 | 39.10 |
| Mean interval 1% low | 25.78 | 29.15 |
| Average private game RAM | 12.09 GiB | 12.14 GiB |
| Average DXGI local VRAM | 11.37 GiB | 11.85 GiB |
| Peak sampled DXGI local VRAM | 11.90 GiB | 12.83 GiB |

These were different gameplay runs. Beta 3 still logged a skipped indirect mesh command. The new scheduling and foliage changes target potential causes of missing geometry. Their effect on palm trees, FPS and memory requires gameplay verification. The complete translation-layer rewrite remains outstanding.
